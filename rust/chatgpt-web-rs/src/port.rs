//! The Rust port of `src/main/engines/chatgpt-web/`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

const CHATGPT_ORIGIN: &str = "https://chatgpt.com";

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// Minimal WHATWG URL parser returning `(origin, pathname)` for HTTP(S) URLs.
fn parse_http_url(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim_matches(|c: char| c <= '\u{0020}');
    let mut cleaned = String::with_capacity(trimmed.len());
    for c in trimmed.chars() {
        if !matches!(c, '\t' | '\n' | '\r') {
            cleaned.push(c);
        }
    }
    let colon = cleaned.find(':')?;
    let scheme = cleaned[..colon].to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let after_colon = &cleaned[colon + 1..];
    let rest = after_colon.trim_start_matches('/');
    // Require at least two slashes after http:/https: in absolute URLs without base.
    if after_colon.len() - rest.len() < 1 {
        return None;
    }
    let auth_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..auth_end];
    if authority.is_empty() {
        return None;
    }
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    if host_port.is_empty() {
        return None;
    }
    let (host, port) = if host_port.starts_with('[') {
        let end_bracket = host_port.find(']')?;
        let h = &host_port[..=end_bracket];
        let after = &host_port[end_bracket + 1..];
        let p = after.strip_prefix(':');
        (h.to_ascii_lowercase(), p)
    } else if let Some(idx) = host_port.rfind(':') {
        let p = &host_port[idx + 1..];
        if !p.is_empty() && !p.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        (
            host_port[..idx].to_ascii_lowercase(),
            if p.is_empty() { None } else { Some(p) },
        )
    } else {
        (host_port.to_ascii_lowercase(), None)
    };
    if host.is_empty()
        || host
            .chars()
            .any(|c| matches!(c, ' ' | '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`'))
    {
        return None;
    }
    let normalized_port = match (scheme.as_str(), port) {
        ("http", Some("80")) | ("https", Some("443")) => None,
        (_, Some(p)) => Some(p.parse::<u16>().ok()?.to_string()),
        _ => None,
    };
    let origin = match normalized_port {
        Some(p) => format!("{scheme}://{host}:{p}"),
        None => format!("{scheme}://{host}"),
    };
    let path_and_more = &rest[auth_end..];
    let raw_path = match path_and_more.find(['?', '#']) {
        Some(idx) => &path_and_more[..idx],
        None => path_and_more,
    };
    let pathname = normalize_url_pathname(if raw_path.is_empty() { "/" } else { raw_path });
    Some((origin, pathname))
}

fn normalize_url_pathname(raw: &str) -> String {
    let replaced = raw.replace('\\', "/");
    let has_trailing = replaced.ends_with('/');
    let mut segs: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            other => segs.push(other),
        }
    }
    if segs.is_empty() {
        return "/".to_string();
    }
    let mut out = format!("/{}", segs.join("/"));
    if (has_trailing || replaced.ends_with("/.") || replaced.ends_with("/.."))
        && !out.ends_with('/')
    {
        out.push('/');
    }
    out
}

/// Match `/\/g\/(g-p-[a-zA-Z0-9]+(?:-[a-zA-Z0-9_-]+)?)/`.
fn match_project_path(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 7 <= bytes.len() {
        if bytes[i..].starts_with(b"/g/g-p-") {
            let start = i + 3; // start of g-p-
            let mut j = start + 4;
            while j < bytes.len() && bytes[j].is_ascii_alphanumeric() {
                j += 1;
            }
            if j > start + 4 {
                if j + 1 < bytes.len()
                    && bytes[j] == b'-'
                    && (bytes[j + 1].is_ascii_alphanumeric()
                        || bytes[j + 1] == b'_'
                        || bytes[j + 1] == b'-')
                {
                    j += 1;
                    while j < bytes.len()
                        && (bytes[j].is_ascii_alphanumeric()
                            || bytes[j] == b'_'
                            || bytes[j] == b'-')
                    {
                        j += 1;
                    }
                }
                return Some(s[start..j].to_string());
            }
        }
        i += 1;
    }
    None
}

