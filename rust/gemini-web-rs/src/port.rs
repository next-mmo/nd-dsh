//! The Rust port of `src/main/engines/gemini-web/`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::collections::HashSet;

const GEMINI_ORIGIN: &str = "https://gemini.google.com";
const AI_STUDIO_ORIGIN: &str = "https://aistudio.google.com";
const MODE_BUTTON_SELECTOR: &str =
    r#"bard-mode-switcher button[data-test-id="bard-mode-menu-button"]"#;
const MODE_ITEM_SELECTOR: &str = r#"gem-menu-item[data-mode-id]"#;
const MODE_MENU_TIMEOUT_MS: u32 = 2_500;
const MODE_APPLY_TIMEOUT_MS: u32 = 3_000;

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

fn collapse_js_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for c in s.chars() {
        if is_js_whitespace(c) {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            in_ws = false;
            out.push(c);
        }
    }
    trim_js(&out).to_string()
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

fn is_id_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn is_bare_chat_id(s: &str) -> bool {
    (6..=64).contains(&s.len()) && s.bytes().all(is_id_char)
}

fn is_gemini_origin(origin: &str) -> bool {
    origin == GEMINI_ORIGIN || origin.ends_with(".gemini.google.com")
}

fn is_aistudio_origin(origin: &str) -> bool {
    origin == AI_STUDIO_ORIGIN || origin.ends_with(".aistudio.google.com")
}

