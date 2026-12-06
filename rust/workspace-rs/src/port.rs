//! The Rust port of `src/main/workspace/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::cmp::Ordering;

const SUGGEST_RESULT_LIMIT: usize = 50;

/// Checks JS `String.prototype.trim` whitespace characters (Unicode White_Space + LineTerminator + BOM).
fn is_js_whitespace(ch: char) -> bool {
    ch.is_whitespace() || ch == '\u{FEFF}'
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

#[cfg(windows)]
fn is_win_sep(b: u8) -> bool {
    b == b'/' || b == b'\\'
}

#[cfg(not(windows))]
fn is_posix_sep(b: u8) -> bool {
    b == b'/'
}

/// Port of Node.js `path.normalizeString` (dot/dotdot resolution).
fn normalize_string(
    path: &str,
    allow_above_root: bool,
    separator: &str,
    is_sep: fn(u8) -> bool,
) -> String {
    let bytes = path.as_bytes();
    let mut res = String::new();
    let mut last_segment_length = 0usize;
    let mut last_slash: isize = -1;
    let mut dots = 0usize;

    for i in 0..=bytes.len() {
        let code = if i < bytes.len() { bytes[i] } else { b'/' };
        let at_end = i == bytes.len();

        if at_end || is_sep(code) {
            if last_slash == (i as isize) - 1 || dots == 1 {
                // Skip empty segment or "."
            } else if dots == 2 {
                if res.len() < 2 || last_segment_length != 2 || !res.ends_with("..") {
                    if res.len() > 2 {
                        if let Some(last_sep_idx) = res.rfind(separator) {
                            res.truncate(last_sep_idx);
                            last_segment_length = res
                                .rfind(separator)
                                .map_or(res.len(), |idx| res.len() - idx - separator.len());
                        } else {
                            res.clear();
                            last_segment_length = 0;
                        }
                        last_slash = i as isize;
                        dots = 0;
                        continue;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        last_slash = i as isize;
                        dots = 0;
                        continue;
                    }
                }
                if allow_above_root {
                    if !res.is_empty() {
                        res.push_str(separator);
                    }
                    res.push_str("..");
                    last_segment_length = 2;
                }
            } else {
                let start = (last_slash + 1) as usize;
                let seg = &path[start..i];
                if !res.is_empty() {
                    res.push_str(separator);
                }
                res.push_str(seg);
                last_segment_length = i - start;
            }
            last_slash = i as isize;
            dots = 0;
        } else if code == b'.' && dots != usize::MAX {
            dots += 1;
        } else {
            dots = usize::MAX;
        }
    }

    res
}

fn cwd_string() -> String {
    std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(windows)]
fn win32_resolve(paths: &[&str]) -> String {
    let mut resolved_device = String::new();
    let mut resolved_tail = String::new();
    let mut resolved_absolute = false;

    let mut i = paths.len() as isize - 1;
    while i >= -1 {
        let owned_path: String;
        let path: &str = if i >= 0 {
            paths[i as usize]
        } else if resolved_device.is_empty() {
            owned_path = cwd_string();
            &owned_path
        } else {
            let env_key = format!("={resolved_device}");
            let fallback = std::env::var(&env_key).unwrap_or_else(|_| cwd_string());
            let same_drive = fallback.len() >= 2
                && fallback.as_bytes()[1] == b':'
                && fallback[..2].eq_ignore_ascii_case(&resolved_device);
            owned_path = if same_drive {
                fallback
            } else {
                format!("{resolved_device}\\")
            };
            &owned_path
        };

        if path.is_empty() {
            i -= 1;
            continue;
        }

        let bytes = path.as_bytes();
        let len = bytes.len();
        let mut root_end = 0usize;
        let mut device = String::new();
        let mut is_absolute = false;

        if len == 1 {
            if is_win_sep(bytes[0]) {
                root_end = 1;
                is_absolute = true;
            }
        } else if is_win_sep(bytes[0]) {
            is_absolute = true;
            if is_win_sep(bytes[1]) {
                let mut j = 2usize;
                let mut last = j;
                while j < len && !is_win_sep(bytes[j]) {
                    j += 1;
                }
                if j < len && j != last {
                    let first_part = &path[last..j];
                    last = j;
                    while j < len && is_win_sep(bytes[j]) {
                        j += 1;
                    }
                    if j < len && j != last {
                        last = j;
                        while j < len && !is_win_sep(bytes[j]) {
                            j += 1;
                        }
                        if j == len {
                            device = format!("\\\\{first_part}\\{}", &path[last..]);
                            root_end = j;
                        } else if j != last {
                            device = format!("\\\\{first_part}\\{}", &path[last..j]);
                            root_end = j;
                        }
                    }
                }
            } else {
                root_end = 1;
            }
        } else if bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            device = path[..2].to_string();
            root_end = 2;
            if len > 2 && is_win_sep(bytes[2]) {
                is_absolute = true;
                root_end = 3;
            }
        }

        if !device.is_empty() {
            if !resolved_device.is_empty() {
                if !device.eq_ignore_ascii_case(&resolved_device) {
                    i -= 1;
                    continue;
                }
            } else {
                resolved_device = device;
            }
        }

        if resolved_absolute {
            if !resolved_device.is_empty() {
                break;
            }
        } else {
            let tail = &path[root_end..];
            resolved_tail = if resolved_tail.is_empty() {
                tail.to_string()
            } else {
                format!("{tail}\\{resolved_tail}")
            };
            resolved_absolute = is_absolute;
            if is_absolute && !resolved_device.is_empty() {
                break;
            }
        }

        i -= 1;
    }

    let normalized_tail = normalize_string(&resolved_tail, !resolved_absolute, "\\", is_win_sep);
    if resolved_absolute {
        format!("{resolved_device}\\{normalized_tail}")
    } else {
        let combined = format!("{resolved_device}{normalized_tail}");
        if combined.is_empty() {
            ".".to_string()
        } else {
            combined
        }
    }
}