/// Match `/^(g-p-[a-zA-Z0-9]+)(?:-(.+))?$/`.
fn match_project_ref(candidate: &str) -> Option<(String, Option<String>)> {
    let rest = candidate.strip_prefix("g-p-")?;
    let alnum_len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric())
        .count();
    if alnum_len == 0 {
        return None;
    }
    let project_id = candidate[..4 + alnum_len].to_string();
    let tail = &rest[alnum_len..];
    if tail.is_empty() {
        return Some((project_id, None));
    }
    let slug = tail.strip_prefix('-')?;
    if slug.is_empty()
        || slug
            .chars()
            .any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
    {
        return None;
    }
    Some((project_id, Some(slug.to_string())))
}

/// Match `/(?:^|\/)(?:c|uc)\/([a-zA-Z0-9-]+)/`.
fn match_conversation_path(pathname: &str) -> Option<String> {
    let bytes = pathname.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let prefix_len = if (i == 0 || bytes[i - 1] == b'/') && bytes[i..].starts_with(b"c/") {
            Some(2)
        } else if (i == 0 || bytes[i - 1] == b'/') && bytes[i..].starts_with(b"uc/") {
            Some(3)
        } else {
            None
        };
        if let Some(plen) = prefix_len {
            let start = i + plen;
            let mut j = start;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
                j += 1;
            }
            if j > start {
                return Some(pathname[start..j].to_string());
            }
        }
        i += 1;
    }
    None
}

/// Port of `parseChatGptProjectInput` (`src/main/engines/chatgpt-web/chatgpt-project-binding.ts:39`).
pub fn parse_chat_gpt_project_input(input: String) -> Result<Option<Value>, String> {
    let trimmed = trim_js(&input);
    if trimmed.is_empty() {
        return Ok(None);
    }

    let candidate_ref = if let Some((origin, pathname)) = parse_http_url(trimmed) {
        if origin == CHATGPT_ORIGIN {
            match_project_path(&pathname).unwrap_or_default()
        } else {
            String::new()
        }
    } else if let Some(found) = match_project_path(trimmed) {
        found
    } else if trimmed.starts_with("g-p-") {
        trimmed.split('/').next().unwrap_or("").to_string()
    } else {
        String::new()
    };

    if candidate_ref.is_empty() {
        return Ok(None);
    }

    let Some((project_id, slug)) = match_project_ref(&candidate_ref) else {
        return Ok(None);
    };

    let mut obj = serde_json::Map::new();
    obj.insert("projectRef".to_string(), json!(candidate_ref));
    obj.insert("projectId".to_string(), json!(project_id));
    if let Some(s) = slug {
        obj.insert("slug".to_string(), json!(s));
    }
    obj.insert(
        "projectUrl".to_string(),
        json!(format!("{CHATGPT_ORIGIN}/g/{candidate_ref}/project")),
    );
    Ok(Some(Value::Object(obj)))
}

/// Port of `parseChatGptConversationUrl` (`src/main/engines/chatgpt-web/chatgpt-project-binding.ts:75`).
pub fn parse_chat_gpt_conversation_url(url: String) -> Result<Option<Value>, String> {
    let Some((origin, pathname)) = parse_http_url(&url) else {
        return Ok(None);
    };
    if origin != CHATGPT_ORIGIN {
        return Ok(None);
    }
    let Some(chat_id) = match_conversation_path(&pathname) else {
        return Ok(None);
    };
    let project_ref = match_project_path(&pathname);
    let mut obj = serde_json::Map::new();
    if let Some(pref) = project_ref {
        obj.insert("projectRef".to_string(), json!(pref));
    }
    obj.insert("chatId".to_string(), json!(chat_id));
    Ok(Some(Value::Object(obj)))
}

