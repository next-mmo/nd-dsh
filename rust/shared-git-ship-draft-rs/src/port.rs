//! The Rust port of `src/shared/git-ship-draft.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const MAX_COMPARE_TITLE_LENGTH: usize = 200;
const MAX_COMPARE_BODY_LENGTH: usize = 1500;

fn is_marker(value: &Value) -> bool {
    let Some(obj) = value.as_object() else {
        return false;
    };
    obj.len() == 1
        && (obj.contains_key("$undefined")
            || obj.contains_key("$num")
            || obj.contains_key("$utf16")
            || obj.contains_key("$bigint")
            || obj.contains_key("$date")
            || obj.contains_key("$bytes")
            || obj.contains_key("$buffer")
            || obj.contains_key("$map")
            || obj.contains_key("$set"))
}

fn is_plain_object(value: &Value) -> Option<&Map<String, Value>> {
    match value {
        Value::Object(map) if !is_marker(value) => Some(map),
        _ => None,
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_safe_branch_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-' || b == b'/'
}

/// Port of `isValidBranchRef` (`src/shared/git-ship-draft.ts:186`).
pub fn is_valid_branch_ref(branch: Option<String>) -> Result<bool, String> {
    let Some(branch) = branch else {
        return Ok(false);
    };
    if branch.is_empty() || branch.len() > 256 {
        return Ok(false);
    }
    if !branch.bytes().all(is_safe_branch_char) {
        return Ok(false);
    }
    Ok(!branch.starts_with('-')
        && !branch.starts_with('/')
        && !branch.ends_with('/')
        && !branch.ends_with(".lock")
        && !branch.contains("..")
        && !branch.contains("//"))
}

fn matches_provider_boundary(lower: &str, keyword: &str) -> bool {
    for (idx, _) in lower.match_indices(keyword) {
        let before_ok = idx == 0 || lower.as_bytes()[idx - 1] == b'.';
        let after_idx = idx + keyword.len();
        let after_ok =
            after_idx == lower.len() || matches!(lower.as_bytes()[after_idx], b'.' | b'-');
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

/// Port of `detectRemoteProvider` (`src/shared/git-ship-draft.ts:199`).
pub fn detect_remote_provider(host: String) -> Result<String, String> {
    let lower = host.to_lowercase();
    if lower == "github.com"
        || lower.ends_with(".github.com")
        || matches_provider_boundary(&lower, "github")
    {
        return Ok("github".to_string());
    }
    if lower == "gitlab.com"
        || lower.ends_with(".gitlab.com")
        || matches_provider_boundary(&lower, "gitlab")
    {
        return Ok("gitlab".to_string());
    }
    Ok("unknown".to_string())
}

fn is_safe_host(host: &str) -> bool {
    let bytes = host.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let first = bytes[0];
    let last = bytes[bytes.len() - 1];
    if !first.is_ascii_alphanumeric() || !last.is_ascii_alphanumeric() {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

fn is_safe_path_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg != "."
        && seg != ".."
        && seg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}

fn normalize_http_pathname(raw_path: &str) -> String {
    let replaced = raw_path.replace('\\', "/");
    let mut stack: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            stack.pop();
        } else {
            stack.push(seg);
        }
    }
    stack.join("/")
}

fn is_scp_user_or_host_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-'
}

fn parse_url_scheme_input(trimmed: &str) -> Option<(String, String, String)> {
    let lower = trimmed.to_ascii_lowercase();
    let scheme = if lower.starts_with("https://") {
        "https"
    } else if lower.starts_with("http://") {
        "http"
    } else if lower.starts_with("ssh://") {
        "ssh"
    } else {
        return None;
    };

    let after_scheme = &trimmed[scheme.len() + 3..];
    let authority_end = after_scheme
        .find(['/', '\\', '?', '#'])
        .unwrap_or(after_scheme.len());
    let authority = &after_scheme[..authority_end];
    if authority.is_empty() {
        return None;
    }

    let host_port = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };

    let (host_raw, port_raw) = if let Some(colon) = host_port.rfind(':') {
        if host_port.starts_with('[') && !host_port[..colon].ends_with(']') {
            (host_port, "")
        } else {
            (&host_port[..colon], &host_port[colon + 1..])
        }
    } else {
        (host_port, "")
    };

    let host = host_raw.to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }

    let mut port = String::new();
    if !port_raw.is_empty() {
        if !port_raw.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let port_num: u16 = port_raw.parse().ok()?;
        if (scheme == "https" || scheme == "http") && port_num != 443 && port_num != 80 {
            port = format!(":{port_num}");
        }
    }

    let rest = &after_scheme[authority_end..];
    let path_end = rest.find(['?', '#']).unwrap_or(rest.len());
    let path_part = &rest[..path_end];
    let raw_path = if scheme == "ssh" {
        path_part.trim_start_matches('/').to_string()
    } else {
        normalize_http_pathname(path_part)
    };

    Some((host, raw_path, port))
}

