//! The Rust port of `src/shared/tool-routing.ts`.

#![forbid(unsafe_code)]

use crate::js;

/// Port of `estimateSchemaTokens` (`src/shared/tool-routing.ts:97`).
pub fn estimate_schema_tokens(tools_val: serde_json::Value) -> Result<f64, String> {
    let tools: Vec<serde_json::Value> = match tools_val {
        serde_json::Value::Array(a) => a,
        serde_json::Value::String(s) => s
            .chars()
            .map(|c| serde_json::Value::String(c.to_string()))
            .collect(),
        _ => return Err("TypeError: tools is not iterable".to_string()),
    };
    let mut chars: usize = 0;
    for tool in tools {
        if tool.is_null() || js::is_undefined(&tool) {
            return Err("TypeError: Cannot read properties of null (reading 'name')".to_string());
        }
        let Some(o) = tool.as_object() else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
            );
        };
        let Some(name) = o.get("name").and_then(serde_json::Value::as_str) else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
            );
        };
        let Some(desc) = o.get("description").and_then(serde_json::Value::as_str) else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
            );
        };
        chars += name.encode_utf16().count() + 10;
        chars += desc.encode_utf16().count() + 15;
        if let Some(params) = o
            .get("parameters")
            .filter(|v| !v.is_null() && !js::is_undefined(v))
        {
            let s = serde_json::to_string(params).map_err(|e| e.to_string())?;
            chars += s.encode_utf16().count() + 10;
        }
    }
    Ok((chars as f64 / 4.0).ceil())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_tokens() {
        let tools = serde_json::json!([{ "name": "read_file", "description": "Read file", "parameters": { "path": "string" } }]);
        assert_eq!(estimate_schema_tokens(tools).unwrap(), 18.0);
    }
}