#[cfg(not(windows))]
fn posix_resolve(paths: &[&str]) -> String {
    let mut resolved_path = String::new();
    let mut resolved_absolute = false;
    let mut i = paths.len() as isize - 1;
    while i >= -1 && !resolved_absolute {
        let owned_path: String;
        let path: &str = if i >= 0 {
            paths[i as usize]
        } else {
            owned_path = cwd_string();
            &owned_path
        };
        if path.is_empty() {
            i -= 1;
            continue;
        }
        resolved_path = if resolved_path.is_empty() {
            path.to_string()
        } else {
            format!("{path}/{resolved_path}")
        };
        resolved_absolute = path.starts_with('/');
        i -= 1;
    }
    let normalized = normalize_string(&resolved_path, !resolved_absolute, "/", is_posix_sep);
    if resolved_absolute {
        format!("/{normalized}")
    } else if normalized.is_empty() {
        ".".to_string()
    } else {
        normalized
    }
}

fn node_path_resolve(paths: &[&str]) -> String {
    #[cfg(windows)]
    {
        win32_resolve(paths)
    }
    #[cfg(not(windows))]
    {
        posix_resolve(paths)
    }
}

/// Port of `resolveInside` (`src/main/workspace/path-utils.ts:3`).
pub fn resolve_inside(root: String, relative_path: Option<String>) -> Result<String, String> {
    let rel = relative_path.as_deref().unwrap_or(".");
    let resolved_root = node_path_resolve(&[&root]);
    let candidate = node_path_resolve(&[&resolved_root, rel]);
    let sep = std::path::MAIN_SEPARATOR;
    let prefix = format!("{resolved_root}{sep}");
    if candidate != resolved_root && !candidate.starts_with(&prefix) {
        return Err("Path escapes the selected workspace".to_string());
    }
    Ok(candidate)
}

/// Port of `isWithinWorkspace` (`src/main/workspace/path-utils.ts:24`).
pub fn is_within_workspace(root: String, candidate: String) -> Result<bool, String> {
    let resolved_root = node_path_resolve(&[&root]);
    let resolved_candidate = node_path_resolve(&[&candidate]);
    let (root_norm, candidate_norm) = if cfg!(windows) {
        (
            resolved_root.to_lowercase(),
            resolved_candidate.to_lowercase(),
        )
    } else {
        (resolved_root, resolved_candidate)
    };
    let sep = std::path::MAIN_SEPARATOR;
    let prefix = format!("{root_norm}{sep}");
    Ok(candidate_norm == root_norm || candidate_norm.starts_with(&prefix))
}

/// Port of `sessionInWorkspace` (`src/main/workspace/path-utils.ts:41`).
pub fn session_in_workspace(root: String, cwd: serde_json::Value) -> Result<bool, String> {
    let Some(cwd_str) = cwd.as_str() else {
        return Ok(true);
    };
    if trim_js(cwd_str).is_empty() {
        return Ok(true);
    }
    is_within_workspace(root, cwd_str.to_string())
}

