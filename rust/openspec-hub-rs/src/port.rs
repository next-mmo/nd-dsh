//! The Rust port of `src/main/extensions/openspec-hub/`.

#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value, json};

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_WALK_FILES: usize = 5000;
const MAX_WALK_DEPTH: usize = 8;
const MAX_TITLE: usize = 200;
const MAX_DESCRIPTION: usize = 8_000;

struct DocSource {
    id: &'static str,
    title: &'static str,
    kind: &'static str,
    rel_path: &'static str,
}

const DOC_SOURCES: &[DocSource] = &[
    DocSource {
        id: "prd",
        title: "PRD",
        kind: "prd",
        rel_path: "docs/PRD.md",
    },
    DocSource {
        id: "pm-brd",
        title: "PM BRD",
        kind: "brd",
        rel_path: "docs/PM_BRD.md",
    },
    DocSource {
        id: "brd-sync-checklist",
        title: "BRD Sync Checklist",
        kind: "checklist",
        rel_path: "docs/BRD_SYNC_CHECKLIST.md",
    },
    DocSource {
        id: "architecture",
        title: "Architecture",
        kind: "architecture",
        rel_path: "docs/ARCHITECTURE.md",
    },
    DocSource {
        id: "api",
        title: "API",
        kind: "api",
        rel_path: "docs/API.md",
    },
    DocSource {
        id: "roadmap",
        title: "Roadmap",
        kind: "roadmap",
        rel_path: "docs/ROADMAP.md",
    },
    DocSource {
        id: "readme",
        title: "README",
        kind: "readme",
        rel_path: "README.md",
    },
    DocSource {
        id: "agents",
        title: "AGENTS",
        kind: "agents",
        rel_path: "AGENTS.md",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HttpStatus {
    BadRequest,
    NotFound,
    PayloadTooLarge,
}

#[derive(Debug, Clone)]
struct HubErr {
    status: HttpStatus,
    message: String,
}

impl HubErr {
    fn bad_request(msg: impl Into<String>) -> Self {
        Self {
            status: HttpStatus::BadRequest,
            message: msg.into(),
        }
    }

    fn not_found(msg: impl Into<String>) -> Self {
        Self {
            status: HttpStatus::NotFound,
            message: msg.into(),
        }
    }

    fn too_large(msg: impl Into<String>) -> Self {
        Self {
            status: HttpStatus::PayloadTooLarge,
            message: msg.into(),
        }
    }
}

impl From<HubErr> for String {
    fn from(err: HubErr) -> Self {
        err.message
    }
}

/// Match JavaScript RegExp `\s` / `String.prototype.trim` whitespace characters.
fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn js_trim_end(s: &str) -> &str {
    s.trim_end_matches(is_js_ws)
}

fn js_trim_start(s: &str) -> &str {
    s.trim_start_matches(is_js_ws)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn utf16_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

fn is_defined(v: &Value) -> bool {
    !v.is_null() && !crate::js::is_undefined(v)
}

fn is_safe_id(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn is_safe_store_id(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
}

fn strip_unc_prefix(p: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let s = p.to_string_lossy();
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    p
}

#[cfg(not(windows))]
fn normalize_lexical(p: &Path) -> PathBuf {
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in p.components() {
        match comp {
            Component::Prefix(_) | Component::RootDir => {
                if matches!(comp, Component::Prefix(_)) {
                    stack.clear();
                }
                stack.push(comp);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(stack.last(), Some(Component::Normal(_))) {
                    stack.pop();
                } else if !stack
                    .iter()
                    .any(|c| matches!(c, Component::RootDir | Component::Prefix(_)))
                {
                    stack.push(comp);
                }
            }
            Component::Normal(_) => stack.push(comp),
        }
    }
    if stack.is_empty() {
        return PathBuf::from(".");
    }
    let mut out = PathBuf::new();
    for comp in stack {
        out.push(comp.as_os_str());
    }
    out
}

fn path_resolve_from(base: &Path, target: &str) -> PathBuf {
    #[cfg(windows)]
    {
        let bytes = target.as_bytes();
        // Handle Windows drive-relative paths like `a:b:c` to match Node `path.resolve`.
        if bytes.len() >= 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes.len() == 2 || (bytes[2] != b'\\' && bytes[2] != b'/'))
        {
            let drive = &target[..2];
            let rest = &target[2..];
            let base_str = base.to_string_lossy();
            let same_drive = base_str.len() >= 2
                && base_str.as_bytes()[1] == b':'
                && base_str.as_bytes()[0].eq_ignore_ascii_case(&bytes[0]);
            let effective_base = if same_drive {
                base_str.into_owned()
            } else {
                format!("{drive}\\")
            };
            return resolve_windows_lexical(&effective_base, rest);
        }
        resolve_windows_lexical(&base.to_string_lossy(), target)
    }
    #[cfg(not(windows))]
    {
        let p = Path::new(target);
        let joined = if p.is_absolute() {
            p.to_path_buf()
        } else {
            base.join(p)
        };
        normalize_lexical(&joined)
    }
}

#[cfg(windows)]
fn resolve_windows_lexical(base: &str, target: &str) -> PathBuf {
    let norm = target.replace('/', "\\");
    let b = norm.as_bytes();
    let full = if (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\')
        || norm.starts_with("\\\\")
    {
        norm
    } else if norm.starts_with('\\') {
        let base_bytes = base.as_bytes();
        if base_bytes.len() >= 2 && base_bytes[1] == b':' {
            format!("{}{}", &base[..2], norm)
        } else {
            norm
        }
    } else if base.ends_with('\\') {
        format!("{base}{norm}")
    } else {
        format!("{base}\\{norm}")
    };

    // Split Windows prefix (`C:\` or `\\server\share\` or `\`) without re-parsing colons in segments.
    let fb = full.as_bytes();
    let (prefix, rest) =
        if fb.len() >= 3 && fb[0].is_ascii_alphabetic() && fb[1] == b':' && fb[2] == b'\\' {
            (&full[..3], &full[3..])
        } else if let Some(trimmed) = full.strip_prefix("\\\\") {
            let mut parts = trimmed.splitn(3, '\\');
            let srv = parts.next().unwrap_or("");
            let shr = parts.next().unwrap_or("");
            let pfx_len = 2 + srv.len() + if shr.is_empty() { 0 } else { 1 + shr.len() };
            let has_slash = full.as_bytes().get(pfx_len) == Some(&b'\\');
            let end = pfx_len + usize::from(has_slash);
            (&full[..end], &full[end..])
        } else if let Some(rest) = full.strip_prefix('\\') {
            (&full[..1], rest)
        } else {
            ("", full.as_str())
        };

    let mut segs: Vec<&str> = Vec::new();
    for seg in rest.split('\\') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            segs.pop();
        } else {
            segs.push(seg);
        }
    }
    if prefix.is_empty() {
        if segs.is_empty() {
            PathBuf::from(".")
        } else {
            PathBuf::from(segs.join("\\"))
        }
    } else if prefix.ends_with('\\') {
        PathBuf::from(format!("{prefix}{}", segs.join("\\")))
    } else if segs.is_empty() {
        PathBuf::from(format!("{prefix}\\"))
    } else {
        PathBuf::from(format!("{prefix}\\{}", segs.join("\\")))
    }
}

fn path_resolve(target: &str) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    path_resolve_from(&cwd, target)
}

fn try_realpath(target: &str) -> PathBuf {
    let resolved = path_resolve(target);
    if resolved.exists() {
        match fs::canonicalize(&resolved) {
            Ok(canon) => strip_unc_prefix(canon),
            Err(_) => resolved,
        }
    } else {
        resolved
    }
}

fn path_key(p: &Path) -> String {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s.into_owned()
    }
}