fn item_name_trimmed(item: &Value) -> Result<&str, String> {
    let obj = item.as_object().ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
    })?;
    let name = obj.get("name").and_then(Value::as_str).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
    })?;
    Ok(trim_js(name))
}

fn item_raw_link(item: &Value) -> &str {
    let Some(obj) = item.as_object() else {
        return "";
    };
    if let Some(s) = obj.get("href").and_then(Value::as_str)
        && !s.is_empty()
    {
        return s;
    }
    if let Some(s) = obj.get("url").and_then(Value::as_str)
        && !s.is_empty()
    {
        return s;
    }
    ""
}

fn with_name(mut parsed: Value, name: &str) -> Value {
    if let Some(obj) = parsed.as_object_mut() {
        obj.insert("name".to_string(), json!(name));
    }
    parsed
}

/// Port of `matchProjectByNameOrPrefix` (`src/main/engines/chatgpt-web/chatgpt-project-binding.ts:109`).
pub fn match_project_by_name_or_prefix(
    project_name: String,
    items: Value,
) -> Result<Option<Value>, String> {
    let target = trim_js(&project_name).to_lowercase();
    if target.is_empty() {
        return Ok(None);
    }
    let items = items
        .as_array()
        .ok_or_else(|| "TypeError: items is not iterable".to_string())?;

    for item in items {
        let name = item_name_trimmed(item)?;
        let clean_name = name.to_lowercase();
        let raw_link = item_raw_link(item);
        if clean_name == target
            && !raw_link.is_empty()
            && let Some(parsed) = parse_chat_gpt_project_input(raw_link.to_string())?
        {
            return Ok(Some(with_name(parsed, name)));
        }
    }

    for item in items {
        let name = item_name_trimmed(item)?;
        let clean_name = name.to_lowercase();
        let raw_link = item_raw_link(item);
        if (clean_name.starts_with(&target) || target.starts_with(&clean_name))
            && !raw_link.is_empty()
            && let Some(parsed) = parse_chat_gpt_project_input(raw_link.to_string())?
        {
            return Ok(Some(with_name(parsed, name)));
        }
    }

    for item in items {
        let raw_link = item_raw_link(item);
        if raw_link.is_empty() {
            continue;
        }
        if let Some(parsed) = parse_chat_gpt_project_input(raw_link.to_string())?
            && let Some(slug) = parsed.get("slug").and_then(Value::as_str)
        {
            let slug_lower = slug.to_lowercase();
            if slug_lower == target || slug_lower.starts_with(&target) {
                let name = item_name_trimmed(item)?;
                return Ok(Some(with_name(parsed, name)));
            }
        }
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_project_inputs() {
        let res =
            parse_chat_gpt_project_input("https://chatgpt.com/g/g-p-abc123-my-proj/project".into())
                .unwrap()
                .unwrap();
        assert_eq!(res["projectId"], "g-p-abc123");
        assert_eq!(res["slug"], "my-proj");
        assert_eq!(
            res["projectUrl"],
            "https://chatgpt.com/g/g-p-abc123-my-proj/project"
        );
    }

    #[test]
    fn parses_conversation_urls() {
        let res = parse_chat_gpt_conversation_url(
            "https://chatgpt.com/g/g-p-abc123-proj/c/chat-456".into(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(res["projectRef"], "g-p-abc123-proj");
        assert_eq!(res["chatId"], "chat-456");
    }

    #[test]
    fn matches_projects_by_exact_prefix_or_slug() {
        let items = json!([
            { "name": "Other", "href": "/g/g-p-111-nd-dsh/project" },
            { "name": "ND Workspace", "href": "/g/g-p-222-ws/project" },
        ]);
        let matched = match_project_by_name_or_prefix("nd-dsh".into(), items)
            .unwrap()
            .unwrap();
        assert_eq!(matched["projectId"], "g-p-111");
    }
}