fn basename(path: &str) -> &str {
    let slash = path.rfind('/');
    let backslash = path.rfind('\\');
    match (slash, backslash) {
        (None, None) => path,
        (Some(a), None) => &path[a + 1..],
        (None, Some(b)) => &path[b + 1..],
        (Some(a), Some(b)) => &path[a.max(b) + 1..],
    }
}

/// Approximates JS `String.prototype.localeCompare` for `en-US` collation order:
/// primary comparison is case-insensitive (punctuation/symbols < digits < letters),
/// secondary is lowercase before uppercase, tertiary is exact char order.
fn locale_compare(left: &str, right: &str) -> Ordering {
    let mut lc = left.chars();
    let mut rc = right.chars();
    let mut secondary = Ordering::Equal;
    let mut tertiary = Ordering::Equal;

    loop {
        match (lc.next(), rc.next()) {
            (None, None) => break,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) => {
                if a == b {
                    continue;
                }
                let primary_a = collation_primary(a);
                let primary_b = collation_primary(b);
                if primary_a != primary_b {
                    return primary_a.cmp(&primary_b);
                }
                if secondary == Ordering::Equal {
                    secondary = case_weight(a).cmp(&case_weight(b));
                }
                if tertiary == Ordering::Equal {
                    tertiary = a.cmp(&b);
                }
            }
        }
    }

    secondary.then(tertiary)
}

fn collation_primary(ch: char) -> (u8, u32) {
    if ch.is_ascii() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            let group = if lower.is_ascii_digit() { 1 } else { 2 };
            return (group, lower as u32);
        }
        return (0, ch as u32);
    }
    let first_lower = ch.to_lowercase().next().unwrap_or(ch);
    let group = if first_lower.is_numeric() {
        1
    } else if first_lower.is_alphabetic() {
        2
    } else {
        0
    };
    (group, first_lower as u32)
}

fn case_weight(ch: char) -> u8 {
    if ch.is_lowercase() {
        0
    } else if ch.is_uppercase() {
        1
    } else {
        2
    }
}

/// Converts a JS `limit` argument according to `Array.prototype.slice(0, limit)` semantics.
/// Note: serde deserializes JS `null` into `Option::None`, while omitted/`undefined` arrives as `Some({"$undefined": true})`.
fn resolve_slice_limit(limit: Option<&serde_json::Value>) -> usize {
    let Some(val) = limit else {
        return 0;
    };
    if crate::js::is_undefined(val) {
        return SUGGEST_RESULT_LIMIT;
    }
    let num = js_to_number(val);
    if num.is_nan() || num <= 0.0 {
        return 0;
    }
    if num.is_infinite() {
        return usize::MAX;
    }
    let truncated = num.trunc();
    if truncated >= usize::MAX as f64 {
        usize::MAX
    } else {
        truncated as usize
    }
}

fn js_to_number(val: &serde_json::Value) -> f64 {
    if let Some(n) = crate::js::as_number(val) {
        return n;
    }
    match val {
        serde_json::Value::Null => 0.0,
        serde_json::Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        serde_json::Value::String(s) => {
            let trimmed = trim_js(s);
            if trimmed.is_empty() {
                0.0
            } else {
                trimmed.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                0.0
            } else if arr.len() == 1 {
                if crate::js::is_undefined(&arr[0]) || arr[0].is_null() {
                    0.0
                } else {
                    js_to_number(&arr[0])
                }
            } else {
                f64::NAN
            }
        }
        serde_json::Value::Object(_) => f64::NAN,
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
    }
}

/// Port of `rankFileSuggestions` (`src/main/workspace/suggest.ts:63`).
pub fn rank_file_suggestions(
    entries: Vec<serde_json::Value>,
    query: String,
    limit: Option<serde_json::Value>,
) -> Result<Vec<serde_json::Value>, String> {
    let resolved_limit = resolve_slice_limit(limit.as_ref());
    let needle = trim_js(&query).to_lowercase();

    if needle.is_empty() {
        let mut sorted = entries;
        if sorted.len() >= 2 {
            for entry in &sorted {
                if entry.get("relativePath").and_then(|v| v.as_str()).is_none() {
                    return Err(
                        "TypeError: Cannot read properties of undefined (reading 'localeCompare')"
                            .to_string(),
                    );
                }
            }
            sorted.sort_by(|left, right| {
                let lp = left
                    .get("relativePath")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let rp = right
                    .get("relativePath")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                locale_compare(lp, rp)
            });
        }
        sorted.truncate(resolved_limit);
        return Ok(sorted);
    }

    let mut scored: Vec<(serde_json::Value, i32)> = Vec::new();
    for entry in entries {
        let Some(relative_path) = entry.get("relativePath").and_then(|v| v.as_str()) else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'toLowerCase')"
                    .to_string(),
            );
        };
        let path_lower = relative_path.to_lowercase();
        if !path_lower.contains(&needle) {
            continue;
        }
        let base_lower = basename(relative_path).to_lowercase();
        let mut score = 3;
        if base_lower == needle {
            score = 0;
        } else if base_lower.starts_with(&needle) {
            score = 1;
        } else if path_lower.starts_with(&needle) {
            score = 2;
        }
        if entry.get("kind").and_then(|v| v.as_str()) == Some("directory") {
            score += 1;
        }
        scored.push((entry, score));
    }

    scored.sort_by(|(le, ls), (re, rs)| {
        ls.cmp(rs).then_with(|| {
            let lp = le
                .get("relativePath")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let rp = re
                .get("relativePath")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            locale_compare(lp, rp)
        })
    });
    scored.truncate(resolved_limit);
    Ok(scored.into_iter().map(|(entry, _)| entry).collect())
}