fn within(root: &Path, target: &Path) -> bool {
    let r = path_key(root);
    let t = path_key(target);
    if t == r {
        return true;
    }
    let sep = std::path::MAIN_SEPARATOR;
    let prefix = if r.ends_with(sep) {
        r
    } else {
        format!("{r}{sep}")
    };
    t.starts_with(&prefix)
}

fn relative_posix(from: &Path, to: &Path) -> Option<String> {
    let mut from_comps = from.components().peekable();
    let mut to_comps = to.components().peekable();

    let same_comp = |a: &Component<'_>, b: &Component<'_>| -> bool {
        if cfg!(windows) {
            a.as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
        } else {
            a.as_os_str() == b.as_os_str()
        }
    };

    while let (Some(a), Some(b)) = (from_comps.peek(), to_comps.peek()) {
        if same_comp(a, b) {
            from_comps.next();
            to_comps.next();
        } else {
            break;
        }
    }

    let mut segs: Vec<String> = Vec::new();
    for comp in from_comps {
        if !matches!(comp, Component::CurDir) {
            segs.push("..".to_string());
        }
    }
    for comp in to_comps {
        segs.push(comp.as_os_str().to_string_lossy().into_owned());
    }
    Some(segs.join("/"))
}

fn has_dangling_symlink_component(canonical_root: &Path, resolved: &Path) -> bool {
    let Some(rel) = relative_posix(canonical_root, resolved) else {
        return true;
    };
    if rel.is_empty() || rel.starts_with("..") {
        return true;
    }
    let mut cursor = canonical_root.to_string_lossy().into_owned();
    for part in rel.split('/').filter(|s| !s.is_empty()) {
        if !cursor.ends_with(std::path::MAIN_SEPARATOR) {
            cursor.push(std::path::MAIN_SEPARATOR);
        }
        cursor.push_str(part);
        let Ok(lst) = fs::symlink_metadata(&cursor) else {
            return false;
        };
        if lst.file_type().is_symlink() && !Path::new(&cursor).exists() {
            return true;
        }
    }
    false
}

fn resolve_real_target(canonical_root: &Path, resolved: &Path) -> Result<PathBuf, HubErr> {
    if has_dangling_symlink_component(canonical_root, resolved) {
        return Err(HubErr::bad_request(
            "dangling symbolic links are not permitted",
        ));
    }
    if resolved.exists() {
        return fs::canonicalize(resolved)
            .map(strip_unc_prefix)
            .map_err(|_| HubErr::bad_request("path is not accessible"));
    }
    let mut current = resolved.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    while !current.exists() {
        let Some(parent) = current.parent() else {
            return Ok(resolved.to_path_buf());
        };
        if parent == current {
            return Ok(resolved.to_path_buf());
        }
        if let Some(name) = current.file_name() {
            tail.push(name.to_os_string());
        }
        current = parent.to_path_buf();
    }
    let canon = fs::canonicalize(&current)
        .map(strip_unc_prefix)
        .map_err(|_| HubErr::bad_request("path is not accessible"))?;
    let mut out = canon.to_string_lossy().into_owned();
    for part in tail.into_iter().rev() {
        if !out.ends_with(std::path::MAIN_SEPARATOR) {
            out.push(std::path::MAIN_SEPARATOR);
        }
        out.push_str(&part.to_string_lossy());
    }
    Ok(PathBuf::from(out))
}

fn assert_scoped_rel_path(rel_norm: &str) -> Result<(), HubErr> {
    if rel_norm
        .split('/')
        .any(|s| s.to_lowercase().starts_with(".env"))
    {
        return Err(HubErr::bad_request("path is not readable"));
    }
    let (cmp, allowed_roots, allowed_dirs): (String, &[&str], &[&str]) = if cfg!(windows) {
        (
            rel_norm.to_lowercase(),
            &["readme.md", "agents.md"],
            &["openspec", "docs"],
        )
    } else {
        (
            rel_norm.to_string(),
            &["README.md", "AGENTS.md"],
            &["openspec", "docs"],
        )
    };
    let allowed = allowed_roots.contains(&cmp.as_str())
        || allowed_dirs
            .iter()
            .any(|d| cmp == *d || cmp.starts_with(&format!("{d}/")));
    if !allowed {
        return Err(HubErr::bad_request(
            "path is outside the allowed read scope",
        ));
    }
    Ok(())
}

fn safe_join(root: &str, rel: &str) -> Result<PathBuf, HubErr> {
    if rel.is_empty() || rel.contains('\0') {
        return Err(HubErr::bad_request("path is not valid"));
    }
    let canonical_root = try_realpath(root);
    let resolved = path_resolve_from(&canonical_root, rel);
    if !within(&canonical_root, &resolved) {
        return Err(HubErr::bad_request("path escapes the project root"));
    }
    let rel_norm = relative_posix(&canonical_root, &resolved)
        .ok_or_else(|| HubErr::bad_request("path escapes the project root"))?;
    assert_scoped_rel_path(&rel_norm)?;

    let real_target = resolve_real_target(&canonical_root, &resolved)?;
    if !within(&canonical_root, &real_target) {
        return Err(HubErr::bad_request("path escapes the project root"));
    }
    let real_rel = relative_posix(&canonical_root, &real_target)
        .ok_or_else(|| HubErr::bad_request("path escapes the project root"))?;
    assert_scoped_rel_path(&real_rel)?;
    Ok(resolved)
}

fn read_project_file_inner(root: &str, rel: &str) -> Result<String, HubErr> {
    let abs = safe_join(root, rel)?;
    let meta = fs::metadata(&abs).map_err(|_| HubErr::not_found("file not found"))?;
    if !meta.is_file() {
        return Err(HubErr::not_found("file not found"));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(HubErr::too_large("file exceeds the read size limit"));
    }
    fs::read_to_string(&abs).map_err(|e| HubErr::bad_request(e.to_string()))
}

