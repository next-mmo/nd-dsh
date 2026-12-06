//! The Rust port of `src/shared/prompt-shield.ts`.

#![forbid(unsafe_code)]

use crate::js;

const PREFIX: &str = "ND_PROMPT_SHIELD_BLOCKED:";
const BUILTINS: &[(&str, &str, &str, &str)] = &[
    (
        "api_key",
        "API keys",
        "OpenAI, Anthropic, GitHub, AWS, Google, Slack, npm, Hugging Face and similar token shapes.",
        "block",
    ),
    (
        "private_key",
        "Private keys",
        "PEM-encoded private key blocks.",
        "block",
    ),
    (
        "credit_card",
        "Credit cards",
        "13\u{2013}19 digit numbers that pass the Luhn checksum. Published test numbers are ignored.",
        "block",
    ),
    ("jwt", "JSON Web Tokens", "Three-part JWT values.", "mask"),
    (
        "bearer_token",
        "Bearer tokens",
        "Bearer credentials written in prompts or headers.",
        "mask",
    ),
    (
        "secret_assignment",
        "Secret assignments",
        "Values assigned to password, token, secret or api_key fields.",
        "mask",
    ),
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn check_prop<'a>(
    obj: &'a serde_json::Value,
    prop: &str,
) -> Result<&'a serde_json::Map<String, serde_json::Value>, String> {
    if obj.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{prop}')"
        ));
    }
    if js::is_undefined(obj) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{prop}')"
        ));
    }
    obj.as_object().ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
    })
}

/// Port of `promptShieldCategoryAction` (`src/shared/prompt-shield.ts:164`).
pub fn prompt_shield_category_action(
    settings: serde_json::Value,
    id: String,
) -> Result<serde_json::Value, String> {
    if settings.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'actions')".to_string());
    }
    if js::is_undefined(&settings) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'actions')".to_string(),
        );
    }
    let map = settings.as_object();
    if let Some((_, _, _, default_action)) = BUILTINS.iter().find(|(bid, _, _, _)| *bid == id) {
        let Some(actions) = map.and_then(|m| m.get("actions")) else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'api_key')".to_string(),
            );
        };
        if actions.is_null() {
            return Err(format!(
                "TypeError: Cannot read properties of null (reading '{id}')"
            ));
        }
        let val = actions
            .as_object()
            .and_then(|a| a.get(&id))
            .filter(|v| !v.is_null() && !js::is_undefined(v));
        return Ok(val
            .cloned()
            .unwrap_or_else(|| serde_json::Value::String((*default_action).into())));
    }
    let Some(custom) = map
        .and_then(|m| m.get("custom"))
        .and_then(serde_json::Value::as_array)
    else {
        return Err("TypeError: Cannot read properties of undefined (reading 'find')".to_string());
    };
    let found = custom.iter().find(|c| {
        c.as_object()
            .and_then(|o| o.get("id"))
            .and_then(serde_json::Value::as_str)
            == Some(id.as_str())
    });
    let action = found
        .and_then(|c| c.as_object())
        .and_then(|o| o.get("action"))
        .filter(|v| !v.is_null() && !js::is_undefined(v))
        .cloned()
        .unwrap_or_else(|| serde_json::Value::String("mask".into()));
    Ok(action)
}

/// Port of `describePromptShieldCategories` (`src/shared/prompt-shield.ts:170`).
pub fn describe_prompt_shield_categories(
    settings: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    let map = check_prop(&settings, "actions")?;
    let Some(actions) = map.get("actions") else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'api_key')".to_string(),
        );
    };
    if actions.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'api_key')".to_string());
    }
    let Some(custom) = map.get("custom").and_then(serde_json::Value::as_array) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'map')".to_string());
    };
    let mut out = Vec::with_capacity(BUILTINS.len() + custom.len());
    for &(id, label, desc, default_action) in BUILTINS {
        let action = actions
            .as_object()
            .and_then(|a| a.get(id))
            .filter(|v| !v.is_null() && !js::is_undefined(v))
            .cloned()
            .unwrap_or_else(|| serde_json::Value::String(default_action.into()));
        out.push(serde_json::json!({
            "id": id, "label": label, "description": desc,
            "defaultAction": default_action, "action": action, "builtin": true,
        }));
    }
    for cat in custom {
        let Some(co) = cat.as_object() else {
            return Err("TypeError: Cannot read properties of null".to_string());
        };
        out.push(serde_json::json!({
            "id": co.get("id").cloned().unwrap_or_else(js::undefined),
            "label": co.get("label").cloned().unwrap_or_else(js::undefined),
            "description": "Custom detection rule.", "defaultAction": "mask",
            "action": co.get("action").cloned().unwrap_or_else(js::undefined),
            "builtin": false, "pattern": co.get("pattern").cloned().unwrap_or_else(js::undefined),
        }));
    }
    Ok(out)
}

/// Port of `parsePromptShieldBlockedError` (`src/shared/prompt-shield.ts:192`).
pub fn parse_prompt_shield_blocked_error(
    message: String,
) -> Result<Option<serde_json::Value>, String> {
    let Some(idx) = message.find(PREFIX) else {
        return Ok(None);
    };
    let raw = js_trim(&message[idx + PREFIX.len()..]);
    let Ok(serde_json::Value::Object(parsed)) = serde_json::from_str::<serde_json::Value>(raw)
    else {
        return Ok(None);
    };
    let Some(findings_arr) = parsed.get("findings").and_then(serde_json::Value::as_array) else {
        return Ok(None);
    };
    let findings: Vec<serde_json::Value> = findings_arr
        .iter()
        .filter(|f| {
            f.as_object().is_some_and(|o| {
                o.get("categoryId")
                    .is_some_and(serde_json::Value::is_string)
                    && o.get("label").is_some_and(serde_json::Value::is_string)
                    && matches!(
                        o.get("action").and_then(serde_json::Value::as_str),
                        Some("block" | "mask")
                    )
                    && o.get("count").is_some_and(serde_json::Value::is_number)
            })
        })
        .cloned()
        .collect();
    let preview = parsed
        .get("preview")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .to_string();
    let preview_truncated = parsed.get("previewTruncated") == Some(&serde_json::Value::Bool(true));
    Ok(Some(
        serde_json::json!({ "findings": findings, "preview": preview, "previewTruncated": preview_truncated }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_actions_and_parses_blocked_error() {
        let settings = serde_json::json!({ "version": 1, "enabled": true, "normalize": true, "actions": {}, "custom": [] });
        assert_eq!(
            prompt_shield_category_action(settings.clone(), "jwt".into()).unwrap(),
            "mask"
        );
        assert_eq!(
            describe_prompt_shield_categories(settings).unwrap().len(),
            6
        );
        let err = format!(
            "failed: {PREFIX}{{\"findings\":[{{\"categoryId\":\"jwt\",\"label\":\"JWT\",\"action\":\"mask\",\"count\":1}}],\"preview\":\"p\",\"previewTruncated\":true}}"
        );
        let parsed = parse_prompt_shield_blocked_error(err).unwrap().unwrap();
        assert_eq!(parsed["previewTruncated"], true);
    }
}