/// Port of `legacyEscapedWorkspacePath` (`src/main/workspace/workspace-registry.ts:251`).
pub fn legacy_escaped_workspace_path(root: String) -> Result<String, String> {
    let mut result = String::with_capacity(root.len());
    let mut chars = root.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '\\' || chars.peek().is_none() {
            result.push(character);
            continue;
        }
        let escaped = chars.next().unwrap_or('\\');
        let mapped = match escaped {
            'n' => ' ',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{0008}',
            'f' => '\u{000C}',
            'v' => '\u{000B}',
            other => other,
        };
        result.push(mapped);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolve_inside_allows_root_and_descendant() {
        let root = std::env::current_dir()
            .expect("cwd")
            .to_string_lossy()
            .into_owned();
        let resolved_root = resolve_inside(root.clone(), None).expect("root");
        assert_eq!(resolved_root, node_path_resolve(&[&root]));
        let child = resolve_inside(root, Some("src/index.ts".into())).expect("child");
        assert!(child.starts_with(&resolved_root));
    }

    #[test]
    fn resolve_inside_rejects_escape() {
        let err = resolve_inside("C:\\workspace\\proj".into(), Some("..".into())).unwrap_err();
        assert_eq!(err, "Path escapes the selected workspace");
    }

    #[test]
    fn is_within_workspace_handles_case_and_siblings() {
        assert!(
            is_within_workspace(
                "C:\\Users\\Dev\\Proj".into(),
                "c:\\users\\dev\\proj\\src".into()
            )
            .unwrap()
        );
        assert!(
            !is_within_workspace(
                "C:\\Users\\Dev\\Proj".into(),
                "C:\\Users\\Dev\\Proj2".into()
            )
            .unwrap()
        );
    }

    #[test]
    fn session_in_workspace_keeps_empty_or_non_string() {
        assert!(session_in_workspace("C:\\proj".into(), json!(null)).unwrap());
        assert!(session_in_workspace("C:\\proj".into(), json!("   ")).unwrap());
        assert!(!session_in_workspace("C:\\proj".into(), json!("C:\\other")).unwrap());
    }

    #[test]
    fn rank_file_suggestions_orders_by_score_and_name() {
        let entries = vec![
            json!({"relativePath": "src/main/chat-panel.tsx", "kind": "file"}),
            json!({"relativePath": "chat.md", "kind": "file"}),
            json!({"relativePath": "docs/chat.md", "kind": "file"}),
            json!({"relativePath": "chat", "kind": "directory"}),
            json!({"relativePath": "unrelated.ts", "kind": "file"}),
        ];
        let ranked =
            rank_file_suggestions(entries.clone(), "chat".into(), Some(crate::js::undefined()))
                .unwrap();
        let paths: Vec<&str> = ranked
            .iter()
            .filter_map(|v| v.get("relativePath").and_then(|s| s.as_str()))
            .collect();
        assert_eq!(
            paths,
            vec!["chat", "chat.md", "docs/chat.md", "src/main/chat-panel.tsx"]
        );
        assert!(
            rank_file_suggestions(entries, "chat".into(), None)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn legacy_escaped_workspace_path_matches_historical_escapes() {
        let root = r"C:\Users\MT-Staff\Documents\GitHub\nd-dsh\examples\todo";
        assert_eq!(
            legacy_escaped_workspace_path(root.into()).unwrap(),
            "C:UsersMT-StaffDocumentsGitHub d-dshexamples\todo"
        );
        assert_eq!(legacy_escaped_workspace_path("a\\".into()).unwrap(), "a\\");
    }
}