fn try_read_project_file_inner(root: &str, rel: &str) -> Result<Option<String>, HubErr> {
    match read_project_file_inner(root, rel) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.status == HttpStatus::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn walk_project_dir_inner(root: &str, rel_dir: &str) -> Result<Vec<String>, HubErr> {
    let base = safe_join(root, rel_dir)?;
    let mut out: Vec<String> = Vec::new();

    fn visit(base: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
        if depth > MAX_WALK_DEPTH || out.len() >= MAX_WALK_FILES {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if out.len() >= MAX_WALK_FILES {
                return;
            }
            let name = entry.file_name();
            let name_lossy = name.to_string_lossy();
            if name_lossy.to_lowercase().starts_with(".env") {
                continue;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let abs = entry.path();
            if ft.is_dir() {
                visit(base, &abs, depth + 1, out);
            } else if ft.is_file()
                && let Some(rel) = relative_posix(base, &abs)
            {
                out.push(rel);
            }
        }
    }

    visit(&base, &base, 0, &mut out);
    out.sort_by(|a, b| utf16_cmp(a, b));
    Ok(out)
}

/// Port of `extractBlocks` (`src/main/extensions/openspec-hub/assistant.ts:73`).
pub fn extract_blocks(text: String) -> Result<Value, String> {
    let mut blocks: Vec<Value> = Vec::new();
    let mut clean_parts: Vec<&str> = Vec::new();
    let mut cursor = 0usize;

    while let Some(rel_start) = text[cursor..].find("```hub-") {
        let start = cursor + rel_start;
        let after_prefix = start + "```hub-".len();
        let kind = if text[after_prefix..].starts_with("read") {
            "read"
        } else if text[after_prefix..].starts_with("action") {
            "action"
        } else {
            cursor = after_prefix;
            continue;
        };
        let mut pos = after_prefix + kind.len();
        while let Some(b) = text.as_bytes().get(pos) {
            if *b == b' ' || *b == b'\t' {
                pos += 1;
            } else {
                break;
            }
        }
        let body_start = if text[pos..].starts_with("\r\n") {
            pos + 2
        } else if text[pos..].starts_with('\n') {
            pos + 1
        } else {
            cursor = after_prefix;
            continue;
        };
        let Some(rel_end) = text[body_start..].find("```") else {
            break;
        };
        let body_end = body_start + rel_end;
        let block_end = body_end + 3;

        clean_parts.push(&text[cursor..start]);
        let body = js_trim(&text[body_start..body_end]);
        blocks.push(json!({ "type": kind, "body": body }));
        cursor = block_end;
    }
    clean_parts.push(&text[cursor..]);
    let joined = clean_parts.concat();

    // Collapse 3 or more consecutive `\n` to `\n\n`, matching `/\n{3,}/g`.
    let mut collapsed = String::with_capacity(joined.len());
    let mut nl_run = 0usize;
    for ch in joined.chars() {
        if ch == '\n' {
            nl_run += 1;
            if nl_run <= 2 {
                collapsed.push('\n');
            }
        } else {
            nl_run = 0;
            collapsed.push(ch);
        }
    }

    let clean_text = js_trim(&collapsed).to_string();
    Ok(json!({ "blocks": blocks, "cleanText": clean_text }))
}

fn toggle_fields(rec: &Map<String, Value>) -> Result<(String, bool), String> {
    let item_val = match rec.get("itemText") {
        Some(v) if is_defined(v) => v,
        _ => rec.get("taskText").unwrap_or(&Value::Null),
    };
    let Some(item_text) = item_val.as_str() else {
        return Err("toggle requires itemText (1-500 characters)".into());
    };
    let trimmed = js_trim(item_text);
    if trimmed.is_empty() || utf16_len(item_text) > 500 {
        return Err("toggle requires itemText (1-500 characters)".into());
    }
    let Some(done) = rec.get("done").and_then(Value::as_bool) else {
        return Err("toggle requires a boolean done".into());
    };
    Ok((trimmed.to_string(), done))
}

/// Port of `parseActionPayload` (`src/main/extensions/openspec-hub/assistant.ts:83`).
pub fn parse_action_payload(raw: Value) -> Result<Value, String> {
    let Some(rec) = raw.as_object() else {
        return Err("action must be a JSON object".into());
    };
    let kind = rec.get("kind").and_then(Value::as_str).unwrap_or("");
    let Some(project_id) = rec.get("projectId").and_then(Value::as_str) else {
        return Err("action requires projectId".into());
    };
    assert_safe_id(Value::String(project_id.to_string()), "project id".into())?;

    match kind {
        "edit-doc" => {
            let Some(doc_id) = rec.get("docId").and_then(Value::as_str) else {
                return Err("edit-doc requires docId".into());
            };
            doc_rel_path(doc_id.to_string())?;
            let mode = rec.get("mode").and_then(Value::as_str).unwrap_or("");
            if !matches!(mode, "append" | "replace" | "replace-section") {
                return Err("edit-doc mode must be append, replace, or replace-section".into());
            }
            let Some(content) = rec.get("content").and_then(Value::as_str) else {
                return Err("edit-doc content must be 1-32000 characters".into());
            };
            let clen = utf16_len(content);
            if clen == 0 || clen > 32_000 {
                return Err("edit-doc content must be 1-32000 characters".into());
            }
            let section_opt = rec.get("section").and_then(Value::as_str);
            if mode == "replace-section" && section_opt.is_none_or(|s| js_trim(s).is_empty()) {
                return Err("replace-section requires a section heading".into());
            }
            let mut out = Map::new();
            out.insert("kind".into(), Value::String(kind.into()));
            out.insert("projectId".into(), Value::String(project_id.into()));
            out.insert("docId".into(), Value::String(doc_id.into()));
            out.insert("mode".into(), Value::String(mode.into()));
            out.insert("content".into(), Value::String(content.into()));
            if let Some(sec) = section_opt {
                out.insert("section".into(), Value::String(js_trim(sec).into()));
            }
            Ok(Value::Object(out))
        }
        "toggle-checklist" => {
            let Some(doc_id) = rec.get("docId").and_then(Value::as_str) else {
                return Err("toggle-checklist requires docId".into());
            };
            doc_rel_path(doc_id.to_string())?;
            let (item_text, done) = toggle_fields(rec)?;
            Ok(json!({
                "kind": kind,
                "projectId": project_id,
                "docId": doc_id,
                "itemText": item_text,
                "done": done,
            }))
        }
        "toggle-task" => {
            let Some(change_id) = rec.get("changeId").and_then(Value::as_str) else {
                return Err("toggle-task requires changeId".into());
            };
            assert_safe_id(Value::String(change_id.to_string()), "change id".into())?;
            let (task_text, done) = toggle_fields(rec)?;
            Ok(json!({
                "kind": kind,
                "projectId": project_id,
                "changeId": change_id,
                "taskText": task_text,
                "done": done,
            }))
        }
        "create-ticket" => {
            let mut ticket_in = Map::new();
            if let Some(t) = rec.get("title") {
                ticket_in.insert("title".into(), t.clone());
            }
            if let Some(d) = rec.get("description").and_then(Value::as_str) {
                ticket_in.insert("description".into(), Value::String(d.into()));
            }
            if let Some(p) = rec.get("priority").filter(|v| !crate::js::is_undefined(v)) {
                ticket_in.insert("priority".into(), p.clone());
            }
            if let Some(l) = rec.get("linkedChangeId").and_then(Value::as_str) {
                ticket_in.insert("linkedChangeId".into(), Value::String(l.into()));
            }
            let validated = validate_ticket_input(Value::Object(ticket_in))?;
            let vobj = validated
                .as_object()
                .ok_or_else(|| "invalid validated ticket".to_string())?;
            let mut out = Map::new();
            out.insert("kind".into(), Value::String(kind.into()));
            out.insert("projectId".into(), Value::String(project_id.into()));
            if let Some(t) = vobj.get("title") {
                out.insert("title".into(), t.clone());
            }
            if let Some(d) = vobj.get("description").and_then(Value::as_str)
                && !d.is_empty()
            {
                out.insert("description".into(), Value::String(d.into()));
            }
            if rec
                .get("priority")
                .is_some_and(|v| !crate::js::is_undefined(v))
                && let Some(p) = vobj.get("priority")
            {
                out.insert("priority".into(), p.clone());
            }
            if let Some(l) = vobj.get("linkedChangeId").and_then(Value::as_str)
                && !l.is_empty()
            {
                out.insert("linkedChangeId".into(), Value::String(l.into()));
            }
            Ok(Value::Object(out))
        }
        "update-ticket" => {
            let Some(ticket_id) = rec.get("ticketId").and_then(Value::as_str) else {
                return Err("update-ticket requires ticketId".into());
            };
            assert_safe_id(Value::String(ticket_id.to_string()), "ticket id".into())?;
            let mut patch = Map::new();
            patch.insert("kind".into(), Value::String(kind.into()));
            patch.insert("projectId".into(), Value::String(project_id.into()));
            patch.insert("ticketId".into(), Value::String(ticket_id.into()));

            for key in ["title", "description", "status", "priority"] {
                if let Some(v) = rec.get(key).filter(|v| !crate::js::is_undefined(v)) {
                    patch.insert(key.into(), v.clone());
                }
            }
            if let Some(v) = rec.get("linkedChangeId")
                && !crate::js::is_undefined(v)
            {
                patch.insert(
                    "linkedChangeId".into(),
                    if v.is_null() { Value::Null } else { v.clone() },
                );
            }
            if patch.len() <= 3 {
                return Err("update-ticket requires at least one field to change".into());
            }

            let mut check = Map::new();
            let check_title = match patch.get("title") {
                Some(v) if !v.is_null() => v.clone(),
                _ => Value::String("placeholder".into()),
            };
            check.insert("title".into(), check_title);
            for key in ["description", "status", "priority"] {
                if let Some(v) = patch.get(key) {
                    check.insert(key.into(), v.clone());
                }
            }
            if let Some(v) = patch.get("linkedChangeId")
                && !v.is_null()
            {
                check.insert("linkedChangeId".into(), v.clone());
            }
            validate_ticket_input(Value::Object(check))?;
            Ok(Value::Object(patch))
        }
        _ => Err("action kind is not recognized".into()),
    }
}

/// Port of `loadConfig` (`src/main/extensions/openspec-hub/config.ts:15`).
pub fn load_config(config_path: String) -> Result<Value, String> {
    let abs = path_resolve(&config_path);
    if !abs.exists() {
        return Err(format!("config file not found: {}", abs.display()));
    }
    let text =
        fs::read_to_string(&abs).map_err(|e| format!("config file is not valid JSON: {e}"))?;
    let raw: Value =
        serde_json::from_str(&text).map_err(|e| format!("config file is not valid JSON: {e}"))?;
    let Some(raw_projects) = raw
        .as_object()
        .and_then(|o| o.get("projects"))
        .and_then(Value::as_array)
    else {
        return Err("config must be an object with a \"projects\" array".into());
    };
    let base_dir = abs.parent().unwrap_or_else(|| Path::new("."));
    let mut seen: HashSet<String> = HashSet::new();
    let mut projects: Vec<Value> = Vec::with_capacity(raw_projects.len());

    for entry in raw_projects {
        let Some(obj) = entry.as_object() else {
            return Err("each project entry must be an object".into());
        };
        let Some(id) = obj.get("id").and_then(Value::as_str) else {
            return Err(format!(
                "project id must match /^[a-z0-9][a-z0-9-]{{0,63}}$/ (got {})",
                obj.get("id").unwrap_or(&Value::Null)
            ));
        };
        if !is_safe_id(id) {
            return Err(format!(
                "project id must match /^[a-z0-9][a-z0-9-]{{0,63}}$/ (got \"{id}\")"
            ));
        }
        if !seen.insert(id.to_string()) {
            return Err(format!("duplicate project id: {id}"));
        }
        let Some(raw_path) = obj.get("path").and_then(Value::as_str) else {
            return Err(format!("project {id}: \"path\" must be a non-empty string"));
        };
        if raw_path.is_empty() {
            return Err(format!("project {id}: \"path\" must be a non-empty string"));
        }
        let resolved = path_resolve_from(base_dir, raw_path);
        let canonical = if resolved.exists() {
            fs::canonicalize(&resolved)
                .map(strip_unc_prefix)
                .unwrap_or(resolved)
        } else {
            resolved
        };
        let name = obj
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(id);

        let mut project = Map::new();
        project.insert("id".into(), Value::String(id.into()));
        project.insert("name".into(), Value::String(name.into()));
        project.insert(
            "path".into(),
            Value::String(canonical.to_string_lossy().into_owned()),
        );

        if let Some(store_val) = obj.get("store").filter(|v| !crate::js::is_undefined(v)) {
            let Some(store) = store_val.as_str().filter(|s| is_safe_store_id(s)) else {
                return Err(format!(
                    "project {id}: \"store\" must match /^[A-Za-z0-9_-]{{1,64}}$/"
                ));
            };
            project.insert("store".into(), Value::String(store.into()));
        }
        if let Some(watch_val) = obj.get("watch").filter(|v| !crate::js::is_undefined(v)) {
            let Some(watch) = watch_val.as_bool() else {
                return Err(format!("project {id}: \"watch\" must be a boolean"));
            };
            project.insert("watch".into(), Value::Bool(watch));
        }
        projects.push(Value::Object(project));
    }

    Ok(json!({ "projects": projects }))
}

/// Port of `findProject` (`src/main/extensions/openspec-hub/config.ts:74`).
pub fn find_project(config: Value, id: String) -> Result<Value, String> {
    let projects = config
        .as_object()
        .and_then(|o| o.get("projects"))
        .and_then(Value::as_array)
        .ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
        })?;
    for p in projects {
        if p.as_object()
            .and_then(|o| o.get("id"))
            .and_then(Value::as_str)
            == Some(id.as_str())
        {
            return Ok(p.clone());
        }
    }
    Err("project is not registered".into())
}