/// Match `/(?:^|\/)app\/([A-Za-z0-9_-]+)/`.
fn match_chat_path(pathname: &str) -> Option<String> {
    let bytes = pathname.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if (i == 0 || bytes[i - 1] == b'/') && bytes[i..].starts_with(b"app/") {
            let start = i + 4;
            let mut j = start;
            while j < bytes.len() && is_id_char(bytes[j]) {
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

/// Match `/(?:^|\/)(apps|prompts)(?:\/([A-Za-z0-9_-]+))?/i`.
fn match_aistudio_path(pathname: &str) -> Option<(String, Option<String>)> {
    let bytes = pathname.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i == 0 || bytes[i - 1] == b'/' {
            let section_len = if pathname
                .get(i..i + 4)
                .is_some_and(|s| s.eq_ignore_ascii_case("apps"))
            {
                Some(4)
            } else if pathname
                .get(i..i + 7)
                .is_some_and(|s| s.eq_ignore_ascii_case("prompts"))
            {
                Some(7)
            } else {
                None
            };
            if let Some(slen) = section_len {
                let section = pathname[i..i + slen].to_lowercase();
                let after = i + slen;
                let app_id = if after < bytes.len() && bytes[after] == b'/' {
                    let start = after + 1;
                    let mut j = start;
                    while j < bytes.len() && is_id_char(bytes[j]) {
                        j += 1;
                    }
                    if j > start {
                        Some(pathname[start..j].to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };
                return Some((section, app_id));
            }
        }
        i += 1;
    }
    None
}

/// Port of `parseGeminiSkillLinkInput` (`src/main/engines/gemini-web/gemini-project-binding.ts:41`).
pub fn parse_gemini_skill_link_input(input: String) -> Result<Option<Value>, String> {
    let trimmed = trim_js(&input);
    if trimmed.is_empty() {
        return Ok(None);
    }

    if is_bare_chat_id(trimmed) && !trimmed.contains('/') && !trimmed.contains('.') {
        return Ok(Some(json!({
            "gemRef": trimmed,
            "gemId": trimmed,
            "gemUrl": format!("{GEMINI_ORIGIN}/app/{trimmed}"),
        })));
    }

    let candidate = if trimmed
        .get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        || trimmed
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
    {
        trimmed.to_string()
    } else if trimmed.starts_with('/') {
        format!("{GEMINI_ORIGIN}{trimmed}")
    } else {
        format!("https://{trimmed}")
    };

    let (origin, pathname) = match parse_http_url(&candidate) {
        Some((o, p)) => (o, p),
        None => (String::new(), trimmed.to_string()),
    };

    let gemini = is_gemini_origin(&origin);
    let aistudio = is_aistudio_origin(&origin);
    if !origin.is_empty() && !gemini && !aistudio {
        return Ok(None);
    }

    if aistudio {
        let Some((section, app_id)) = match_aistudio_path(&pathname) else {
            return Ok(None);
        };
        let gem_ref = match &app_id {
            Some(id) => format!("{section}/{id}"),
            None => section.clone(),
        };
        let gem_id = app_id.clone().unwrap_or_else(|| section.clone());
        let gem_url = match &app_id {
            Some(id) => format!("{AI_STUDIO_ORIGIN}/{section}/{id}"),
            None => format!("{AI_STUDIO_ORIGIN}/{section}"),
        };
        return Ok(Some(json!({
            "gemRef": gem_ref,
            "gemId": gem_id,
            "gemUrl": gem_url,
        })));
    }

    let Some(chat_id) = match_chat_path(&pathname) else {
        return Ok(None);
    };
    Ok(Some(json!({
        "gemRef": chat_id,
        "gemId": chat_id,
        "gemUrl": format!("{GEMINI_ORIGIN}/app/{chat_id}"),
    })))
}

/// Port of `parseGeminiConversationUrl` (`src/main/engines/gemini-web/gemini-project-binding.ts:104`).
pub fn parse_gemini_conversation_url(url: String) -> Result<Option<Value>, String> {
    let Some((origin, pathname)) = parse_http_url(&url) else {
        return Ok(None);
    };
    if !is_gemini_origin(&origin) {
        return Ok(None);
    }
    let Some(chat_id) = match_chat_path(&pathname) else {
        return Ok(None);
    };
    Ok(Some(json!({ "chatId": chat_id })))
}

/// Port of `isGeminiPageUrl` (`src/main/engines/gemini-web/gemini-project-binding.ts:116`).
pub fn is_gemini_page_url(value: String) -> Result<bool, String> {
    let Some((origin, _)) = parse_http_url(&value) else {
        return Ok(false);
    };
    Ok(is_gemini_origin(&origin) || is_aistudio_origin(&origin))
}

/// Port of `isGeminiConversationUrl` (`src/main/engines/gemini-web/gemini-project-binding.ts:131`).
pub fn is_gemini_conversation_url(value: String) -> Result<bool, String> {
    Ok(parse_gemini_conversation_url(value)?.is_some())
}

/// Port of `sameGeminiUrl` (`src/main/engines/gemini-web/gemini-project-binding.ts:135`).
pub fn same_gemini_url(left: String, right: String) -> Result<bool, String> {
    match (parse_http_url(&left), parse_http_url(&right)) {
        (Some((a_origin, a_path)), Some((b_origin, b_path))) => {
            if a_origin != b_origin {
                return Ok(false);
            }
            match (match_chat_path(&a_path), match_chat_path(&b_path)) {
                (Some(a_id), Some(b_id)) => Ok(a_id == b_id),
                _ => Ok(a_path == b_path),
            }
        }
        _ => Ok(left == right),
    }
}

/// Port of `geminiModeSelectScript` (`src/main/engines/gemini-web/gemini-web-models.ts:71`).
pub fn gemini_mode_select_script(model: String) -> Result<String, String> {
    let btn_json = serde_json::to_string(MODE_BUTTON_SELECTOR).map_err(|e| e.to_string())?;
    let item_json = serde_json::to_string(MODE_ITEM_SELECTOR).map_err(|e| e.to_string())?;
    let desired_json = serde_json::to_string(&model).map_err(|e| e.to_string())?;

    let helpers = format!(
        r#"
  const normalizeMode = (value) => String(value || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const modeMatches = (candidate, desired) => {{
    const left = normalizeMode(candidate);
    const right = normalizeMode(desired);
    return Boolean(left && right) && (left === right || left.endsWith(' ' + right) || right.endsWith(' ' + left));
  }};
  const modeButton = () => document.querySelector({btn_json});
  const readModeLabel = (button) => {{
    const text = button?.querySelector?.('.picker-primary-text')?.textContent
      || button?.getAttribute?.('aria-label')?.replace(/^Open mode picker, currently\s*/i, '')
      || '';
    return String(text).trim();
  }};
  const readModeItems = () => Array.from(document.querySelectorAll({item_json}))
    .map((el) => ({{
      el,
      label: String(el.querySelector?.('.label')?.textContent || el.getAttribute?.('aria-label') || el.textContent || '')
        .replace(/\s+/g, ' ').trim(),
    }}))
    .filter((item) => item.label);
  const waitForMode = async (probe, timeoutMs) => {{
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {{
      const value = probe();
      if (value) return value;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }}
    return undefined;
  }};
  const closeModeMenu = (button) => {{
    document.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'Escape', code: 'Escape', keyCode: 27, bubbles: true }}));
    if (button?.getAttribute?.('aria-expanded') === 'true') document.body?.click?.();
  }};
"#
    );

    Ok(format!(
        r#"(async () => {{
  {helpers}
  const desired = {desired_json};
  const button = modeButton();
  if (!button || typeof button.click !== 'function') return {{ ok: false, reason: 'picker-missing' }};
  const before = readModeLabel(button);
  if (modeMatches(before, desired)) return {{ ok: true, changed: false, current: before, options: [] }};
  if (button.getAttribute?.('aria-expanded') !== 'true') button.click();
  const items = await waitForMode(() => {{
    const found = readModeItems();
    return found.length > 0 ? found : undefined;
  }}, {MODE_MENU_TIMEOUT_MS});
  if (!items) {{
    closeModeMenu(button);
    return {{ ok: false, reason: 'menu-missing', current: readModeLabel(button) }};
  }}
  const options = items.map((item) => item.label);
  const selected = items.find((item) => /(?:^|\s)selected(?:\s|$)/.test(String(item.el.className || '')));
  if (selected && modeMatches(selected.label, desired)) {{
    closeModeMenu(button);
    return {{ ok: true, changed: false, current: selected.label, options }};
  }}
  const target = items.find((item) => modeMatches(item.label, desired));
  if (!target) {{
    closeModeMenu(button);
    return {{ ok: false, reason: 'unknown-model', current: readModeLabel(button), options }};
  }}
  target.el.click();
  const applied = await waitForMode(() => {{
    const next = readModeLabel(button);
    return modeMatches(next, desired) ? next : undefined;
  }}, {MODE_APPLY_TIMEOUT_MS});
  if (!applied) {{
    closeModeMenu(button);
    return {{ ok: false, reason: 'not-applied', current: readModeLabel(button), options }};
  }}
  if (button.getAttribute?.('aria-expanded') === 'true') closeModeMenu(button);
  return {{ ok: true, changed: true, current: applied, options }};
}})()"#
    ))
}

