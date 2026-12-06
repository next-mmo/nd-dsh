//! The Rust port of `src/shared/live-session.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const LIVE_MODELS: [&str; 2] = ["gemini-3.8-live", "gemini-3.8-live-extended-thinking"];
const LIVE_MAX_LESSON_CONTEXT_CHARS: usize = 8_192;
const LIVE_MAX_TOOLS: usize = 8;
const LIVE_MAX_TOOL_DESC_CHARS: usize = 512;
const LIVE_MAX_TOOL_PARAMS_CHARS: usize = 2_048;
const CONTEXT_ID_MAX_LENGTH: usize = 128;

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

fn is_valid_id_pattern(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..].iter().all(|&b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_' || b == b'-'
    })
}

fn is_valid_voice_pattern(s: &str) -> bool {
    let bytes = s.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 32
        && bytes
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_valid_tool_name_pattern(s: &str) -> bool {
    let bytes = s.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 48
        && bytes.iter().all(|&b| b.is_ascii_lowercase() || b == b'_')
}

fn context_id(value: Option<&Value>) -> Option<String> {
    let s = value?.as_str()?;
    let trimmed = js_trim(s);
    let len = trimmed.encode_utf16().count();
    if len > 0 && len <= CONTEXT_ID_MAX_LENGTH {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn as_nd_context(value: Option<&Value>) -> Result<Value, String> {
    let err = || "A valid ND context (personal, company, or project) is required".to_string();
    let Some(obj) = value.and_then(is_plain_object) else {
        return Err(err());
    };

    match obj.get("kind").and_then(Value::as_str) {
        Some("personal") => {
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("personal".to_string()));
            Ok(Value::Object(out))
        }
        Some("company") => {
            let company_id = context_id(obj.get("companyId")).ok_or_else(err)?;
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("company".to_string()));
            out.insert("companyId".to_string(), Value::String(company_id));
            Ok(Value::Object(out))
        }
        Some("project") => {
            let company_id = context_id(obj.get("companyId")).ok_or_else(err)?;
            let project_id = context_id(obj.get("projectId")).ok_or_else(err)?;
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("project".to_string()));
            out.insert("companyId".to_string(), Value::String(company_id));
            out.insert("projectId".to_string(), Value::String(project_id));
            Ok(Value::Object(out))
        }
        _ => Err(err()),
    }
}