fn project_id_for(root: &Path, taken: &mut HashSet<String>) -> String {
    let base_raw = root
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in base_raw.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' {
            if ch == '-' {
                if !last_dash {
                    slug.push('-');
                    last_dash = true;
                }
            } else {
                slug.push(ch);
                last_dash = false;
            }
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    let base: String = slug.chars().take(60).collect();
    let mut id = if is_safe_id(&base) {
        base
    } else {
        format!("p-{base}").chars().take(64).collect()
    };
    if !is_safe_id(&id) {
        id = "project".to_string();
    }
    let mut candidate = id.clone();
    let mut n = 2usize;
    while taken.contains(&candidate) {
        let prefix: String = id.chars().take(60).collect();
        candidate = format!("{prefix}-{n}");
        n += 1;
    }
    taken.insert(candidate.clone());
    candidate
}

/// Port of `buildHubConfig` (`src/main/extensions/openspec-hub/nd-service.ts:60`).
pub fn build_hub_config(
    workspaces: Value,
    extra_roots: String,
    registered: Value,
) -> Result<Value, String> {
    let Some(ws_list) = workspaces.as_array() else {
        return Err("workspaces is not iterable".into());
    };
    let reg_list: Vec<Value> = if crate::js::is_undefined(&registered) {
        Vec::new()
    } else if let Some(arr) = registered.as_array() {
        arr.clone()
    } else {
        return Err("registered is not iterable".into());
    };

    let mut projects: Vec<Value> = Vec::new();
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut taken_ids: HashSet<String> = HashSet::new();

    let mut add = |root: &str, name: Option<&str>, require_openspec: bool| {
        let canonical = try_realpath(root);
        let key = path_key(&canonical);
        if seen_paths.contains(&key) {
            return;
        }
        if require_openspec && !canonical.join("openspec").exists() {
            return;
        }
        seen_paths.insert(key);
        let id = project_id_for(&canonical, &mut taken_ids);
        let resolved_name = match name.map(js_trim).filter(|s| !s.is_empty()) {
            Some(n) => n.to_string(),
            None => canonical
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
        };
        projects.push(json!({
            "id": id,
            "name": resolved_name,
            "path": canonical.to_string_lossy().into_owned(),
        }));
    };

    for ws in ws_list {
        let Some(obj) = ws.as_object() else {
            return Err(
                "The \"paths[0]\" argument must be of type string. Received undefined".into(),
            );
        };
        let Some(root) = obj.get("root").and_then(Value::as_str) else {
            return Err(
                "The \"paths[0]\" argument must be of type string. Received undefined".into(),
            );
        };
        let name = obj.get("name").and_then(Value::as_str);
        add(root, name, true);
    }

    for raw in extra_roots.split(';') {
        let trimmed = js_trim(raw);
        if !trimmed.is_empty() {
            add(trimmed, None, false);
        }
    }

    for reg in reg_list {
        let Some(obj) = reg.as_object() else {
            return Err(
                "The \"paths[0]\" argument must be of type string. Received undefined".into(),
            );
        };
        let Some(root) = obj.get("path").and_then(Value::as_str) else {
            return Err(
                "The \"paths[0]\" argument must be of type string. Received undefined".into(),
            );
        };
        let name = obj.get("name").and_then(Value::as_str);
        add(root, name, false);
    }

    Ok(json!({ "projects": projects }))
}

