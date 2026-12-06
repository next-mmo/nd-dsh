//! The Rust port of `src/shared/chat-events.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn js_val_type_ok(v: Option<&serde_json::Value>) -> bool {
    let s = match v {
        None => "undefined".to_string(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Null) => "null".to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(o) if js::is_undefined(o) => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    };
    matches!(s.as_str(), "text" | "text-delta" | "output_text")
}

/// Port of `messageText` (`src/shared/chat-events.ts:207`).
pub fn message_text(message: serde_json::Value) -> Result<Option<String>, String> {
    if let Some(s) = message.as_str() {
        return Ok(Some(s.to_string()));
    }
    let Some(rec) = message.as_object() else {
        return Ok(None);
    };
    if let Some(s) = rec.get("content").and_then(serde_json::Value::as_str) {
        return Ok(Some(s.to_string()));
    }
    if let Some(s) = rec.get("text").and_then(serde_json::Value::as_str) {
        return Ok(Some(s.to_string()));
    }
    if let Some(delta) = rec
        .get("delta")
        .filter(|v| v.is_object() && !js::is_undefined(v))
    {
        return message_text(delta.clone());
    }
    let Some(arr) = rec.get("content").and_then(serde_json::Value::as_array) else {
        return Ok(None);
    };
    let parts: Vec<String> = arr
        .iter()
        .filter_map(|b| {
            let bo = b.as_object()?;
            js_val_type_ok(bo.get("type")).then(|| bo.get("text")?.as_str().map(str::to_string))?
        })
        .collect();
    Ok((!parts.is_empty()).then(|| parts.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_message_text() {
        assert_eq!(
            message_text(serde_json::json!("hi")).unwrap(),
            Some("hi".into())
        );
        assert_eq!(
            message_text(serde_json::json!({"delta":{"text":"x"}})).unwrap(),
            Some("x".into())
        );
        assert_eq!(
            message_text(serde_json::json!({"content":[{"type":"text","text":"a"},{"type":"output_text","text":"b"}]})).unwrap(),
            Some("a\nb".into())
        );
    }
}