fn js_string_repr(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|v| {
                if v.is_null() || crate::js::is_undefined(v) {
                    String::new()
                } else {
                    js_string_repr(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) if crate::js::is_undefined(value) => "undefined".to_string(),
        Value::Object(_) => {
            if let Some(n) = crate::js::as_number(value) {
                if n.is_nan() {
                    "NaN".to_string()
                } else if n == 0.0 {
                    "0".to_string()
                } else if n.is_infinite() {
                    if n.is_sign_positive() {
                        "Infinity".to_string()
                    } else {
                        "-Infinity".to_string()
                    }
                } else {
                    n.to_string()
                }
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

fn json_stringify_for_size(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|v| {
                    if crate::js::is_undefined(v) {
                        Value::Null
                    } else {
                        json_stringify_for_size(v)
                    }
                })
                .collect(),
        ),
        Value::Object(map) if !is_marker(value) => {
            let mut out = Map::new();
            for (k, v) in map {
                if !crate::js::is_undefined(v) {
                    out.insert(k.clone(), json_stringify_for_size(v));
                }
            }
            Value::Object(out)
        }
        Value::Object(_) => {
            if let Some(n) = crate::js::as_number(value)
                && !n.is_finite()
            {
                return Value::Null;
            }
            value.clone()
        }
        _ => value.clone(),
    }
}

/// Port of `isLiveModelId` (`src/shared/live-session.ts:52`).
pub fn is_live_model_id(value: serde_json::Value) -> Result<bool, String> {
    Ok(matches!(value.as_str(), Some(s) if LIVE_MODELS.contains(&s)))
}

/// Port of `validateLiveOpenInput` (`src/shared/live-session.ts:56`).
pub fn validate_live_open_input(raw: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(record) = is_plain_object(&raw) else {
        return Err("Live session input must be an object".to_string());
    };

    let extension_id = record
        .get("extensionId")
        .and_then(Value::as_str)
        .map(js_trim)
        .unwrap_or("");
    if !is_valid_id_pattern(extension_id) {
        return Err("Invalid extensionId for live session".to_string());
    }

    let view_id = record
        .get("viewId")
        .and_then(Value::as_str)
        .map(js_trim)
        .unwrap_or("");
    if !is_valid_id_pattern(view_id) {
        return Err("Invalid viewId for live session".to_string());
    }

    let context = as_nd_context(record.get("context"))?;

    let Some(lesson_raw) = record.get("lessonContext").and_then(Value::as_str) else {
        return Err("lessonContext must be a string".to_string());
    };
    let lesson_context = js_trim(lesson_raw);
    if lesson_context.encode_utf16().count() > LIVE_MAX_LESSON_CONTEXT_CHARS {
        return Err(format!(
            "lessonContext exceeds {LIVE_MAX_LESSON_CONTEXT_CHARS} characters"
        ));
    }

    let language = match record.get("language") {
        None => "en",
        Some(v) if crate::js::is_undefined(v) => "en",
        Some(Value::String(s)) if s == "en" => "en",
        Some(Value::String(s)) if s == "km" => "km",
        Some(_) => return Err("language must be \"en\" or \"km\"".to_string()),
    };

    let model = match record.get("model") {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::String(s)) if s.is_empty() => None,
        Some(Value::String(s)) => {
            let trimmed = js_trim(s);
            if !LIVE_MODELS.contains(&trimmed) {
                return Err(format!("Unsupported live model: {s}"));
            }
            Some(trimmed.to_string())
        }
        Some(v) => return Err(format!("Unsupported live model: {}", js_string_repr(v))),
    };

    let voice = match record.get("voice") {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::String(s)) if s.is_empty() => None,
        Some(Value::String(s)) => {
            let trimmed = js_trim(s);
            if !is_valid_voice_pattern(trimmed) {
                return Err("Invalid live voice identifier".to_string());
            }
            Some(trimmed.to_string())
        }
        Some(_) => return Err("Invalid live voice identifier".to_string()),
    };

    let tools = match record.get("tools") {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::Array(arr)) => {
            if arr.len() > LIVE_MAX_TOOLS {
                return Err(format!("At most {LIVE_MAX_TOOLS} live tools are permitted"));
            }
            let mut parsed_tools = Vec::with_capacity(arr.len());
            for (idx, item) in arr.iter().enumerate() {
                let Some(entry) = is_plain_object(item) else {
                    return Err(format!("tools[{idx}] must be an object"));
                };
                let name = entry
                    .get("name")
                    .and_then(Value::as_str)
                    .map(js_trim)
                    .unwrap_or("");
                if !is_valid_tool_name_pattern(name) {
                    return Err(format!("Invalid live tool name at tools[{idx}]"));
                }
                let description = entry
                    .get("description")
                    .and_then(Value::as_str)
                    .map(js_trim)
                    .unwrap_or("");
                if description.is_empty()
                    || description.encode_utf16().count() > LIVE_MAX_TOOL_DESC_CHARS
                {
                    return Err(format!("Invalid description for live tool \"{name}\""));
                }
                let parameters = match entry.get("parameters") {
                    None => None,
                    Some(v) if crate::js::is_undefined(v) => None,
                    Some(v) => {
                        if is_plain_object(v).is_none() {
                            return Err(format!(
                                "parameters for live tool \"{name}\" must be an object"
                            ));
                        }
                        let serialized = serde_json::to_string(&json_stringify_for_size(v))
                            .map_err(|e| e.to_string())?;
                        if serialized.encode_utf16().count() > LIVE_MAX_TOOL_PARAMS_CHARS {
                            return Err(format!(
                                "parameters for live tool \"{name}\" exceeds size limit"
                            ));
                        }
                        Some(v.clone())
                    }
                };
                let mut tool_out = Map::new();
                tool_out.insert("name".to_string(), Value::String(name.to_string()));
                tool_out.insert(
                    "description".to_string(),
                    Value::String(description.to_string()),
                );
                if let Some(params) = parameters {
                    tool_out.insert("parameters".to_string(), params);
                }
                parsed_tools.push(Value::Object(tool_out));
            }
            Some(parsed_tools)
        }
        Some(_) => return Err("tools must be an array".to_string()),
    };

    let mut out = Map::new();
    out.insert(
        "extensionId".to_string(),
        Value::String(extension_id.to_string()),
    );
    out.insert("viewId".to_string(), Value::String(view_id.to_string()));
    out.insert("context".to_string(), context);
    out.insert(
        "lessonContext".to_string(),
        Value::String(lesson_context.to_string()),
    );
    out.insert("language".to_string(), Value::String(language.to_string()));
    if let Some(m) = model {
        out.insert("model".to_string(), Value::String(m));
    }
    if let Some(v) = voice {
        out.insert("voice".to_string(), Value::String(v));
    }
    if let Some(t) = tools {
        out.insert("tools".to_string(), Value::Array(t));
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_live_model_id() {
        assert!(is_live_model_id(json!("gemini-3.8-live")).unwrap());
        assert!(is_live_model_id(json!("gemini-3.8-live-extended-thinking")).unwrap());
        assert!(!is_live_model_id(json!("other")).unwrap());
    }

    #[test]
    fn validates_live_open_input() {
        let out = validate_live_open_input(json!({
            "extensionId": " ext-1 ",
            "viewId": "v1",
            "context": { "kind": "personal" },
            "lessonContext": "  Hello  ",
            "language": "km",
            "model": "gemini-3.8-live",
            "voice": "Aoede",
            "tools": [{ "name": "ok_tool", "description": "desc", "parameters": { "type": "object" } }]
        }))
        .unwrap();
        assert_eq!(out["extensionId"], "ext-1");
        assert_eq!(out["language"], "km");
        assert_eq!(out["tools"][0]["name"], "ok_tool");

        assert!(validate_live_open_input(json!(null)).is_err());
        assert!(
            validate_live_open_input(json!({
                "extensionId": "BAD!",
                "viewId": "v1",
                "context": { "kind": "personal" },
                "lessonContext": "Hello"
            }))
            .is_err()
        );
    }
}