fn num_field(obj: &Map<String, Value>, key: &str) -> f64 {
    obj.get(key)
        .and_then(crate::js::as_number)
        .unwrap_or(f64::NAN)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if crate::js::is_undefined(v) {
                false
            } else if o.len() == 1 && o.contains_key("$num") {
                crate::js::as_number(v).is_some_and(|f| f != 0.0 && !f.is_nan())
            } else {
                true
            }
        }
    }
}

/// Port of `deriveStage` (`src/main/extensions/openspec-hub/scanner.ts:33`).
pub fn derive_stage(input: Value) -> Result<String, String> {
    if !is_defined(&input) {
        return Err("TypeError: Cannot read properties of null/undefined".into());
    }
    let empty = Map::new();
    let obj = input.as_object().unwrap_or(&empty);
    if obj.get("archived").is_some_and(js_truthy) {
        return Ok("archived".into());
    }
    let artifact_total = num_field(obj, "artifactTotal");
    let artifacts_done = num_field(obj, "artifactsDone");
    if artifact_total == 0.0 || artifacts_done < artifact_total {
        return Ok("draft".into());
    }
    let completed_tasks = num_field(obj, "completedTasks");
    let total_tasks = num_field(obj, "totalTasks");
    if completed_tasks == 0.0 {
        return Ok("ready-for-review".into());
    }
    if completed_tasks >= total_tasks {
        return Ok("ready-to-archive".into());
    }
    Ok("in-implementation".into())
}

fn split_crlf_lines(s: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = s.split('\n').collect();
    for line in &mut lines {
        if let Some(stripped) = line.strip_suffix('\r') {
            *line = stripped;
        }
    }
    lines
}

fn match_ws_plus(s: &str) -> Option<&str> {
    let rest = js_trim_start(s);
    if rest.len() < s.len() {
        Some(rest)
    } else {
        None
    }
}

fn parse_checkbox_line(line: &str) -> Option<(&str, char, &str, &str)> {
    let trimmed_start = js_trim_start(line);
    let prefix_len = line.len() - trimmed_start.len();
    let after_dash = trimmed_start.strip_prefix('-')?;
    let after_ws1 = match_ws_plus(after_dash)?;
    let after_open = after_ws1.strip_prefix('[')?;
    let mut chars = after_open.chars();
    let state = chars.next()?;
    if !matches!(state, ' ' | 'x' | 'X') {
        return None;
    }
    let after_state = chars.as_str();
    let after_close = after_state.strip_prefix(']')?;
    let body = match_ws_plus(after_close)?;
    let mid_start = prefix_len + 1 + (after_dash.len() - after_ws1.len()) + 1;
    let body_start = line.len() - body.len();
    Some((
        &line[..mid_start],
        state,
        &line[mid_start + 1..body_start],
        body,
    ))
}

/// Port of `parseTasks` (`src/main/extensions/openspec-hub/scanner.ts:47`).
pub fn parse_tasks(markdown: String) -> Result<Vec<Value>, String> {
    let mut items: Vec<Value> = Vec::new();
    let mut section = String::new();

    for line in split_crlf_lines(&markdown) {
        if let Some(after_hashes) = line.strip_prefix("##")
            && let Some(title) = match_ws_plus(after_hashes)
            && !title.is_empty()
        {
            section = js_trim(title).to_string();
            continue;
        }
        if let Some((_, state, _, body)) = parse_checkbox_line(line) {
            items.push(json!({
                "text": js_trim(body),
                "done": state != ' ',
                "section": section,
            }));
        }
    }
    Ok(items)
}

/// Port of `parseChecklist` (`src/main/extensions/openspec-hub/scanner.ts:64`).
pub fn parse_checklist(markdown: String) -> Result<Vec<Value>, String> {
    parse_tasks(markdown)
}

fn parse_delta_header(line: &str) -> Option<&'static str> {
    let after_hashes = line.strip_prefix("##")?;
    let rest = match_ws_plus(after_hashes)?;
    for op in ["ADDED", "MODIFIED", "REMOVED", "RENAMED"] {
        if let Some(after_op) = rest.strip_prefix(op)
            && let Some(after_ws) = match_ws_plus(after_op)
            && let Some(after_req) = after_ws.strip_prefix("Requirements")
            && js_trim(after_req).is_empty()
        {
            return Some(op);
        }
    }
    None
}

