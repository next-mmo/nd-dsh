use crate::deadline::Interrupt;
use crate::git::{GitExecParams, exec};
use crate::scheduler::now_ms;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

pub const CHECKPOINT_REF_PREFIX: &str = "refs/nd-checkpoints";
pub const DEFAULT_MAX_CHECKPOINTS: usize = 50;
pub const MAX_UNTRACKED_FILE_BYTES: u64 = 10 * 1024 * 1024;
pub const MAX_UNTRACKED_DIR_FILES: usize = 200;

const IGNORED_DIR_NAMES: &[&str] = &[
    "node_modules",
    ".venv",
    "venv",
    "env",
    ".env",
    "dist",
    "build",
    "target",
    "target-check",
    ".cache",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".next",
    ".turbo",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointRecord {
    pub id: String,
    pub session_id: String,
    pub label: String,
    pub branch: String,
    pub head_sha: String,
    pub index_tree_sha: String,
    pub worktree_tree_sha: String,
    pub timestamp_ms: u64,
    #[serde(default)]
    pub preexisting_untracked: Vec<String>,
    #[serde(default)]
    pub skipped_large_files: Vec<String>,
    #[serde(default)]
    pub skipped_large_dirs: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckpointCreateParams {
    pub cwd: String,
    pub session_id: String,
    pub label: Option<String>,
    pub max_checkpoints: Option<usize>,
    pub git_path: Option<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckpointListParams {
    pub cwd: String,
    pub session_id: Option<String>,
    pub git_path: Option<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckpointRestoreParams {
    pub cwd: String,
    pub session_id: String,
    pub checkpoint_id: String,
    pub create_backup: Option<bool>,
    pub allow_branch_mismatch: Option<bool>,
    pub git_path: Option<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckpointRestoreResult {
    pub restored: CheckpointRecord,
    pub backup: Option<CheckpointRecord>,
    pub removed_untracked: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckpointDeleteParams {
    pub cwd: String,
    pub session_id: String,
    pub checkpoint_id: String,
    pub git_path: Option<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(prefix: &str) -> Result<Self> {
        let path = std::env::temp_dir().join(format!("{prefix}-{}", Uuid::new_v4()));
        fs::create_dir_all(&path).with_context(|| format!("create temp dir {}", path.display()))?;
        Ok(Self { path })
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn validate_ref_segment(value: &str, field: &str) -> Result<()> {
    if value.is_empty() || value.len() > 128 {
        bail!("invalid {field}: expected 1..=128 characters");
    }
    if value.starts_with('-') || value.starts_with('.') || value.ends_with(".lock") {
        bail!("invalid {field}: disallowed leading/trailing characters");
    }
    if value.contains("..") {
        bail!("invalid {field}: '..' is not allowed");
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        bail!("invalid {field}: only [A-Za-z0-9._-] characters are allowed");
    }
    Ok(())
}

fn checkpoint_ref(session_id: &str, checkpoint_id: &str) -> String {
    format!("{CHECKPOINT_REF_PREFIX}/{session_id}/{checkpoint_id}")
}

fn run_git_checked(
    cwd: &str,
    args: &[&str],
    input: Option<String>,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<String> {
    let result = exec(
        GitExecParams {
            cwd: cwd.to_owned(),
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            input,
            env: env.clone(),
            max_output_bytes: None,
            git_path: git_path.map(str::to_owned),
        },
        interrupt,
    )?;
    if result.truncated {
        bail!("git {} output exceeded buffer limit", args[0]);
    }
    if result.exit_code != 0 {
        let msg = result.stderr.trim();
        if msg.is_empty() {
            bail!("git {} failed with exit code {}", args[0], result.exit_code);
        }
        bail!("{msg}");
    }
    Ok(result.stdout)
}

fn resolve_repo_root(
    cwd: &str,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<String> {
    let out = run_git_checked(
        cwd,
        &["rev-parse", "--show-toplevel"],
        None,
        env,
        git_path,
        interrupt,
    )?;
    let root = out.trim();
    if root.is_empty() {
        bail!("not inside a Git repository");
    }
    Ok(root.to_owned())
}

fn current_branch(
    repo_root: &str,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<String> {
    let result = exec(
        GitExecParams {
            cwd: repo_root.to_owned(),
            args: vec![
                "symbolic-ref".into(),
                "--short".into(),
                "-q".into(),
                "HEAD".into(),
            ],
            input: None,
            env: env.clone(),
            max_output_bytes: None,
            git_path: git_path.map(str::to_owned),
        },
        interrupt,
    )?;
    if result.exit_code == 0 {
        let branch = result.stdout.trim();
        if !branch.is_empty() {
            return Ok(branch.to_owned());
        }
    }
    Ok("DETACHED".to_owned())
}

fn is_ignored_path(rel_posix: &str) -> bool {
    rel_posix
        .split('/')
        .any(|segment| IGNORED_DIR_NAMES.contains(&segment))
}

fn list_untracked_files(
    repo_root: &str,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<Vec<String>> {
    let raw = run_git_checked(
        repo_root,
        &["ls-files", "--others", "--exclude-standard", "-z"],
        None,
        env,
        git_path,
        interrupt,
    )?;
    let mut files: Vec<String> = raw
        .split('\0')
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.replace('\\', "/"))
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

fn safe_repo_child(canonical_root: &Path, rel_posix: &str) -> Option<PathBuf> {
    let rel = Path::new(rel_posix);
    if rel.is_absolute() {
        return None;
    }
    for comp in rel.components() {
        if !matches!(comp, Component::Normal(_)) {
            return None;
        }
    }
    let joined = canonical_root.join(rel);
    if let Ok(canon) = fs::canonicalize(&joined)
        && !canon.starts_with(canonical_root)
    {
        return None;
    }
    Some(joined)
}

pub fn create(
    params: GitCheckpointCreateParams,
    interrupt: &Interrupt,
) -> Result<CheckpointRecord> {
    validate_ref_segment(&params.session_id, "sessionId")?;
    let git_path = params.git_path.as_deref();
    let repo_root = resolve_repo_root(&params.cwd, &params.env, git_path, interrupt)?;
    let canonical_root = fs::canonicalize(&repo_root).context("canonicalize repository root")?;

    let head_sha = run_git_checked(
        &repo_root,
        &["rev-parse", "--verify", "HEAD"],
        None,
        &params.env,
        git_path,
        interrupt,
    )
    .context("cannot create Git checkpoint in a repository with no commits")?
    .trim()
    .to_owned();

    let branch = current_branch(&repo_root, &params.env, git_path, interrupt)?;
    let index_tree_sha = run_git_checked(
        &repo_root,
        &["write-tree"],
        None,
        &params.env,
        git_path,
        interrupt,
    )?
    .trim()
    .to_owned();

    let real_index_raw = run_git_checked(
        &repo_root,
        &["rev-parse", "--git-path", "index"],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;
    let real_index_trimmed = real_index_raw.trim();
    let real_index_path = if Path::new(real_index_trimmed).is_absolute() {
        PathBuf::from(real_index_trimmed)
    } else {
        Path::new(&repo_root).join(real_index_trimmed)
    };

    let temp_dir = TempDirGuard::new("nd-git-ckpt")?;
    let temp_index_path = temp_dir.path.join("index");
    if real_index_path.is_file() {
        fs::copy(&real_index_path, &temp_index_path).context("copy git index for checkpoint")?;
    }

    let mut temp_env = params.env.clone();
    temp_env.insert(
        "GIT_INDEX_FILE".to_owned(),
        temp_index_path.to_string_lossy().into_owned(),
    );

    run_git_checked(
        &repo_root,
        &["add", "-u"],
        None,
        &temp_env,
        git_path,
        interrupt,
    )?;

    let untracked = list_untracked_files(&repo_root, &params.env, git_path, interrupt)?;
    let mut by_parent_dir: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rel in &untracked {
        if is_ignored_path(rel) {
            continue;
        }
        let parent = rel
            .rsplit_once('/')
            .map(|(dir, _)| dir.to_owned())
            .unwrap_or_default();
        by_parent_dir.entry(parent).or_default().push(rel.clone());
    }

    let mut skipped_large_dirs = Vec::new();
    let mut skipped_large_files = Vec::new();
    let mut preexisting_untracked = Vec::new();

    for (parent, entries) in by_parent_dir {
        if !parent.is_empty() && entries.len() > MAX_UNTRACKED_DIR_FILES {
            skipped_large_dirs.push(parent);
            continue;
        }
        for rel in entries {
            let Some(full_path) = safe_repo_child(&canonical_root, &rel) else {
                continue;
            };
            let Ok(meta) = fs::symlink_metadata(&full_path) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.is_file() {
                continue;
            }
            if meta.len() > MAX_UNTRACKED_FILE_BYTES {
                skipped_large_files.push(rel);
                continue;
            }
            preexisting_untracked.push(rel);
        }
    }

    for chunk in preexisting_untracked.chunks(500) {
        let mut payload = chunk.join("\0");
        payload.push('\0');
        run_git_checked(
            &repo_root,
            &["update-index", "--add", "-z", "--stdin"],
            Some(payload),
            &temp_env,
            git_path,
            interrupt,
        )?;
    }

    let worktree_tree_sha = run_git_checked(
        &repo_root,
        &["write-tree"],
        None,
        &temp_env,
        git_path,
        interrupt,
    )?
    .trim()
    .to_owned();

    let timestamp_ms = now_ms();
    let suffix = Uuid::new_v4().simple().to_string();
    let id = format!("{timestamp_ms}-{}", &suffix[..8]);
    let label = params
        .label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("checkpoint")
        .chars()
        .take(120)
        .collect::<String>();

    let record = CheckpointRecord {
        id: id.clone(),
        session_id: params.session_id.clone(),
        label,
        branch,
        head_sha: head_sha.clone(),
        index_tree_sha,
        worktree_tree_sha: worktree_tree_sha.clone(),
        timestamp_ms,
        preexisting_untracked,
        skipped_large_files,
        skipped_large_dirs,
    };

    let metadata_json = serde_json::to_string(&record).context("serialize checkpoint metadata")?;
    let mut commit_env = params.env.clone();
    let ts_secs = (timestamp_ms / 1000).to_string();
    let date_val = format!("{ts_secs} +0000");
    commit_env.insert("GIT_AUTHOR_NAME".to_owned(), "ND Checkpoint".to_owned());
    commit_env.insert(
        "GIT_AUTHOR_EMAIL".to_owned(),
        "checkpoint@nd-dsh.local".to_owned(),
    );
    commit_env.insert("GIT_AUTHOR_DATE".to_owned(), date_val.clone());
    commit_env.insert("GIT_COMMITTER_NAME".to_owned(), "ND Checkpoint".to_owned());
    commit_env.insert(
        "GIT_COMMITTER_EMAIL".to_owned(),
        "checkpoint@nd-dsh.local".to_owned(),
    );
    commit_env.insert("GIT_COMMITTER_DATE".to_owned(), date_val);

    let commit_sha = run_git_checked(
        &repo_root,
        &[
            "commit-tree",
            &worktree_tree_sha,
            "-p",
            &head_sha,
            "-F",
            "-",
        ],
        Some(metadata_json),
        &commit_env,
        git_path,
        interrupt,
    )?
    .trim()
    .to_owned();

    let ref_name = checkpoint_ref(&params.session_id, &id);
    run_git_checked(
        &repo_root,
        &["update-ref", &ref_name, &commit_sha],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;

    let max_checkpoints = params
        .max_checkpoints
        .unwrap_or(DEFAULT_MAX_CHECKPOINTS)
        .clamp(1, 200);
    prune_old_checkpoints(
        &repo_root,
        &params.session_id,
        max_checkpoints,
        &params.env,
        git_path,
        interrupt,
    )?;

    Ok(record)
}

fn prune_old_checkpoints(
    repo_root: &str,
    session_id: &str,
    max_checkpoints: usize,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<()> {
    let mut records = list_in_repo(repo_root, Some(session_id), env, git_path, interrupt)?;
    if records.len() <= max_checkpoints {
        return Ok(());
    }
    for old in records.drain(max_checkpoints..) {
        let ref_name = checkpoint_ref(session_id, &old.id);
        let _ = run_git_checked(
            repo_root,
            &["update-ref", "-d", &ref_name],
            None,
            env,
            git_path,
            interrupt,
        );
    }
    Ok(())
}

pub fn list(
    params: GitCheckpointListParams,
    interrupt: &Interrupt,
) -> Result<Vec<CheckpointRecord>> {
    if let Some(ref session_id) = params.session_id {
        validate_ref_segment(session_id, "sessionId")?;
    }
    let git_path = params.git_path.as_deref();
    let repo_root = resolve_repo_root(&params.cwd, &params.env, git_path, interrupt)?;
    list_in_repo(
        &repo_root,
        params.session_id.as_deref(),
        &params.env,
        git_path,
        interrupt,
    )
}

fn list_in_repo(
    repo_root: &str,
    session_id: Option<&str>,
    env: &HashMap<String, String>,
    git_path: Option<&str>,
    interrupt: &Interrupt,
) -> Result<Vec<CheckpointRecord>> {
    let prefix = match session_id {
        Some(id) => format!("{CHECKPOINT_REF_PREFIX}/{id}"),
        None => CHECKPOINT_REF_PREFIX.to_owned(),
    };
    let raw = run_git_checked(
        repo_root,
        &[
            "for-each-ref",
            "--format=%(refname)%1f%(contents)%1e",
            &prefix,
        ],
        None,
        env,
        git_path,
        interrupt,
    )?;

    let mut records = Vec::new();
    for chunk in raw.split('\x1e') {
        let trimmed = chunk.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((_refname, body)) = trimmed.split_once('\x1f') else {
            continue;
        };
        if let Ok(record) = serde_json::from_str::<CheckpointRecord>(body.trim()) {
            records.push(record);
        }
    }
    records.sort_by(|left, right| {
        right
            .timestamp_ms
            .cmp(&left.timestamp_ms)
            .then_with(|| right.id.cmp(&left.id))
    });
    Ok(records)
}

pub fn restore(
    params: GitCheckpointRestoreParams,
    interrupt: &Interrupt,
) -> Result<GitCheckpointRestoreResult> {
    validate_ref_segment(&params.session_id, "sessionId")?;
    validate_ref_segment(&params.checkpoint_id, "checkpointId")?;
    let git_path = params.git_path.as_deref();
    let repo_root = resolve_repo_root(&params.cwd, &params.env, git_path, interrupt)?;
    let canonical_root = fs::canonicalize(&repo_root).context("canonicalize repository root")?;

    let ref_name = checkpoint_ref(&params.session_id, &params.checkpoint_id);
    let verify = exec(
        GitExecParams {
            cwd: repo_root.clone(),
            args: vec![
                "rev-parse".into(),
                "--verify".into(),
                "--quiet".into(),
                ref_name.clone(),
            ],
            input: None,
            env: params.env.clone(),
            max_output_bytes: None,
            git_path: git_path.map(str::to_owned),
        },
        interrupt,
    )?;
    if verify.exit_code != 0 {
        bail!(
            "checkpoint '{}' was not found for session '{}'",
            params.checkpoint_id,
            params.session_id
        );
    }

    let body = run_git_checked(
        &repo_root,
        &["log", "-n", "1", "--format=%B", &ref_name],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;
    let record: CheckpointRecord =
        serde_json::from_str(body.trim()).context("parse checkpoint metadata")?;

    let branch = current_branch(&repo_root, &params.env, git_path, interrupt)?;
    if params.allow_branch_mismatch != Some(true) && branch != record.branch {
        bail!(
            "checkpoint '{}' was recorded on branch '{}', but repository is currently on '{}'",
            record.id,
            record.branch,
            branch
        );
    }

    let backup = if params.create_backup != Some(false) {
        Some(create(
            GitCheckpointCreateParams {
                cwd: repo_root.clone(),
                session_id: params.session_id.clone(),
                label: Some("before-restore".to_owned()),
                max_checkpoints: None,
                git_path: params.git_path.clone(),
                env: params.env.clone(),
            },
            interrupt,
        )?)
    } else {
        None
    };

    let preserved_files: BTreeSet<&str> = record
        .preexisting_untracked
        .iter()
        .chain(record.skipped_large_files.iter())
        .map(String::as_str)
        .collect();

    let current_untracked = list_untracked_files(&repo_root, &params.env, git_path, interrupt)?;
    let mut removed_untracked = Vec::new();
    for rel in current_untracked {
        if is_ignored_path(&rel) || preserved_files.contains(rel.as_str()) {
            continue;
        }
        let under_skipped_dir = record
            .skipped_large_dirs
            .iter()
            .any(|dir| rel == *dir || rel.starts_with(&format!("{dir}/")));
        if under_skipped_dir {
            continue;
        }
        let Some(full_path) = safe_repo_child(&canonical_root, &rel) else {
            continue;
        };
        if let Ok(meta) = fs::symlink_metadata(&full_path)
            && !meta.file_type().is_symlink()
            && meta.is_file()
            && fs::remove_file(&full_path).is_ok()
        {
            removed_untracked.push(rel);
        }
    }

    // Apply the checkpoint's complete worktree tree first (restoring modified,
    // staged, and preexisting untracked files while removing tracked additions),
    // then reset the real index to `index_tree_sha` without touching files so
    // staged vs. unstaged vs. untracked classification matches the checkpoint.
    run_git_checked(
        &repo_root,
        &["read-tree", "--reset", "-u", &record.worktree_tree_sha],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;
    run_git_checked(
        &repo_root,
        &["read-tree", "--reset", &record.index_tree_sha],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;

    Ok(GitCheckpointRestoreResult {
        restored: record,
        backup,
        removed_untracked,
    })
}

pub fn delete(params: GitCheckpointDeleteParams, interrupt: &Interrupt) -> Result<bool> {
    validate_ref_segment(&params.session_id, "sessionId")?;
    validate_ref_segment(&params.checkpoint_id, "checkpointId")?;
    let git_path = params.git_path.as_deref();
    let repo_root = resolve_repo_root(&params.cwd, &params.env, git_path, interrupt)?;
    let ref_name = checkpoint_ref(&params.session_id, &params.checkpoint_id);
    let verify = exec(
        GitExecParams {
            cwd: repo_root.clone(),
            args: vec![
                "rev-parse".into(),
                "--verify".into(),
                "--quiet".into(),
                ref_name.clone(),
            ],
            input: None,
            env: params.env.clone(),
            max_output_bytes: None,
            git_path: git_path.map(str::to_owned),
        },
        interrupt,
    )?;
    if verify.exit_code != 0 {
        return Ok(false);
    }
    run_git_checked(
        &repo_root,
        &["update-ref", "-d", &ref_name],
        None,
        &params.env,
        git_path,
        interrupt,
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git_in(repo: &Path, args: &[&str]) -> String {
        let mut env = HashMap::new();
        env.insert("GIT_AUTHOR_NAME".into(), "Test User".into());
        env.insert("GIT_AUTHOR_EMAIL".into(), "test@example.invalid".into());
        env.insert("GIT_COMMITTER_NAME".into(), "Test User".into());
        env.insert("GIT_COMMITTER_EMAIL".into(), "test@example.invalid".into());
        run_git_checked(
            &repo.to_string_lossy(),
            args,
            None,
            &env,
            None,
            &Interrupt::never(),
        )
        .unwrap()
    }

    fn init_repo() -> TempDirGuard {
        let guard = TempDirGuard::new("nd-ckpt-repo").unwrap();
        git_in(&guard.path, &["init", "-b", "main"]);
        git_in(&guard.path, &["config", "core.autocrlf", "false"]);
        fs::write(guard.path.join("tracked.txt"), "base-v1\n").unwrap();
        fs::write(guard.path.join("staged.txt"), "staged-v1\n").unwrap();
        git_in(&guard.path, &["add", "."]);
        git_in(&guard.path, &["commit", "-m", "initial"]);
        guard
    }

    #[test]
    fn creates_lists_restores_and_deletes_checkpoints_preserving_staged_unstaged_and_ignored_state()
    {
        let repo = init_repo();
        let cwd = repo.path.to_string_lossy().into_owned();

        // Prepare staged change, unstaged change, preexisting untracked file, and ignored dir.
        fs::write(repo.path.join("staged.txt"), "staged-v2\n").unwrap();
        git_in(&repo.path, &["add", "staged.txt"]);
        fs::write(repo.path.join("tracked.txt"), "unstaged-v2\n").unwrap();
        fs::write(repo.path.join("untracked.txt"), "untracked-v1\n").unwrap();
        fs::create_dir_all(repo.path.join("node_modules")).unwrap();
        fs::write(repo.path.join("node_modules").join("dep.js"), "keep-me\n").unwrap();

        let ckpt = create(
            GitCheckpointCreateParams {
                cwd: cwd.clone(),
                session_id: "sess-1".into(),
                label: Some("before-edit".into()),
                max_checkpoints: None,
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap();
        assert_eq!(ckpt.branch, "main");
        assert_eq!(ckpt.preexisting_untracked, vec!["untracked.txt"]);

        // Mutate everything after checkpoint.
        fs::write(repo.path.join("staged.txt"), "mutated-staged\n").unwrap();
        fs::write(repo.path.join("tracked.txt"), "mutated-tracked\n").unwrap();
        fs::write(repo.path.join("untracked.txt"), "mutated-untracked\n").unwrap();
        fs::write(repo.path.join("extra-new.txt"), "should-be-removed\n").unwrap();

        let restored = restore(
            GitCheckpointRestoreParams {
                cwd: cwd.clone(),
                session_id: "sess-1".into(),
                checkpoint_id: ckpt.id.clone(),
                create_backup: Some(true),
                allow_branch_mismatch: Some(false),
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap();

        assert!(restored.backup.is_some());
        assert_eq!(restored.backup.as_ref().unwrap().label, "before-restore");
        assert_eq!(restored.removed_untracked, vec!["extra-new.txt"]);
        assert!(!repo.path.join("extra-new.txt").exists());
        assert_eq!(
            fs::read_to_string(repo.path.join("tracked.txt")).unwrap(),
            "unstaged-v2\n"
        );
        assert_eq!(
            fs::read_to_string(repo.path.join("staged.txt")).unwrap(),
            "staged-v2\n"
        );
        assert_eq!(
            fs::read_to_string(repo.path.join("untracked.txt")).unwrap(),
            "untracked-v1\n"
        );
        assert_eq!(
            fs::read_to_string(repo.path.join("node_modules").join("dep.js")).unwrap(),
            "keep-me\n"
        );

        let cached_diff = git_in(&repo.path, &["diff", "--cached", "--name-only"]);
        assert_eq!(cached_diff.trim(), "staged.txt");
        let worktree_diff = git_in(&repo.path, &["diff", "--name-only"]);
        assert_eq!(worktree_diff.trim(), "tracked.txt");

        let listed = list(
            GitCheckpointListParams {
                cwd: cwd.clone(),
                session_id: Some("sess-1".into()),
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap();
        assert_eq!(listed.len(), 2);

        assert!(
            delete(
                GitCheckpointDeleteParams {
                    cwd: cwd.clone(),
                    session_id: "sess-1".into(),
                    checkpoint_id: ckpt.id,
                    git_path: None,
                    env: HashMap::new(),
                },
                &Interrupt::never(),
            )
            .unwrap()
        );
        assert!(
            !delete(
                GitCheckpointDeleteParams {
                    cwd,
                    session_id: "sess-1".into(),
                    checkpoint_id: "missing-id".into(),
                    git_path: None,
                    env: HashMap::new(),
                },
                &Interrupt::never(),
            )
            .unwrap()
        );
    }

    #[test]
    fn enforces_branch_mismatch_guard_and_prunes_oldest_beyond_limit() {
        let repo = init_repo();
        let cwd = repo.path.to_string_lossy().into_owned();

        let mut ids = Vec::new();
        for i in 0..4 {
            fs::write(repo.path.join("tracked.txt"), format!("v{i}\n")).unwrap();
            let rec = create(
                GitCheckpointCreateParams {
                    cwd: cwd.clone(),
                    session_id: "sess-prune".into(),
                    label: Some(format!("step-{i}")),
                    max_checkpoints: Some(2),
                    git_path: None,
                    env: HashMap::new(),
                },
                &Interrupt::never(),
            )
            .unwrap();
            ids.push(rec.id);
        }

        let listed = list(
            GitCheckpointListParams {
                cwd: cwd.clone(),
                session_id: Some("sess-prune".into()),
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap();
        assert_eq!(listed.len(), 2);

        // Switch branch and verify mismatch fails unless explicitly allowed.
        git_in(&repo.path, &["checkout", "-b", "feature"]);
        let latest_id = listed[0].id.clone();
        let err = restore(
            GitCheckpointRestoreParams {
                cwd: cwd.clone(),
                session_id: "sess-prune".into(),
                checkpoint_id: latest_id.clone(),
                create_backup: Some(false),
                allow_branch_mismatch: Some(false),
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap_err();
        assert!(err.to_string().contains("recorded on branch 'main'"));

        let ok = restore(
            GitCheckpointRestoreParams {
                cwd,
                session_id: "sess-prune".into(),
                checkpoint_id: latest_id,
                create_backup: Some(false),
                allow_branch_mismatch: Some(true),
                git_path: None,
                env: HashMap::new(),
            },
            &Interrupt::never(),
        )
        .unwrap();
        assert_eq!(ok.restored.branch, "main");
    }
}