fn parse_scp_input(trimmed: &str) -> Option<(String, String)> {
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return None;
    }

    let after_at = match trimmed.find('@') {
        Some(at) => {
            let user = &trimmed[..at];
            if user.is_empty() || !user.bytes().all(is_scp_user_or_host_char) {
                return None;
            }
            &trimmed[at + 1..]
        }
        None => trimmed,
    };

    let colon = after_at.find(':')?;
    let host_raw = &after_at[..colon];
    let path_raw = &after_at[colon + 1..];
    if host_raw.is_empty()
        || !host_raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return None;
    }
    if path_raw.is_empty() || path_raw.starts_with('/') {
        return None;
    }

    Some((
        host_raw.to_ascii_lowercase(),
        path_raw.trim_start_matches('/').to_string(),
    ))
}

/// Port of `parseGitRemoteUrl` (`src/shared/git-ship-draft.ts:214`).
pub fn parse_git_remote_url(raw_url: Option<String>) -> Result<Option<serde_json::Value>, String> {
    let Some(raw) = raw_url else {
        return Ok(None);
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let trimmed = js_trim(&raw);
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|c| c.is_whitespace() || c == '\u{FEFF}' || (c as u32) <= 0x1f)
    {
        return Ok(None);
    }

    let (host, raw_path, port) = if let Some(parsed) = parse_url_scheme_input(trimmed) {
        parsed
    } else if !trimmed.contains("://") {
        let Some((h, p)) = parse_scp_input(trimmed) else {
            return Ok(None);
        };
        (h, p, String::new())
    } else {
        return Ok(None);
    };

    if !is_safe_host(&host) {
        return Ok(None);
    }

    let no_trailing = raw_path.trim_end_matches('/');
    let cleaned_path = if no_trailing.len() >= 4
        && no_trailing.as_bytes()[no_trailing.len() - 4..].eq_ignore_ascii_case(b".git")
    {
        &no_trailing[..no_trailing.len() - 4]
    } else {
        no_trailing
    };

    let segments: Vec<&str> = cleaned_path.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 2 || segments.iter().any(|s| !is_safe_path_segment(s)) {
        return Ok(None);
    }

    let repo_path = segments.join("/");
    let provider = detect_remote_provider(host.clone())?;
    let web_url = format!("https://{host}{port}/{repo_path}");

    let mut out = Map::new();
    out.insert("provider".to_string(), Value::String(provider));
    out.insert("host".to_string(), Value::String(host));
    out.insert("repoPath".to_string(), Value::String(repo_path));
    out.insert("webUrl".to_string(), Value::String(web_url));
    Ok(Some(Value::Object(out)))
}

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        let unescaped = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unescaped {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn encode_branch_ref(branch: &str) -> String {
    branch
        .split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/")
}

fn url_search_params_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b == b' ' {
            out.push('+');
        } else if b.is_ascii_alphanumeric() || matches!(b, b'*' | b'-' | b'.' | b'_') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn encode_query_params(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| {
            format!(
                "{}={}",
                url_search_params_component(k),
                url_search_params_component(v)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn truncate_text(value: &str, max_length: usize) -> String {
    let units: Vec<u16> = value.encode_utf16().collect();
    if units.len() <= max_length {
        return value.to_string();
    }
    let keep = max_length.saturating_sub(1).max(1);
    let sliced = String::from_utf16_lossy(&units[..keep.min(units.len())]);
    let trimmed = sliced.trim_end_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    format!("{trimmed}\u{2026}")
}

fn optional_trimmed_field(
    record: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, String> {
    match record.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) if crate::js::is_undefined(v) => Ok(None),
        Some(Value::String(s)) => {
            let trimmed = js_trim(s);
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        Some(_) => Err(format!("TypeError: options.{key}?.trim is not a function")),
    }
}

/// Port of `buildCompareUrl` (`src/shared/git-ship-draft.ts:278`).
pub fn build_compare_url(options: serde_json::Value) -> Result<serde_json::Value, String> {
    if options.is_null() || crate::js::is_undefined(&options) {
        return Err(format!(
            "TypeError: Cannot read properties of {} (reading 'remoteUrl')",
            if options.is_null() {
                "null"
            } else {
                "undefined"
            }
        ));
    }

    let obj = is_plain_object(&options);
    let remote_url = obj
        .and_then(|m| m.get("remoteUrl"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let Some(remote_val) = parse_git_remote_url(remote_url)? else {
        return Ok(Value::Null);
    };
    let provider = remote_val
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    if provider == "unknown" {
        return Ok(Value::Null);
    }

    let head_branch = obj
        .and_then(|m| m.get("headBranch"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if !is_valid_branch_ref(head_branch.clone())? {
        return Ok(Value::Null);
    }
    let head = head_branch.unwrap_or_default();

    let base_raw = match obj.and_then(|m| m.get("baseBranch")) {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => return Ok(Value::Null),
    };
    if let Some(b) = base_raw
        && !b.is_empty()
        && !is_valid_branch_ref(Some(b.to_string()))?
    {
        return Ok(Value::Null);
    }

    let empty_map = Map::new();
    let map_ref = obj.unwrap_or(&empty_map);
    let title = optional_trimmed_field(map_ref, "title")?;
    let body = optional_trimmed_field(map_ref, "body")?;

    let base = base_raw.filter(|b| !b.is_empty() && *b != head);
    let web_url = remote_val
        .get("webUrl")
        .and_then(Value::as_str)
        .unwrap_or("");

    let url_string = if provider == "github" {
        let compare_path = match base {
            Some(b) => format!("{}...{}", encode_branch_ref(b), encode_branch_ref(&head)),
            None => encode_branch_ref(&head),
        };
        let mut pairs: Vec<(&str, String)> = vec![("expand", "1".to_string())];
        if let Some(ref t) = title {
            pairs.push(("title", truncate_text(t, MAX_COMPARE_TITLE_LENGTH)));
        }
        if let Some(ref b) = body {
            pairs.push(("body", truncate_text(b, MAX_COMPARE_BODY_LENGTH)));
        }
        let pair_refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        format!(
            "{web_url}/compare/{compare_path}?{}",
            encode_query_params(&pair_refs)
        )
    } else {
        let mut pairs: Vec<(&str, String)> = vec![("merge_request[source_branch]", head.clone())];
        if let Some(b) = base {
            pairs.push(("merge_request[target_branch]", b.to_string()));
        }
        if let Some(ref t) = title {
            pairs.push((
                "merge_request[title]",
                truncate_text(t, MAX_COMPARE_TITLE_LENGTH),
            ));
        }
        if let Some(ref b) = body {
            pairs.push((
                "merge_request[description]",
                truncate_text(b, MAX_COMPARE_BODY_LENGTH),
            ));
        }
        let pair_refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        format!(
            "{web_url}/-/merge_requests/new?{}",
            encode_query_params(&pair_refs)
        )
    };

    if url_string.starts_with("https://") {
        Ok(Value::String(url_string))
    } else {
        Ok(Value::Null)
    }
}

/// Port of `inferDefaultBaseBranch` (`src/shared/git-ship-draft.ts:317`).
pub fn infer_default_base_branch(branches: serde_json::Value) -> Result<String, String> {
    let arr = match &branches {
        Value::Array(items) => items,
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'some')".to_string());
        }
        v if crate::js::is_undefined(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'some')".to_string(),
            );
        }
        _ => return Err("TypeError: branches.some is not a function".to_string()),
    };

    let has_branch = |target: &str| -> Result<bool, String> {
        for b in arr {
            if b.is_null() || crate::js::is_undefined(b) {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'name')".to_string()
                );
            }
            if b.get("name").and_then(Value::as_str) == Some(target) {
                return Ok(true);
            }
        }
        Ok(false)
    };

    if has_branch("main")? {
        return Ok("main".to_string());
    }
    if has_branch("master")? {
        return Ok("master".to_string());
    }
    Ok("main".to_string())
}

/// Port of `preferredRemoteName` (`src/shared/git-ship-draft.ts:323`).
pub fn preferred_remote_name(remotes: Vec<String>) -> Result<serde_json::Value, String> {
    if remotes.iter().any(|r| r == "origin") {
        return Ok(Value::String("origin".to_string()));
    }
    Ok(match remotes.into_iter().next() {
        Some(first) => Value::String(first),
        None => Value::Null,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_branch_refs() {
        assert!(is_valid_branch_ref(Some("feat/x-1.0".into())).unwrap());
        assert!(!is_valid_branch_ref(Some("-bad".into())).unwrap());
        assert!(!is_valid_branch_ref(Some("a..b".into())).unwrap());
        assert!(!is_valid_branch_ref(None).unwrap());
    }

    #[test]
    fn parses_https_and_scp_git_remotes() {
        let gh = parse_git_remote_url(Some("https://github.com/acme/app.git".into()))
            .unwrap()
            .unwrap();
        assert_eq!(gh["provider"], "github");
        assert_eq!(gh["webUrl"], "https://github.com/acme/app");

        let scp = parse_git_remote_url(Some("git@gitlab.com:group/sub/app.git".into()))
            .unwrap()
            .unwrap();
        assert_eq!(scp["provider"], "gitlab");
        assert_eq!(scp["repoPath"], "group/sub/app");

        assert!(
            parse_git_remote_url(Some("C:\\repo\\app".into()))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn builds_compare_urls() {
        let gh = build_compare_url(json!({
            "remoteUrl": "https://github.com/acme/app.git",
            "headBranch": "feat/a",
            "baseBranch": "main",
            "title": "feat: a"
        }))
        .unwrap();
        let gh_str = gh.as_str().unwrap();
        assert!(gh_str.starts_with(
            "https://github.com/acme/app/compare/main...feat/a?expand=1&title=feat%3A+a"
        ));
    }

    #[test]
    fn infers_base_branch_and_remote() {
        assert_eq!(
            infer_default_base_branch(json!([{ "name": "dev" }, { "name": "master" }])).unwrap(),
            "master"
        );
        assert_eq!(
            preferred_remote_name(vec!["upstream".into(), "origin".into()]).unwrap(),
            Value::String("origin".to_string())
        );
        assert_eq!(preferred_remote_name(vec![]).unwrap(), Value::Null);
    }
}