fn parse_requirement_header(line: &str) -> Option<&str> {
    let after_hashes = line.strip_prefix("###")?;
    let rest = match_ws_plus(after_hashes)?;
    let after_kw = rest.strip_prefix("Requirement:")?;
    let name = js_trim_start(after_kw);
    if name.is_empty() { None } else { Some(name) }
}

fn parse_scenario_header(line: &str) -> Option<&str> {
    let after_hashes = line.strip_prefix("####")?;
    let rest = match_ws_plus(after_hashes)?;
    let after_kw = rest.strip_prefix("Scenario:")?;
    let name = js_trim_start(after_kw);
    if name.is_empty() { None } else { Some(name) }
}

struct PendingReq {
    name: String,
    text_lines: Vec<String>,
    scenarios: Vec<Value>,
}

struct PendingDelta {
    spec: String,
    operation: &'static str,
    requirements: Vec<Value>,
}

/// Port of `parseDeltaMarkdown` (`src/main/extensions/openspec-hub/scanner.ts:73`).
pub fn parse_delta_markdown(spec: String, markdown: String) -> Result<Vec<Value>, String> {
    let mut deltas: Vec<PendingDelta> = Vec::new();
    let mut req: Option<PendingReq> = None;
    let mut scenario: Option<(String, Vec<String>)> = None;

    let flush_scenario = |req: &mut Option<PendingReq>,
                          scenario: &mut Option<(String, Vec<String>)>| {
        if let (Some(r), Some((name, lines))) = (req.as_mut(), scenario.take()) {
            let raw_text = js_trim(&lines.join("\n")).to_string();
            r.scenarios
                .push(json!({ "name": name, "rawText": raw_text }));
        } else {
            *scenario = None;
        }
    };

    let flush_requirement =
        |deltas: &mut Vec<PendingDelta>,
         req: &mut Option<PendingReq>,
         scenario: &mut Option<(String, Vec<String>)>| {
            flush_scenario(req, scenario);
            if let Some(r) = req.take() {
                let text = js_trim(&r.text_lines.join("\n")).to_string();
                if let Some(cur) = deltas.last_mut() {
                    cur.requirements.push(json!({
                        "name": r.name,
                        "text": text,
                        "scenarios": r.scenarios,
                    }));
                }
            }
        };

    for line in split_crlf_lines(&markdown) {
        if let Some(op) = parse_delta_header(line) {
            flush_requirement(&mut deltas, &mut req, &mut scenario);
            deltas.push(PendingDelta {
                spec: spec.clone(),
                operation: op,
                requirements: Vec::new(),
            });
            continue;
        }
        if let Some(name) = parse_requirement_header(line) {
            flush_requirement(&mut deltas, &mut req, &mut scenario);
            req = Some(PendingReq {
                name: js_trim(name).to_string(),
                text_lines: Vec::new(),
                scenarios: Vec::new(),
            });
            continue;
        }
        if let Some(name) = parse_scenario_header(line) {
            flush_scenario(&mut req, &mut scenario);
            scenario = Some((js_trim(name).to_string(), Vec::new()));
            continue;
        }
        if let Some((_, lines)) = scenario.as_mut() {
            if !js_trim(line).is_empty() {
                lines.push(line.to_string());
            }
            continue;
        }
        if let Some(r) = req.as_mut()
            && !line.starts_with('#')
        {
            r.text_lines.push(line.to_string());
        }
    }

    flush_requirement(&mut deltas, &mut req, &mut scenario);

    Ok(deltas
        .into_iter()
        .map(|d| {
            json!({
                "spec": d.spec,
                "operation": d.operation,
                "requirements": d.requirements,
            })
        })
        .collect())
}

/// Port of `collectDocs` (`src/main/extensions/openspec-hub/scanner.ts:216`).
pub fn collect_docs(root: String) -> Result<Vec<Value>, String> {
    let mut docs: Vec<Value> = Vec::new();
    for source in DOC_SOURCES {
        if project_file_exists(root.clone(), source.rel_path.into())? {
            docs.push(json!({
                "id": source.id,
                "title": source.title,
                "kind": source.kind,
                "relPath": source.rel_path,
            }));
        }
    }
    for file in walk_project_dir(root, "docs/adr".into())? {
        if !file.ends_with(".md") || file.contains('/') {
            continue;
        }
        let name = file.strip_suffix(".md").unwrap_or(&file);
        if !is_safe_id(name) {
            continue;
        }
        docs.push(json!({
            "id": format!("adr/{name}"),
            "title": format!("ADR: {name}"),
            "kind": "adr",
            "relPath": format!("docs/adr/{file}"),
        }));
    }
    Ok(docs)
}

/// Port of `docRelPath` (`src/main/extensions/openspec-hub/scanner.ts:230`).
pub fn doc_rel_path(doc_id: String) -> Result<String, String> {
    if let Some(fixed) = DOC_SOURCES.iter().find(|d| d.id == doc_id) {
        return Ok(fixed.rel_path.to_string());
    }
    if let Some(rest) = doc_id.strip_prefix("adr/")
        && is_safe_id(rest)
    {
        return Ok(format!("docs/adr/{rest}.md"));
    }
    Err("doc id is not recognized".into())
}

/// Port of `buildChangeDetail` (`src/main/extensions/openspec-hub/scanner.ts:395`).
pub async fn build_change_detail(project: Value, summary: Value) -> Result<Value, String> {
    let project_path = project
        .as_object()
        .and_then(|o| o.get("path"))
        .and_then(Value::as_str)
        .ok_or_else(|| "project.path must be a string".to_string())?;
    if !is_defined(&summary) {
        return Err("TypeError: Cannot read properties of null/undefined".into());
    }
    let empty = Map::new();
    let summary_obj = summary.as_object().unwrap_or(&empty);
    let raw_id = summary_obj.get("id");
    let id_str = match raw_id {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Null) => "null".to_string(),
        _ => "undefined".to_string(),
    };
    let out_id = match raw_id {
        Some(v) if !crate::js::is_undefined(v) => v.clone(),
        _ => crate::js::undefined(),
    };
    let archived = summary_obj.get("archived").is_some_and(js_truthy);

    let base = if archived {
        format!("openspec/changes/archive/{id_str}")
    } else {
        format!("openspec/changes/{id_str}")
    };

    let proposal = try_read_project_file_inner(project_path, &format!("{base}/proposal.md"))
        .map_err(String::from)?;
    let design = try_read_project_file_inner(project_path, &format!("{base}/design.md"))
        .map_err(String::from)?;
    let tasks_markdown = try_read_project_file_inner(project_path, &format!("{base}/tasks.md"))
        .map_err(String::from)?;

    let mut delta_files: Vec<Value> = Vec::new();
    let mut deltas: Vec<Value> = Vec::new();
    for file in
        walk_project_dir_inner(project_path, &format!("{base}/specs")).map_err(String::from)?
    {
        if !file.ends_with(".md") {
            continue;
        }
        let rel = format!("{base}/specs/{file}");
        let markdown = read_project_file_inner(project_path, &rel).map_err(String::from)?;
        delta_files.push(json!({
            "path": format!("specs/{file}"),
            "markdown": markdown,
        }));
        let capability = file.split('/').next().unwrap_or("unknown");
        deltas.extend(parse_delta_markdown(capability.to_string(), markdown)?);
    }

    let tasks = match &tasks_markdown {
        Some(md) if !md.is_empty() => parse_tasks(md.clone())?,
        _ => Vec::new(),
    };

    Ok(json!({
        "id": out_id,
        "summary": summary,
        "proposal": proposal,
        "design": design,
        "tasksMarkdown": tasks_markdown,
        "tasks": tasks,
        "deltas": deltas,
        "deltaFiles": delta_files,
    }))
}

