//! The Rust port of `src/shared/zcode-config.ts`.

#![forbid(unsafe_code)]

use crate::{js, utf16};

const KINDS: &[&str] = &["anthropic", "openai", "openai-compatible"];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_provider_id(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 || !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn is_model_id(s: &str) -> bool {
    let len = s.encode_utf16().count();
    (1..=128).contains(&len) && !s.chars().any(|c| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_record(v: &serde_json::Value) -> bool {
    v.as_object().is_some_and(|o| {
        !(o.len() == 1
            && (o.contains_key("$undefined") || o.contains_key("$num") || o.contains_key("$utf16")))
    })
}

fn is_positive_int(v: &serde_json::Value) -> bool {
    js::as_number(v).is_some_and(|n| n.is_finite() && n.fract() == 0.0 && n > 0.0)
}

fn validate_http_url(raw: &str) -> bool {
    // Trim ASCII C0 control characters + space like WHATWG URL.
    let s = raw.trim_matches(|c: char| (c as u32) <= 0x20);
    let lower = s.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    !host_port.is_empty() && !host_port.starts_with(':')
}

fn js_val_str(v: Option<&serde_json::Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(serde_json::Value::Null) => "null".to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(o) if js::is_undefined(o) => "undefined".to_string(),
        Some(serde_json::Value::Object(o)) if o.len() == 1 && o.contains_key("$num") => {
            o["$num"].as_str().unwrap_or("NaN").to_string()
        }
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .map(|x| js_val_str(Some(x)))
            .collect::<Vec<_>>()
            .join(","),
        Some(_) => "[object Object]".to_string(),
    }
}

/// Port of `parseModelReference` (`src/shared/zcode-config.ts:82`).
pub fn parse_model_reference(value: Option<String>) -> Result<Option<serde_json::Value>, String> {
    let Some(val) = value else {
        return Ok(None);
    };
    let trimmed = js_trim(&val);
    let Some(sep) = trimmed.find('/') else {
        return Ok(None);
    };
    if sep == 0 || sep == trimmed.len() - 1 {
        return Ok(None);
    }
    let provider = &trimmed[..sep];
    let model = &trimmed[sep + 1..];
    if !is_provider_id(provider) || !is_model_id(model) {
        return Ok(None);
    }
    Ok(Some(
        serde_json::json!({ "provider": provider, "model": model }),
    ))
}

/// Port of `formatModelReference` (`src/shared/zcode-config.ts:93`).
pub fn format_model_reference(provider_id: String, model_id: String) -> Result<String, String> {
    Ok(format!("{provider_id}/{model_id}"))
}

/// Port of `validateZcodeCliConfigUpdate` (`src/shared/zcode-config.ts:138`).
pub fn validate_zcode_cli_config_update(update: serde_json::Value) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let Some(providers) = (if is_record(&update) {
        update
            .get("providers")
            .and_then(serde_json::Value::as_array)
    } else {
        None
    }) else {
        return Ok(vec!["The provider list is required".to_string()]);
    };
    if providers.len() > 32 {
        problems.push("At most 32 providers are supported".to_string());
    }
    let mut ids = std::collections::HashSet::new();
    for provider in providers {
        if !is_record(provider) {
            problems.push("Every provider entry must be an object".to_string());
            continue;
        }
        let pid_val = provider.get("id");
        let Some(pid) = pid_val
            .and_then(serde_json::Value::as_str)
            .filter(|s| is_provider_id(s))
        else {
            problems.push(format!(
                "Provider id \"{}\" must be short letters/digits/dots/dashes without slashes or spaces",
                js_val_str(pid_val)
            ));
            continue;
        };
        if !ids.insert(pid.to_string()) {
            problems.push(format!("Provider id \"{pid}\" is duplicated"));
        }
        let kind_ok = provider
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|k| KINDS.contains(&k));
        if !kind_ok {
            problems.push(format!(
                "Provider \"{pid}\" must have kind one of: {}",
                KINDS.join(", ")
            ));
        }
        if let Some(name) = provider.get("name").filter(|v| !js::is_undefined(v))
            && name.as_str().is_none_or(|s| s.encode_utf16().count() > 128)
        {
            problems.push(format!("Provider \"{pid}\" has an invalid display name"));
        }
        if let Some(base_url) = provider.get("baseURL").filter(|v| !js::is_undefined(v))
            && base_url.as_str().is_none_or(|s| !validate_http_url(s))
        {
            problems.push(format!(
                "Provider \"{pid}\" Base URL must be an http(s) URL"
            ));
        }
        if let Some(api_key) = provider.get("apiKey").filter(|v| !js::is_undefined(v))
            && api_key
                .as_str()
                .is_none_or(|s| s.encode_utf16().count() > 8192)
        {
            problems.push(format!("Provider \"{pid}\" has an invalid API key"));
        }
        let Some(models) = provider.get("models").and_then(serde_json::Value::as_array) else {
            problems.push(format!("Provider \"{pid}\" needs at least one model"));
            continue;
        };
        if models.is_empty() {
            problems.push(format!("Provider \"{pid}\" needs at least one model"));
            continue;
        }
        if models.len() > 128 {
            problems.push(format!("Provider \"{pid}\" has too many models"));
        }
        let mut model_ids = std::collections::HashSet::new();
        for model in models {
            if !is_record(model) {
                problems.push(format!("Provider \"{pid}\" has an invalid model row"));
                continue;
            }
            let Some(mid) = model.get("id").and_then(serde_json::Value::as_str) else {
                problems.push(format!(
                    "Provider \"{pid}\" has a missing or duplicate model id"
                ));
                continue;
            };
            if !model_ids.insert(mid.to_string()) {
                problems.push(format!(
                    "Provider \"{pid}\" has a missing or duplicate model id"
                ));
                continue;
            }
            if !is_model_id(js_trim(mid)) {
                problems.push(format!(
                    "Provider \"{pid}\" has a model row without a usable id"
                ));
                continue;
            }
            if let Some(cw) = model.get("contextWindow").filter(|v| !js::is_undefined(v))
                && !is_positive_int(cw)
            {
                problems.push(format!(
                    "Provider \"{pid}\" model \"{mid}\" has an invalid context window"
                ));
            }
            if let Some(mo) = model
                .get("maxOutputTokens")
                .filter(|v| !js::is_undefined(v))
                && !is_positive_int(mo)
            {
                problems.push(format!(
                    "Provider \"{pid}\" model \"{mid}\" has an invalid max output token count"
                ));
            }
            if let Some(mname) = model.get("name").filter(|v| !js::is_undefined(v))
                && !mname.is_string()
            {
                problems.push(format!(
                    "Provider \"{pid}\" model \"{mid}\" has an invalid name"
                ));
            }
        }
    }
    for (field, label) in [("mainModel", "Default model"), ("liteModel", "Lite model")] {
        let raw_val = update.get(field).filter(|v| !js::is_undefined(v));
        if let Some(v) = raw_val {
            let parsed = v
                .as_str()
                .and_then(|s| parse_model_reference(Some(s.to_string())).ok().flatten());
            let Some(parsed_obj) = parsed else {
                problems.push(format!("{label} must be a provider/model reference"));
                continue;
            };
            let prov = parsed_obj["provider"].as_str().unwrap_or("");
            if !ids.contains(prov) {
                problems.push(format!("{label} references unknown provider \"{prov}\""));
            }
        }
    }
    Ok(problems)
}