/// Port of `geminiModeOptions` (`src/main/engines/gemini-web/gemini-web-models.ts:113`).
pub fn gemini_mode_options(labels: Vec<String>) -> Result<Vec<Value>, String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut options: Vec<Value> = Vec::new();
    for label in labels {
        let name = collapse_js_ws(&label);
        if name.is_empty() {
            continue;
        }
        let key = name.to_lowercase();
        if seen.insert(key) {
            options.push(json!({ "id": name, "name": name }));
        }
    }
    Ok(options)
}

fn is_failure_reason(reason: &str) -> bool {
    matches!(
        reason,
        "picker-missing" | "menu-missing" | "unknown-model" | "not-applied"
    )
}

/// Port of `readGeminiModeSwitchResult` (`src/main/engines/gemini-web/gemini-web-models.ts:127`).
pub fn read_gemini_mode_switch_result(value: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&value)
        || crate::js::as_number(&value).is_some()
        || crate::js::string_units(&value).is_some()
    {
        return Ok(crate::js::undefined());
    }
    let Some(record) = value.as_object() else {
        return Ok(crate::js::undefined());
    };

    let options: Vec<Value> = match record.get("options").and_then(Value::as_array) {
        Some(arr) => arr
            .iter()
            .filter_map(|v| {
                let s = v.as_str()?;
                if trim_js(s).is_empty() {
                    None
                } else {
                    Some(json!(s))
                }
            })
            .collect(),
        None => Vec::new(),
    };

    if record.get("ok") == Some(&Value::Bool(true))
        && let Some(Value::Bool(changed)) = record.get("changed")
        && let Some(current) = record.get("current").and_then(Value::as_str)
    {
        return Ok(json!({
            "ok": true,
            "changed": changed,
            "current": current,
            "options": options,
        }));
    }

    if record.get("ok") == Some(&Value::Bool(false))
        && let Some(reason) = record.get("reason").and_then(Value::as_str)
        && is_failure_reason(reason)
    {
        let mut out = serde_json::Map::new();
        out.insert("ok".to_string(), json!(false));
        out.insert("reason".to_string(), json!(reason));
        if let Some(current) = record.get("current").and_then(Value::as_str) {
            out.insert("current".to_string(), json!(current));
        }
        if !options.is_empty() {
            out.insert("options".to_string(), Value::Array(options));
        }
        return Ok(Value::Object(out));
    }

    Ok(crate::js::undefined())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gemini_and_aistudio_links() {
        let bare = parse_gemini_skill_link_input("fa5b05f3a25f7f76".into())
            .unwrap()
            .unwrap();
        assert_eq!(
            bare["gemUrl"],
            "https://gemini.google.com/app/fa5b05f3a25f7f76"
        );

        let u0 = parse_gemini_skill_link_input(
            "https://gemini.google.com/u/0/app/fa5b05f3a25f7f76".into(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(u0["gemId"], "fa5b05f3a25f7f76");

        let ai = parse_gemini_skill_link_input("https://aistudio.google.com/apps/abc123".into())
            .unwrap()
            .unwrap();
        assert_eq!(ai["gemRef"], "apps/abc123");
    }

    #[test]
    fn checks_page_and_conversation_urls() {
        assert!(is_gemini_page_url("https://gemini.google.com/app/123456".into()).unwrap());
        assert!(is_gemini_conversation_url("https://gemini.google.com/app/123456".into()).unwrap());
        assert!(!is_gemini_conversation_url("https://aistudio.google.com/apps".into()).unwrap());
        assert!(
            same_gemini_url(
                "https://gemini.google.com/u/0/app/abc123".into(),
                "https://gemini.google.com/app/abc123".into()
            )
            .unwrap()
        );
    }

    #[test]
    fn mode_options_and_result_parsing() {
        let opts = gemini_mode_options(vec!["  3.8  Flash ".into(), "3.8 flash".into(), "".into()])
            .unwrap();
        assert_eq!(
            opts,
            vec![json!({ "id": "3.8 Flash", "name": "3.8 Flash" })]
        );
        let parsed = read_gemini_mode_switch_result(json!({
            "ok": true,
            "changed": true,
            "current": "4 Argon",
            "options": ["3.8 Flash", "4 Argon"]
        }))
        .unwrap();
        assert_eq!(parsed["current"], "4 Argon");
    }
}
