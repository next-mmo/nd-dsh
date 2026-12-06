//! The Rust port of `src/shared/mentions.ts`.

#![forbid(unsafe_code)]

use crate::{js, utf16};

fn is_ws(u: u16) -> bool {
    char::from_u32(u as u32).is_some_and(|c| c.is_whitespace() || c == '\u{FEFF}')
}

fn slice_bound(val: Option<&serde_json::Value>, default_idx: usize, len: usize) -> usize {
    let Some(v) = val.filter(|v| !js::is_undefined(v)) else {
        return default_idx;
    };
    let n = js::as_number(v).unwrap_or(f64::NAN);
    if n.is_nan() || n == 0.0 {
        return 0;
    }
    if n < 0.0 {
        let abs = if n.is_infinite() {
            len
        } else {
            (-n.trunc()).min(len as f64) as usize
        };
        len - abs
    } else if n.is_infinite() {
        len
    } else {
        (n.trunc() as usize).min(len)
    }
}

/// Port of `detectMentionTrigger` (`src/shared/mentions.ts:12`).
pub fn detect_mention_trigger(
    value: String,
    caret: f64,
) -> Result<Option<serde_json::Value>, String> {
    let units = utf16::units(&value);
    if caret.is_nan() || caret <= 0.0 || caret > units.len() as f64 {
        return Ok(None);
    }
    let end = caret.trunc() as usize;
    let mut i = end;
    while i > 0 && !is_ws(units[i - 1]) {
        i -= 1;
    }
    if i >= end {
        return Ok(None);
    }
    let marker = units[i];
    if marker != b'/' as u16 && marker != b'@' as u16 {
        return Ok(None);
    }
    let query = &units[i + 1..end];
    if (marker == b'/' as u16 && (i != 0 || query.contains(&(b'/' as u16))))
        || (marker == b'@' as u16 && i != 0 && !is_ws(units[i - 1]))
    {
        return Ok(None);
    }
    Ok(Some(serde_json::json!({
        "kind": if marker == b'/' as u16 { "skill" } else { "file" },
        "query": js::utf16_string(query),
        "start": i,
        "end": end,
    })))
}

/// Port of `applyMention` (`src/shared/mentions.ts:36`).
pub fn apply_mention(
    value: String,
    trigger: serde_json::Value,
    token: String,
) -> Result<serde_json::Value, String> {
    if trigger.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'end')".to_string());
    }
    if js::is_undefined(&trigger) {
        return Err("TypeError: Cannot read properties of undefined (reading 'end')".to_string());
    }
    let units = utf16::units(&value);
    let obj = trigger.as_object();
    let end = slice_bound(obj.and_then(|o| o.get("end")), 0, units.len());
    let start_val = obj
        .and_then(|o| o.get("start"))
        .filter(|v| !js::is_undefined(v));
    let prefix_end = slice_bound(start_val, units.len(), units.len());
    let rest = &units[end..];
    let mut insert = utf16::units(&token);
    if !rest.is_empty() && !is_ws(rest[0]) {
        insert.push(b' ' as u16);
    }
    let mut out = Vec::with_capacity(prefix_end + insert.len() + rest.len());
    out.extend_from_slice(&units[..prefix_end]);
    out.extend_from_slice(&insert);
    out.extend_from_slice(rest);
    let caret = match start_val.and_then(js::as_number) {
        Some(n) if !n.is_nan() => js::number(n + insert.len() as f64),
        _ => js::number(f64::NAN),
    };
    Ok(serde_json::json!({ "value": js::utf16_string(&out), "caret": caret }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_applies_mentions() {
        let t = detect_mention_trigger("a👍 @src/x".into(), 9.0)
            .unwrap()
            .unwrap();
        assert_eq!(t["start"], 4);
        let out = apply_mention(
            "hi @sr world".into(),
            serde_json::json!({"start": 3, "end": 6}),
            "@src/a.ts".into(),
        )
        .unwrap();
        assert_eq!(out["value"], "hi @src/a.ts world");
    }
}
