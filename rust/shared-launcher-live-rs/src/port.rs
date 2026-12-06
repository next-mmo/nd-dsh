//! The Rust port of `src/shared/launcher-live.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const MAX_REPORTED_VIEWS: usize = 32;
const ID_MAX_LENGTH: usize = 128;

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

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn slice_utf16(s: &str, max_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

fn bounded_text(value: Option<&Value>, max: usize) -> Option<String> {
    let s = value?.as_str()?;
    let trimmed = js_trim(s);
    if trimmed.is_empty() {
        None
    } else {
        Some(slice_utf16(trimmed, max))
    }
}

fn context_id(value: Option<&Value>) -> Option<String> {
    let s = value?.as_str()?;
    let trimmed = js_trim(s);
    let len = trimmed.encode_utf16().count();
    if len > 0 && len <= ID_MAX_LENGTH {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn parse_nd_context(value: Option<&Value>) -> Option<Value> {
    let obj = match value? {
        Value::Object(map) if !is_marker(value?) => map,
        _ => return None,
    };

    match obj.get("kind").and_then(Value::as_str) {
        Some("personal") => {
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("personal".to_string()));
            Some(Value::Object(out))
        }
        Some("company") => {
            let company_id = context_id(obj.get("companyId"))?;
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("company".to_string()));
            out.insert("companyId".to_string(), Value::String(company_id));
            Some(Value::Object(out))
        }
        Some("project") => {
            let company_id = context_id(obj.get("companyId"))?;
            let project_id = context_id(obj.get("projectId"))?;
            let mut out = Map::new();
            out.insert("kind".to_string(), Value::String("project".to_string()));
            out.insert("companyId".to_string(), Value::String(company_id));
            out.insert("projectId".to_string(), Value::String(project_id));
            Some(Value::Object(out))
        }
        _ => None,
    }
}

/// Port of `asLauncherKeepaliveReport` (`src/shared/launcher-live.ts:74`).
pub fn as_launcher_keepalive_report(
    value: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    let Value::Array(items) = value else {
        return Ok(Vec::new());
    };

    let mut views = Vec::new();
    for entry in items.into_iter().take(MAX_REPORTED_VIEWS) {
        let Value::Object(ref record) = entry else {
            continue;
        };
        if is_marker(&entry) {
            continue;
        }
        let Some(key) = bounded_text(record.get("key"), 256) else {
            continue;
        };
        let Some(extension_id) = bounded_text(record.get("extensionId"), 128) else {
            continue;
        };
        let Some(view_id) = bounded_text(record.get("viewId"), 128) else {
            continue;
        };
        let Some(title) = bounded_text(record.get("title"), 200) else {
            continue;
        };
        let Some(context) = parse_nd_context(record.get("context")) else {
            continue;
        };

        let backgrounded = record.get("backgrounded") == Some(&Value::Bool(true));

        let mut out = Map::new();
        out.insert("key".to_string(), Value::String(key));
        out.insert("extensionId".to_string(), Value::String(extension_id));
        out.insert("viewId".to_string(), Value::String(view_id));
        out.insert("title".to_string(), Value::String(title));
        out.insert("context".to_string(), context);
        out.insert("backgrounded".to_string(), Value::Bool(backgrounded));
        views.push(Value::Object(out));
    }

    Ok(views)
}

#[cfg(test)]
mod tests {
    use super::as_launcher_keepalive_report;
    use serde_json::json;

    #[test]
    fn filters_and_normalizes_keepalive_report() {
        let out = as_launcher_keepalive_report(json!([
            {
                "key": " k1 ",
                "extensionId": "ext-1",
                "viewId": "v1",
                "title": "  Title  ",
                "context": { "kind": "project", "companyId": " c1 ", "projectId": " p1 " },
                "backgrounded": true
            },
            {
                "key": "",
                "extensionId": "ext-2",
                "viewId": "v2",
                "title": "Bad",
                "context": { "kind": "personal" }
            }
        ]))
        .unwrap();

        assert_eq!(out.len(), 1);
        assert_eq!(
            out[0],
            json!({
                "key": "k1",
                "extensionId": "ext-1",
                "viewId": "v1",
                "title": "Title",
                "context": { "kind": "project", "companyId": "c1", "projectId": "p1" },
                "backgrounded": true
            })
        );
    }
}
