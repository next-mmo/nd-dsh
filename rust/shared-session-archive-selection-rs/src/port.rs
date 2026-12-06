//! The Rust port of `src/shared/session-archive-selection.ts`.

#![forbid(unsafe_code)]

use crate::js;
use std::collections::HashSet;

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn to_iterable(v: serde_json::Value, name: &str) -> Result<Vec<serde_json::Value>, String> {
    match v {
        serde_json::Value::Array(a) => Ok(a),
        serde_json::Value::String(s) => Ok(s
            .chars()
            .map(|c| serde_json::Value::String(c.to_string()))
            .collect()),
        _ => Err(format!("TypeError: {name} is not iterable")),
    }
}

/// Port of `archiveableVisibleSessionIds` (`src/shared/session-archive-selection.ts:4`).
pub fn archiveable_visible_session_ids(
    sessions_val: serde_json::Value,
    engine_sessions_val: serde_json::Value,
    active_session_id: Option<String>,
) -> Result<Vec<serde_json::Value>, String> {
    let sessions = to_iterable(sessions_val, "sessions")?;
    let engine_sessions = to_iterable(engine_sessions_val, "engineSessions")?;
    let mut seen: HashSet<Option<String>> = HashSet::new();
    let mut ids = Vec::new();
    let mut push = |val: serde_json::Value| {
        let key = if js::is_undefined(&val) {
            None
        } else {
            Some(val.to_string())
        };
        if seen.insert(key) {
            ids.push(val);
        }
    };
    for session in sessions {
        if session.is_null() || js::is_undefined(&session) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'archived')".to_string(),
            );
        }
        let o = session.as_object();
        if o.and_then(|m| m.get("archived")) == Some(&serde_json::Value::Bool(true)) {
            continue;
        }
        let is_blank = o.and_then(|m| m.get("blank")) == Some(&serde_json::Value::Bool(true));
        let sid_val = o
            .and_then(|m| m.get("sessionId"))
            .cloned()
            .unwrap_or_else(js::undefined);
        if is_blank && sid_val.as_str() != active_session_id.as_deref() {
            continue;
        }
        push(sid_val);
    }
    for session in engine_sessions {
        if session.is_null() || js::is_undefined(&session) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'archived')".to_string(),
            );
        }
        let o = session.as_object();
        if o.and_then(|m| m.get("archived")) != Some(&serde_json::Value::Bool(true)) {
            let sid_val = o
                .and_then(|m| m.get("sessionId"))
                .cloned()
                .unwrap_or_else(js::undefined);
            push(sid_val);
        }
    }
    Ok(ids)
}

fn match_nd_tag(s: &str, close: bool) -> Option<usize> {
    let rest = if close {
        s.strip_prefix("</")?
    } else {
        s.strip_prefix('<')?
    };
    let mut chars = rest.char_indices();
    let (_, n) = chars.next()?;
    let (_, d) = chars.next()?;
    let (_, dash) = chars.next()?;
    if !n.eq_ignore_ascii_case(&'n') || !d.eq_ignore_ascii_case(&'d') || dash != '-' {
        return None;
    }
    for (count, (idx, c)) in chars.enumerate() {
        if c == '>' {
            return (count > 0).then_some((if close { 2 } else { 1 }) + idx + 1);
        }
        if !(c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return None;
        }
    }
    None
}

/// Port of `cleanThreadTitle` (`src/shared/session-archive-selection.ts:25`).
pub fn clean_thread_title(
    raw_title: Option<String>,
    fallback: Option<String>,
) -> Result<String, String> {
    let fb = fallback.unwrap_or_else(|| "New Chat Thread".to_string());
    let Some(raw) = raw_title.filter(|s| !s.is_empty()) else {
        return Ok(fb);
    };
    let mut stripped = String::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw.as_bytes()[i] == b'<'
            && let Some(open_len) = match_nd_tag(&raw[i..], false)
        {
            let mut j = i + open_len;
            while j < raw.len() {
                if raw.as_bytes()[j] == b'<'
                    && let Some(close_len) = match_nd_tag(&raw[j..], true)
                {
                    j += close_len;
                    break;
                }
                j += raw[j..].chars().next().map_or(1, char::len_utf8);
            }
            i = j;
            continue;
        }
        let ch_len = raw[i..].chars().next().map_or(1, char::len_utf8);
        stripped.push_str(&raw[i..i + ch_len]);
        i += ch_len;
    }
    let line = stripped
        .split('\n')
        .map(js_trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    Ok(if line.is_empty() {
        fb
    } else {
        line.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_archiveable_and_cleans_title() {
        let ids = archiveable_visible_session_ids(
            serde_json::json!([{"sessionId":"a","archived":false,"blank":true},{"sessionId":"b","archived":false,"blank":true}]),
            serde_json::json!([{"sessionId":"e1","archived":false}]),
            Some("a".into()),
        ).unwrap();
        assert_eq!(ids, vec![serde_json::json!("a"), serde_json::json!("e1")]);
        assert_eq!(
            clean_thread_title(
                Some("<nd-browser-context>x</nd-browser-context>\n  Hello ".into()),
                None
            )
            .unwrap(),
            "Hello"
        );
    }
}