/// Port of `assertSafeId` (`src/main/extensions/openspec-hub/security.ts:14`).
fn assert_safe_id(value: Value, label: String) -> Result<(), String> {
    match value.as_str() {
        Some(s) if is_safe_id(s) => Ok(()),
        _ => Err(format!("{label} is not a valid identifier")),
    }
}

/// Port of `readProjectFile` (`src/main/extensions/openspec-hub/security.ts:126`).
pub fn read_project_file(root: String, rel: String) -> Result<String, String> {
    read_project_file_inner(&root, &rel).map_err(String::from)
}

/// Port of `projectFileExists` (`src/main/extensions/openspec-hub/security.ts:150`).
pub fn project_file_exists(root: String, rel: String) -> Result<bool, String> {
    let Ok(abs) = safe_join(&root, &rel) else {
        return Ok(false);
    };
    Ok(fs::metadata(&abs).is_ok_and(|m| m.is_file()))
}

/// Port of `walkProjectDir` (`src/main/extensions/openspec-hub/security.ts:159`).
pub fn walk_project_dir(root: String, rel_dir: String) -> Result<Vec<String>, String> {
    walk_project_dir_inner(&root, &rel_dir).map_err(String::from)
}

/// Port of `listSubdirs` (`src/main/extensions/openspec-hub/security.ts:186`).
pub fn list_subdirs(root: String, rel_dir: String) -> Result<Vec<String>, String> {
    let Ok(base) = safe_join(&root, &rel_dir) else {
        return Ok(Vec::new());
    };
    let Ok(entries) = fs::read_dir(&base) else {
        return Ok(Vec::new());
    };
    let mut dirs: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && is_safe_id(&name) {
            dirs.push(name);
        }
    }
    dirs.sort_by(|a, b| utf16_cmp(a, b));
    Ok(dirs)
}

/// Port of `validateTicketInput` (`src/main/extensions/openspec-hub/tickets.ts:13`).
pub fn validate_ticket_input(input: Value) -> Result<Value, String> {
    let Some(obj) = input.as_object() else {
        return Err("TypeError: Cannot read properties of null/non-object".into());
    };
    let Some(title) = obj.get("title").and_then(Value::as_str) else {
        return Err(format!("title must be 1-{MAX_TITLE} characters"));
    };
    if js_trim(title).is_empty() || utf16_len(title) > MAX_TITLE {
        return Err(format!("title must be 1-{MAX_TITLE} characters"));
    }

    let description = match obj.get("description") {
        None => "",
        Some(v) if !is_defined(v) => "",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => {
            return Err(format!(
                "description must be at most {MAX_DESCRIPTION} characters"
            ));
        }
    };
    if utf16_len(description) > MAX_DESCRIPTION {
        return Err(format!(
            "description must be at most {MAX_DESCRIPTION} characters"
        ));
    }

    let status = match obj.get("status") {
        None => "open",
        Some(v) if !is_defined(v) => "open",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err("status is not recognized".into()),
    };
    if !matches!(status, "open" | "in-progress" | "done") {
        return Err("status is not recognized".into());
    }

    let priority = match obj.get("priority") {
        None => "medium",
        Some(v) if !is_defined(v) => "medium",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err("priority is not recognized".into()),
    };
    if !matches!(priority, "low" | "medium" | "high") {
        return Err("priority is not recognized".into());
    }

    let mut out = Map::new();
    out.insert("title".into(), Value::String(js_trim(title).into()));
    out.insert("description".into(), Value::String(description.into()));
    out.insert("status".into(), Value::String(status.into()));
    out.insert("priority".into(), Value::String(priority.into()));

    if let Some(linked) = obj.get("linkedChangeId").filter(|v| is_defined(v))
        && linked.as_str() != Some("")
    {
        assert_safe_id(linked.clone(), "linked change id".into())?;
        out.insert("linkedChangeId".into(), linked.clone());
    }

    Ok(Value::Object(out))
}

/// Port of `clip` (`src/main/extensions/openspec-hub/writes.ts:14`).
pub fn clip(text: String, max: f64) -> Result<Value, String> {
    let units = crate::utf16::units(&text);
    if (units.len() as f64) <= max {
        return Ok(Value::String(text));
    }
    let end = if max.is_nan() {
        0
    } else if max < 0.0 {
        if max.is_infinite() {
            0
        } else {
            let neg = max.trunc();
            ((units.len() as f64) + neg).max(0.0) as usize
        }
    } else if max.is_infinite() {
        units.len()
    } else {
        (max.trunc() as usize).min(units.len())
    };
    let mut out = units[..end].to_vec();
    out.push(0x2026);
    Ok(crate::js::utf16_string(&out))
}

/// Port of `lineDiff` (`src/main/extensions/openspec-hub/writes.ts:19`).
pub fn line_diff(before: String, after: String) -> Result<Vec<Value>, String> {
    let a: Vec<&str> = before.split('\n').collect();
    let b: Vec<&str> = after.split('\n').collect();

    let mut start = 0usize;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    let mut end_a = a.len();
    let mut end_b = b.len();
    while end_a > start && end_b > start && a[end_a - 1] == b[end_b - 1] {
        end_a -= 1;
        end_b -= 1;
    }

    let mut out: Vec<Value> = Vec::new();
    for line in a.iter().take(start).skip(start.saturating_sub(3)) {
        out.push(json!({ "type": "ctx", "text": *line }));
    }
    let removed = &a[start..end_a];
    let added = &b[start..end_b];
    for line in removed.iter().take(100) {
        out.push(json!({ "type": "del", "text": *line }));
    }
    if removed.len() > 100 {
        out.push(json!({
            "type": "ctx",
            "text": format!("\u{2026} {} more removed lines", removed.len() - 100),
        }));
    }
    for line in added.iter().take(100) {
        out.push(json!({ "type": "add", "text": *line }));
    }
    if added.len() > 100 {
        out.push(json!({
            "type": "ctx",
            "text": format!("\u{2026} {} more added lines", added.len() - 100),
        }));
    }
    let ctx_end = (end_a + 3).min(a.len());
    for line in a.iter().take(ctx_end).skip(end_a) {
        out.push(json!({ "type": "ctx", "text": *line }));
    }
    Ok(out)
}

