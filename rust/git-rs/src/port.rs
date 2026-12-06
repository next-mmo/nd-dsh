//! The Rust port of `src/main/git/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

fn is_js_line_terminator(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn matches_single_line_wrapped(haystack: &str, prefix: &str, suffix: &str) -> bool {
    for (idx, _) in haystack.match_indices(prefix) {
        let rest = &haystack[idx + prefix.len()..];
        let line_end = rest.find(is_js_line_terminator).unwrap_or(rest.len());
        let same_line = &rest[..line_end];
        if let Some(first_ch) = same_line.chars().next()
            && same_line[first_ch.len_utf8()..].contains(suffix)
        {
            return true;
        }
    }
    false
}

fn matches_worktree_already_exists(haystack: &str) -> bool {
    const PREFIX: &str = "fatal: '";
    const SUFFIX: &str = "' already exists";
    for (idx, _) in haystack.match_indices(PREFIX) {
        let rest = &haystack[idx + PREFIX.len()..];
        if let Some(quote_pos) = rest.find('\'')
            && quote_pos > 0
            && rest[quote_pos..].starts_with(SUFFIX)
        {
            return true;
        }
    }
    false
}

/// Port of `getGitErrorCode` (`src/main/git/git-cli.ts:85`).
pub fn get_git_error_code(stderr: String) -> Result<Option<String>, String> {
    let code = if stderr.contains("Another git process seems to be running in this repository")
        || stderr.contains("If no other git process is currently running")
    {
        Some("RepositoryIsLocked")
    } else if contains_ascii_case_insensitive(&stderr, "Authentication failed") {
        Some("AuthenticationFailed")
    } else if contains_ascii_case_insensitive(&stderr, "Not a git repository") {
        Some("NotAGitRepository")
    } else if stderr.contains("bad config file") {
        Some("BadConfigFile")
    } else if stderr.contains("cannot make pipe for command substitution")
        || stderr.contains("cannot create standard input pipe")
    {
        Some("CantCreatePipe")
    } else if stderr.contains("Repository not found") {
        Some("RepositoryNotFound")
    } else if stderr.contains("unable to access") {
        Some("CantAccessRemote")
    } else if matches_single_line_wrapped(&stderr, "branch '", "' is not fully merged") {
        Some("BranchNotFullyMerged")
    } else if stderr.contains("Couldn't find remote ref") {
        Some("NoRemoteReference")
    } else if matches_single_line_wrapped(&stderr, "A branch named '", "' already exists") {
        Some("BranchAlreadyExists")
    } else if matches_single_line_wrapped(&stderr, "'", "' is not a valid branch name") {
        Some("InvalidBranchName")
    } else if stderr.contains("Please, commit your changes or stash them")
        || stderr.contains("Please commit your changes or stash them")
    {
        Some("DirtyWorkTree")
    } else if stderr.contains("detected dubious ownership in repository at") {
        Some("NotASafeGitRepository")
    } else if stderr.contains("contains modified or untracked files")
        || stderr.contains("use --force to delete it")
    {
        Some("WorktreeContainsChanges")
    } else if matches_worktree_already_exists(&stderr) {
        Some("WorktreeAlreadyExists")
    } else if stderr.contains("is already used by worktree at") {
        Some("WorktreeBranchAlreadyUsed")
    } else {
        None
    };

    Ok(code.map(str::to_string))
}

/// Port of `sanitizeRelativePath` (`src/main/git/git-cli.ts:128`).
pub fn sanitize_relative_path(path: String) -> Result<String, String> {
    Ok(path.replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use super::{get_git_error_code, sanitize_relative_path};

    #[test]
    fn maps_all_git_error_codes() {
        let cases = [
            (
                "fatal: Unable to create '.git/index.lock': File exists.\nAnother git process seems to be running in this repository",
                Some("RepositoryIsLocked"),
            ),
            (
                "If no other git process is currently running, this probably means...",
                Some("RepositoryIsLocked"),
            ),
            (
                "remote: AUTHENTICATION FAILED",
                Some("AuthenticationFailed"),
            ),
            (
                "fatal: not a git repository (or any of the parent directories): .git",
                Some("NotAGitRepository"),
            ),
            (
                "fatal: bad config file line 3 in .git/config",
                Some("BadConfigFile"),
            ),
            (
                "error: cannot make pipe for command substitution",
                Some("CantCreatePipe"),
            ),
            (
                "fatal: cannot create standard input pipe",
                Some("CantCreatePipe"),
            ),
            ("remote: Repository not found.", Some("RepositoryNotFound")),
            (
                "fatal: unable to access 'https://example.com/repo.git/': Could not resolve host",
                Some("CantAccessRemote"),
            ),
            (
                "error: The branch 'feat/x' is not fully merged.",
                Some("BranchNotFullyMerged"),
            ),
            (
                "fatal: Couldn't find remote ref main",
                Some("NoRemoteReference"),
            ),
            (
                "fatal: A branch named 'main' already exists.",
                Some("BranchAlreadyExists"),
            ),
            (
                "fatal: 'bad..name' is not a valid branch name.",
                Some("InvalidBranchName"),
            ),
            (
                "error: Please, commit your changes or stash them before you switch branches.",
                Some("DirtyWorkTree"),
            ),
            (
                "error: Please commit your changes or stash them before merging.",
                Some("DirtyWorkTree"),
            ),
            (
                "fatal: detected dubious ownership in repository at '/repo'",
                Some("NotASafeGitRepository"),
            ),
            (
                "fatal: '/tmp/wt' contains modified or untracked files, use --force to delete it",
                Some("WorktreeContainsChanges"),
            ),
            (
                "fatal: '/tmp/wt' already exists",
                Some("WorktreeAlreadyExists"),
            ),
            (
                "fatal: 'main' is already used by worktree at '/wt'",
                Some("WorktreeBranchAlreadyUsed"),
            ),
            ("everything up-to-date", None),
        ];

        for (stderr, expected) in cases {
            assert_eq!(
                get_git_error_code(stderr.to_string()).unwrap().as_deref(),
                expected,
                "stderr={stderr:?}"
            );
        }
    }

    #[test]
    fn respects_js_line_terminator_and_non_empty_bounds() {
        assert_eq!(
            get_git_error_code("branch '' is not fully merged".into()).unwrap(),
            None
        );
        assert_eq!(
            get_git_error_code("branch 'a\nb' is not fully merged".into()).unwrap(),
            None
        );
        assert_eq!(
            get_git_error_code("fatal: '' already exists".into()).unwrap(),
            None
        );
        assert_eq!(
            get_git_error_code("fatal: 'a\nb' already exists".into())
                .unwrap()
                .as_deref(),
            Some("WorktreeAlreadyExists")
        );
    }

    #[test]
    fn sanitizes_relative_paths() {
        assert_eq!(
            sanitize_relative_path(r"src\main\git\git-cli.ts".into()).unwrap(),
            "src/main/git/git-cli.ts"
        );
        assert_eq!(
            sanitize_relative_path("src/main/git".into()).unwrap(),
            "src/main/git"
        );
    }
}