/// Port of `maskApiKey` (`src/shared/zcode-config.ts:205`).
pub fn mask_api_key(api_key: String) -> Result<serde_json::Value, String> {
    let clean = js_trim(&api_key);
    if clean.is_empty() {
        return Ok(serde_json::Value::String(String::new()));
    }
    let prefix = if clean.starts_with("sk-") {
        "sk-\u{2026}"
    } else {
        "\u{2026}"
    };
    let units = utf16::units(clean);
    let start = units.len().saturating_sub(4);
    let mut out = utf16::units(prefix);
    out.extend_from_slice(&units[start..]);
    Ok(js::utf16_string(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_masks_zcode_config() {
        assert_eq!(
            parse_model_reference(Some(" openai/gpt-4o ".into())).unwrap(),
            Some(serde_json::json!({ "provider": "openai", "model": "gpt-4o" }))
        );
        assert_eq!(
            format_model_reference("openai".into(), "gpt-4o".into()).unwrap(),
            "openai/gpt-4o"
        );
        assert_eq!(
            mask_api_key("sk-test-1234".into()).unwrap(),
            "sk-\u{2026}1234"
        );
        assert_eq!(mask_api_key("   ".into()).unwrap(), "");
    }

    #[test]
    fn validates_config_update() {
        let errs = validate_zcode_cli_config_update(serde_json::json!({
            "providers": [{ "id": "p1", "kind": "openai", "models": [{ "id": "m1" }] }],
            "mainModel": "p1/m1"
        }))
        .unwrap();
        assert!(errs.is_empty());
    }
}