fn parse_markdown_heading(line: &str) -> Option<(usize, &str)> {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = match_ws_plus(&line[hashes..])?;
    Some((hashes, rest))
}

/// Port of `replaceSection` (`src/main/extensions/openspec-hub/writes.ts:43`).
pub fn replace_section(markdown: String, section: String, body: String) -> Result<String, String> {
    let eol = if markdown.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let normalized_md = markdown.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized_md.split('\n').collect();
    let wanted = js_trim(&section);

    let mut found: Option<(usize, usize)> = None;
    for (i, line) in lines.iter().enumerate() {
        // JS `.` does not match `\r`, `\u2028`, `\u2029`; single-line headings cannot span those.
        if line.contains(['\r', '\u{2028}', '\u{2029}']) {
            continue;
        }
        if let Some((lvl, title)) = parse_markdown_heading(line) {
            let trimmed_title = js_trim_end(title);
            if !trimmed_title.is_empty() && trimmed_title == wanted {
                found = Some((i, lvl));
                break;
            }
        }
    }

    let Some((index, level)) = found else {
        return Err(format!(
            "section \"{wanted}\" was not found in the document"
        ));
    };

    let mut end = lines.len();
    for (i, line) in lines.iter().enumerate().skip(index + 1) {
        if let Some((lvl, _)) = parse_markdown_heading(line)
            && lvl <= level
        {
            end = i;
            break;
        }
    }

    let normalized_body_crlf = body.replace("\r\n", "\n");
    let normalized_body = js_trim_end(&normalized_body_crlf);

    let mut next: Vec<&str> = Vec::with_capacity(lines.len() + 4);
    next.extend_from_slice(&lines[..=index]);
    next.push("");
    next.extend(normalized_body.split('\n'));
    next.push("");
    next.extend_from_slice(&lines[end..]);
    Ok(next.join(eol))
}

/// Port of `flipCheckbox` (`src/main/extensions/openspec-hub/writes.ts:98`).
pub fn flip_checkbox(line: String, done: bool) -> Result<String, String> {
    if line.contains(['\u{2028}', '\u{2029}']) {
        return Err("the item line changed shape".into());
    }
    let cr = if line.ends_with('\r') { "\r" } else { "" };
    let core = line.strip_suffix('\r').unwrap_or(&line);
    if core.contains('\r') {
        return Err("the item line changed shape".into());
    }
    let Some((m1, _, m3, m4)) = parse_checkbox_line(core) else {
        return Err("the item line changed shape".into());
    };
    let mark = if done { 'x' } else { ' ' };
    Ok(format!("{m1}{mark}{m3}{m4}{cr}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_blocks_and_clean_text() {
        let input = "Hello\n```hub-read\n{\"docId\":\"prd\"}\n```\n\n\nWorld";
        let out = extract_blocks(input.into()).expect("extract");
        assert_eq!(out["blocks"][0]["type"], "read");
        assert_eq!(out["blocks"][0]["body"], "{\"docId\":\"prd\"}");
        assert_eq!(out["cleanText"], "Hello\n\nWorld");
    }

    #[test]
    fn clip_handles_utf16_and_edge_max() {
        assert_eq!(
            clip("a\u{1F44D}b".into(), 2.0).expect("clip"),
            json!({ "$utf16": [97, 55357, 8230] })
        );
        assert_eq!(clip("hello".into(), 10.0).expect("clip"), json!("hello"));
        assert_eq!(clip("hello".into(), 0.0).expect("clip"), json!("\u{2026}"));
        assert_eq!(clip("hello".into(), -0.0).expect("clip"), json!("\u{2026}"));
        assert_eq!(
            clip("hello".into(), -1.0).expect("clip"),
            json!("hell\u{2026}")
        );
        assert_eq!(
            clip("hello".into(), f64::NAN).expect("clip"),
            json!("\u{2026}")
        );
    }

    #[test]
    fn safe_join_allows_colons_inside_change_id() {
        let res = safe_join("missing_proj", "openspec/changes/a:b:c/proposal.md");
        assert!(res.is_ok(), "unexpected error: {res:?}");
    }

    #[test]
    fn derive_stage_transitions() {
        assert_eq!(
            derive_stage(json!({"archived": true, "artifactsDone": 0, "artifactTotal": 3, "completedTasks": 0, "totalTasks": 2})).unwrap(),
            "archived"
        );
        assert_eq!(
            derive_stage(json!({"archived": false, "artifactsDone": 1, "artifactTotal": 3, "completedTasks": 0, "totalTasks": 2})).unwrap(),
            "draft"
        );
        assert_eq!(
            derive_stage(json!({"archived": false, "artifactsDone": 3, "artifactTotal": 3, "completedTasks": 0, "totalTasks": 2})).unwrap(),
            "ready-for-review"
        );
        assert_eq!(
            derive_stage(json!({"archived": false, "artifactsDone": 3, "artifactTotal": 3, "completedTasks": 1, "totalTasks": 2})).unwrap(),
            "in-implementation"
        );
        assert_eq!(
            derive_stage(json!({"archived": false, "artifactsDone": 3, "artifactTotal": 3, "completedTasks": 2, "totalTasks": 2})).unwrap(),
            "ready-to-archive"
        );
    }

    #[test]
    fn replace_section_and_flip_checkbox_preserve_eol() {
        let md = "# Doc\r\n## Overview\r\nOld\r\n## Next\r\nKeep";
        let updated = replace_section(md.into(), "Overview".into(), "New line  ".into()).unwrap();
        assert_eq!(
            updated,
            "# Doc\r\n## Overview\r\n\r\nNew line\r\n\r\n## Next\r\nKeep"
        );
        assert_eq!(
            flip_checkbox("  - [ ] item\r".into(), true).unwrap(),
            "  - [x] item\r"
        );
        assert!(flip_checkbox("bad".into(), true).is_err());
    }

    #[test]
    fn security_rejects_traversal_and_env() {
        assert!(assert_safe_id(json!("valid-1"), "id".into()).is_ok());
        assert!(assert_safe_id(json!("BAD"), "id".into()).is_err());
        assert!(read_project_file("fixtures/demo-proj".into(), "../x".into()).is_err());
        assert!(read_project_file("fixtures/demo-proj".into(), "docs/.env".into()).is_err());
    }

    #[test]
    fn parse_delta_markdown_extracts_scenarios() {
        let md = "## ADDED Requirements\n### Requirement: Auth\nMust login.\n#### Scenario: Ok\nGiven u\nThen ok";
        let out = parse_delta_markdown("auth".into(), md.into()).unwrap();
        assert_eq!(out[0]["operation"], "ADDED");
        assert_eq!(out[0]["requirements"][0]["name"], "Auth");
        assert_eq!(out[0]["requirements"][0]["scenarios"][0]["name"], "Ok");
    }
}
