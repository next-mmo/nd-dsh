//! The Rust port of `src/main/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use url::Url;

const MAX_CHAT_ATTACHMENTS: usize = 20;
const MAX_RUN_FILE_BYTES: usize = 10 * 1024 * 1024;
const MAX_RUN_FILE_LENGTH: usize = MAX_RUN_FILE_BYTES.div_ceil(3) * 4;
const MAX_RUN_ATTACHMENT_BYTES: usize = 25 * 1024 * 1024;
const MAX_ATTACHMENT_NAME_CHARS: usize = 160;
const MAX_ATTACHMENT_RELATIVE_PATH_CHARS: usize = 1_024;
const MAX_PASTED_IMAGE_LENGTH: usize = 6_000_000 * 4 / 3;
const DIRECT_DEEPSEEK_ROUTE: &str = "deepseek-official";

const MEDIA_TYPES: &[&str] = &["image/png", "image/jpeg", "image/webp", "image/gif"];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn slice_utf16_prefix(s: &str, max_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_valid_base64(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let bytes = s.as_bytes();
    let eq_count = bytes.iter().rev().take_while(|&&b| b == b'=').count();
    if eq_count > 2 || eq_count == bytes.len() {
        return false;
    }
    bytes[..bytes.len() - eq_count]
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
}

/// Port of `providerPingUrl` (`src/main/provider-ping.ts:35`).
pub fn provider_ping_url(base_url: String) -> Result<String, String> {
    let trimmed = js_trim(&base_url).trim_end_matches('/');
    Ok(format!("{trimmed}/models"))
}

/// Port of `classifyPingStatus` (`src/main/provider-ping.ts:43`).
pub fn classify_ping_status(status: f64) -> Result<String, String> {
    if status == 401.0 || status == 403.0 {
        Ok("auth".to_string())
    } else {
        Ok("ok".to_string())
    }
}

/// Port of `providerCompletionUrl` (`src/main/provider-ping.ts:99`).
pub fn provider_completion_url(base_url: String) -> Result<String, String> {
    let trimmed = js_trim(&base_url).trim_end_matches('/');
    Ok(format!("{trimmed}/chat/completions"))
}

/// Port of `classifyCompletionStatus` (`src/main/provider-ping.ts:103`).
pub fn classify_completion_status(status: f64, body_has_error: bool) -> Result<String, String> {
    if status == 401.0 || status == 403.0 {
        return Ok("auth".to_string());
    }
    if (200.0..300.0).contains(&status) {
        return Ok(if body_has_error { "unreachable" } else { "ok" }.to_string());
    }
    Ok("unreachable".to_string())
}

/// Port of `providerCredentialEnvName` (`src/main/provider-runtime.ts:141`).
pub fn provider_credential_env_name(provider_id: String) -> Result<String, String> {
    let digest = Sha256::digest(provider_id.as_bytes());
    let hex16 = hex::encode(&digest[..8]).to_ascii_uppercase();
    Ok(format!("ND_DSH_LLM_KEY_{hex16}"))
}

/// Port of `protocolFromApiFormat` (`src/main/provider-runtime.ts:147`).
pub fn protocol_from_api_format(value: String) -> Result<Option<String>, String> {
    let normalized = js_trim(&value).to_lowercase();
    if normalized.is_empty()
        || normalized == "auto"
        || normalized.contains("native")
        || normalized.contains("catalog")
    {
        return Ok(None);
    }
    if normalized == "anthropic-messages" || normalized.contains("anthropic") {
        return Ok(Some("anthropic-messages".to_string()));
    }
    if normalized == "openai-responses" || normalized.contains("responses") {
        return Ok(Some("openai-responses".to_string()));
    }
    if normalized == "openai-completions"
        || normalized.contains("chat/completions")
        || normalized.contains("chat completions")
        || normalized.contains("openai compatible")
    {
        return Ok(Some("openai-completions".to_string()));
    }
    Err(format!("Unsupported provider API format: {value}"))
}

/// Port of `parseContextWindow` (`src/main/provider-runtime.ts:162`).
pub fn parse_context_window(value: String) -> Result<Option<f64>, String> {
    let cleaned = js_trim(&value).replace(',', "");
    let bytes = cleaned.as_bytes();
    if bytes.is_empty() {
        return Ok(None);
    }
    let mut suffix_mult = 1.0f64;
    let mut num_end = bytes.len();
    if let Some(&last) = bytes.last()
        && matches!(last, b'k' | b'K' | b'm' | b'M')
    {
        suffix_mult = if matches!(last, b'm' | b'M') {
            1_000_000.0
        } else {
            1_000.0
        };
        num_end -= 1;
        while num_end > 0 && (bytes[num_end - 1] as char).is_whitespace() {
            num_end -= 1;
        }
        // Check UTF-8 whitespace before suffix too
        let prefix =
            cleaned[..num_end].trim_end_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        num_end = prefix.len();
    }
    let num_str = &cleaned[..num_end];
    if num_str.is_empty() {
        return Ok(None);
    }
    // Validate `^\d+(?:\.\d+)?$`
    let mut parts = num_str.split('.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next();
    if parts.next().is_some()
        || int_part.is_empty()
        || !int_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Ok(None);
    }
    if let Some(frac) = frac_part
        && (frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()))
    {
        return Ok(None);
    }
    let Ok(base) = num_str.parse::<f64>() else {
        return Ok(None);
    };
    let result = base * suffix_mult;
    if result.is_finite()
        && result.fract() == 0.0
        && result > 0.0
        && result <= 9_007_199_254_740_991.0
    {
        Ok(Some(result))
    } else {
        Ok(None)
    }
}

/// Port of `isOpenCodeEndpoint` (`src/main/provider-runtime.ts:182`).
pub fn is_open_code_endpoint(base_url: Option<String>) -> Result<bool, String> {
    let Some(raw) = base_url else {
        return Ok(false);
    };
    if raw.is_empty() {
        return Ok(false);
    }
    let Ok(url) = Url::parse(js_trim(&raw)) else {
        return Ok(false);
    };
    Ok(url.host_str().is_some_and(|h| h.ends_with("opencode.ai")))
}

/// Port of `isDynamicSessionHeader` (`src/main/provider-runtime.ts:190`).
pub fn is_dynamic_session_header(value: Option<String>) -> Result<bool, String> {
    let Some(raw) = value else {
        return Ok(false);
    };
    if raw.is_empty() {
        return Ok(false);
    }
    let trimmed = js_trim(&raw).to_lowercase();
    Ok(matches!(
        trimmed.as_str(),
        "chatid" | "{{chatid}}" | "sessionid" | "{{sessionid}}" | "uuid" | "{{uuid}}"
    ))
}

fn normalize_base_url(value: &str, route: &str) -> Result<Option<String>, String> {
    let text = js_trim(value);
    if text.is_empty() {
        return Ok(None);
    }
    let parsed = Url::parse(text)
        .map_err(|_| format!("Provider {route} base URL must be an absolute URL"))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(format!("Provider {route} base URL must use http or https"));
    }
    let s = parsed.to_string();
    Ok(Some(s.strip_suffix('/').unwrap_or(&s).to_string()))
}

fn resolve_runtime_headers_deterministic(
    headers: Option<&Map<String, Value>>,
    base_url: Option<&str>,
) -> Result<Option<Map<String, Value>>, String> {
    let mut result = Map::new();
    if let Some(hdrs) = headers {
        for (key, val) in hdrs {
            let Some(val_str) = val.as_str() else {
                return Err("TypeError: val.trim is not a function".to_string());
            };
            if is_dynamic_session_header(Some(val_str.to_string()))? {
                return Err(
                    "Non-deterministic dynamic session header requires JS resolveRuntimeHeaders"
                        .to_string(),
                );
            }
            let trimmed = js_trim(val_str);
            if !trimmed.is_empty() {
                result.insert(key.clone(), Value::String(trimmed.to_string()));
            }
        }
    }
    if is_open_code_endpoint(base_url.map(|s| s.to_string()))?
        && !result.contains_key("x-opencode-session")
    {
        return Err(
            "Non-deterministic opencode session header requires JS resolveRuntimeHeaders"
                .to_string(),
        );
    }
    if result.is_empty() {
        Ok(None)
    } else {
        Ok(Some(result))
    }
}

/// Port of `buildProviderRuntime` (`src/main/provider-runtime.ts:56`).
pub fn build_provider_runtime(providers: Value) -> Result<Value, String> {
    let mut profiles = Map::new();
    let mut environment = Map::new();
    let mut default_provider: Option<String> = None;
    let mut default_model: Option<String> = None;

    let items: Vec<Value> = match providers {
        Value::Array(arr) => arr,
        Value::String(_) => Vec::new(),
        _ => return Err("TypeError: providers is not iterable".to_string()),
    };

    for provider_val in items {
        let Some(provider) = provider_val.as_object() else {
            continue;
        };
        let enabled = match provider.get("enabled") {
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
            Some(Value::String(s)) => !s.is_empty(),
            Some(Value::Null) | None => false,
            Some(v) if crate::js::is_undefined(v) => false,
            Some(_) => true,
        };
        if !enabled {
            continue;
        }
        let id_str = provider.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
        })?;
        let route = js_trim(id_str).to_string();
        if route.is_empty() {
            continue;
        }

        let models_arr = provider
            .get("models")
            .and_then(|v| v.as_array())
            .ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
            })?;

        let mut first_model: Option<String> = None;
        for m in models_arr {
            let Some(mobj) = m.as_object() else {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'trim')".to_string(),
                );
            };
            let mid = mobj.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
            })?;
            let trimmed = js_trim(mid);
            if !trimmed.is_empty() {
                first_model = Some(trimmed.to_string());
                break;
            }
        }
        if default_provider.is_none()
            && let Some(model) = first_model
        {
            default_provider = Some(if route == "deepseek" {
                DIRECT_DEEPSEEK_ROUTE.to_string()
            } else {
                route.clone()
            });
            default_model = Some(model);
        }

        let api_key_raw = provider
            .get("apiKey")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
            })?;
        let api_key = js_trim(api_key_raw).to_string();

        let base_url_raw = provider
            .get("baseUrl")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
            })?;

        if route == "deepseek" {
            if !api_key.is_empty() {
                environment.insert("DEEPSEEK_API_KEY".to_string(), Value::String(api_key));
            }
            if let Some(base_url) = normalize_base_url(base_url_raw, &route)? {
                environment.insert("DEEPSEEK_BASE_URL".to_string(), Value::String(base_url));
            }
            continue;
        }

        if profiles.contains_key(&route) {
            return Err(format!("Duplicate enabled provider id: {route}"));
        }
        let key_env = if api_key.is_empty() {
            None
        } else {
            let k = provider_credential_env_name(route.clone())?;
            environment.insert(k.clone(), Value::String(api_key));
            Some(k)
        };

        let api_format_raw = provider
            .get("apiFormat")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
            })?;
        let protocol = protocol_from_api_format(api_format_raw.to_string())?;
        let base_url = normalize_base_url(base_url_raw, &route)?;

        let mut models = Vec::new();
        for m in models_arr {
            let mobj = m
                .as_object()
                .ok_or_else(|| "TypeError: invalid model".to_string())?;
            let mid = mobj.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let id = js_trim(mid).to_string();
            if id.is_empty() {
                continue;
            }
            let context_raw = mobj
                .get("context")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    "TypeError: Cannot read properties of undefined (reading 'trim')".to_string()
                })?;
            let context_window = parse_context_window(context_raw.to_string())?;
            let mut m_out = Map::new();
            m_out.insert("id".to_string(), Value::String(id));
            if let Some(cw) = context_window {
                m_out.insert("contextWindow".to_string(), crate::js::number(cw));
            }
            if let Some(max_tok) = mobj
                .get("maxOutputTokens")
                .filter(|v| !crate::js::is_undefined(v))
            {
                m_out.insert("maxTokens".to_string(), max_tok.clone());
            }
            if let Some(inputs) = mobj.get("inputTypes").and_then(|v| v.as_array()) {
                m_out.insert("input".to_string(), Value::Array(inputs.clone()));
            }
            models.push(Value::Object(m_out));
        }

        let max_retries = match provider
            .get("maxRetries")
            .filter(|v| !crate::js::is_undefined(v))
        {
            Some(v) => {
                let n = crate::js::as_number(v).unwrap_or(f64::NAN);
                if n.is_nan() {
                    crate::js::number(f64::NAN)
                } else {
                    let rounded = n.round().clamp(0.0, 5.0);
                    crate::js::number(rounded)
                }
            }
            None => Value::Number(2.into()),
        };

        let headers_obj = provider.get("headers").and_then(|v| v.as_object());
        let profile_headers =
            resolve_runtime_headers_deterministic(headers_obj, Some(base_url_raw))?;

        let display_name = match provider.get("name").and_then(|v| v.as_str()) {
            Some(s) if !js_trim(s).is_empty() => js_trim(s).to_string(),
            Some(_) => route.clone(),
            None => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'trim')".to_string(),
                );
            }
        };

        let mut prof = Map::new();
        prof.insert("displayName".to_string(), Value::String(display_name));
        if let Some(ke) = key_env {
            prof.insert("apiKeyEnv".to_string(), Value::String(ke));
        }
        if let Some(proto) = protocol {
            prof.insert("api".to_string(), Value::String(proto));
        }
        if let Some(bu) = base_url {
            prof.insert("baseURL".to_string(), Value::String(bu));
        }
        if !models.is_empty() {
            prof.insert("models".to_string(), Value::Array(models));
        }
        if let Some(ph) = profile_headers {
            prof.insert("headers".to_string(), Value::Object(ph));
        }
        prof.insert(
            "retryPolicy".to_string(),
            json!({
                "mode": "normal",
                "maxRetries": max_retries,
                "retryableCodes": ["EMPTY_RESPONSE", "RATE_LIMIT", "SERVER", "TIMEOUT", "TRANSPORT"],
                "backoff": {
                    "initialDelayMs": 500,
                    "maxDelayMs": 3000,
                    "jitterRatio": 0.1
                }
            }),
        );
        profiles.insert(route, Value::Object(prof));
    }

    let mut out = Map::new();
    out.insert("profiles".to_string(), Value::Object(profiles));
    out.insert("environment".to_string(), Value::Object(environment));
    if let Some(dp) = default_provider {
        out.insert("defaultProvider".to_string(), Value::String(dp));
    }
    if let Some(dm) = default_model {
        out.insert("defaultModel".to_string(), Value::String(dm));
    }
    Ok(Value::Object(out))
}

fn file_extension(name: &str) -> String {
    let normalized = name.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or("");
    let Some(dot) = base.rfind('.') else {
        return String::new();
    };
    if dot > 0 && dot < base.len() - 1 {
        base[dot + 1..].to_lowercase()
    } else {
        String::new()
    }
}

fn is_valid_media_type_chars(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#' | b'$' | b'&' | b'^' | b'_' | b'.' | b'+' | b'-'
                )
        })
}

fn attachment_media_type(media_type: &str, name: &str) -> String {
    let trimmed = js_trim(media_type);
    if let Some((left, right)) = trimmed.split_once('/')
        && is_valid_media_type_chars(left)
        && is_valid_media_type_chars(right)
        && left.as_bytes()[0].is_ascii_alphanumeric()
        && right.as_bytes()[0].is_ascii_alphanumeric()
    {
        return slice_utf16_prefix(trimmed, 200);
    }
    let ext = file_extension(name);
    if !ext.is_empty() {
        slice_utf16_prefix(&format!("application/{ext}"), 200)
    } else {
        "application/octet-stream".to_string()
    }
}

fn normalize_relative_path(value: Option<&Value>, index: usize) -> Result<Option<String>, String> {
    let Some(val) = value else {
        return Ok(None);
    };
    if crate::js::is_undefined(val) || val.is_null() {
        return Ok(None);
    }
    let Some(raw) = val.as_str() else {
        return Err(format!("File {} has an invalid relative path", index + 1));
    };
    let s = raw.replace('\\', "/");
    let s = s.strip_prefix("./").unwrap_or(&s);
    let normalized = s.trim_end_matches('/');
    if normalized.is_empty() {
        return Ok(None);
    }
    if utf16_len(normalized) > MAX_ATTACHMENT_RELATIVE_PATH_CHARS {
        return Err(format!("File {} path is too long", index + 1));
    }
    let b = normalized.as_bytes();
    let is_drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    if normalized.starts_with('/')
        || is_drive
        || normalized
            .split('/')
            .any(|part| part == ".." || part.is_empty())
    {
        return Err(format!(
            "File {} path must stay inside the selected folder",
            index + 1
        ));
    }
    Ok(Some(normalized.to_string()))
}

/// Port of `asRunFiles` (`src/main/run-files.ts:14`).
pub fn as_run_files(value: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&value) {
        return Ok(crate::js::undefined());
    }
    let Some(arr) = value.as_array() else {
        return Err("files must be a non-empty list".to_string());
    };
    if arr.is_empty() {
        return Err("files must be a non-empty list".to_string());
    }
    if arr.len() > MAX_CHAT_ATTACHMENTS {
        return Err(format!(
            "Attach at most {MAX_CHAT_ATTACHMENTS} files per message"
        ));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (index, entry) in arr.iter().enumerate() {
        let Some(file) = entry.as_object() else {
            return Err(format!("File {} must be an object", index + 1));
        };
        let Some(data) = file.get("data").and_then(|v| v.as_str()) else {
            return Err(format!(
                "File {} must be base64-encoded and under 10 MB",
                index + 1
            ));
        };
        if !is_valid_base64(data) || utf16_len(data) > MAX_RUN_FILE_LENGTH {
            return Err(format!(
                "File {} must be base64-encoded and under 10 MB",
                index + 1
            ));
        }
        let Some(raw_name) = file.get("name").and_then(|v| v.as_str()) else {
            return Err(format!("File {} needs a short name", index + 1));
        };
        let name_trimmed = js_trim(raw_name);
        if name_trimmed.is_empty() || utf16_len(raw_name) > MAX_ATTACHMENT_NAME_CHARS {
            return Err(format!("File {} needs a short name", index + 1));
        }
        let media_type = match file.get("mediaType").and_then(|v| v.as_str()) {
            Some(mt) => attachment_media_type(mt, name_trimmed),
            None => attachment_media_type("", name_trimmed),
        };
        let relative_path = normalize_relative_path(file.get("relativePath"), index)?;
        let mut obj = Map::new();
        obj.insert("data".to_string(), Value::String(data.to_string()));
        obj.insert("mediaType".to_string(), Value::String(media_type));
        obj.insert("name".to_string(), Value::String(name_trimmed.to_string()));
        if let Some(rp) = relative_path {
            obj.insert("relativePath".to_string(), Value::String(rp));
        }
        out.push(Value::Object(obj));
    }
    Ok(Value::Array(out))
}

/// Port of `assertRunAttachmentBudget` (`src/main/run-files.ts:40`).
pub fn assert_run_attachment_budget(images: Value, files: Value) -> Result<Value, String> {
    let img_arr = if crate::js::is_undefined(&images) || images.is_null() {
        None
    } else if let Some(arr) = images.as_array() {
        Some(arr)
    } else {
        return Err("TypeError: (images ?? []) is not iterable".to_string());
    };
    let file_arr = if crate::js::is_undefined(&files) || files.is_null() {
        None
    } else if let Some(arr) = files.as_array() {
        Some(arr)
    } else {
        return Err("TypeError: (files ?? []) is not iterable".to_string());
    };

    let total = img_arr.map_or(0, Vec::len) + file_arr.map_or(0, Vec::len);
    if total > MAX_CHAT_ATTACHMENTS {
        return Err(format!(
            "Attach at most {MAX_CHAT_ATTACHMENTS} items per message"
        ));
    }
    let mut bytes: usize = 0;
    for item in img_arr
        .into_iter()
        .flatten()
        .chain(file_arr.into_iter().flatten())
    {
        let data = item
            .as_object()
            .and_then(|o| o.get("data"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                "TypeError: Cannot read properties of undefined (reading 'length')".to_string()
            })?;
        bytes += (utf16_len(data) * 3).div_ceil(4);
    }
    if bytes > MAX_RUN_ATTACHMENT_BYTES {
        let mb = MAX_RUN_ATTACHMENT_BYTES / 1024 / 1024;
        return Err(format!("Attachments must total under {mb} MB"));
    }
    Ok(crate::js::undefined())
}

/// Port of `asRunImages` (`src/main/run-images.ts:9`).
pub fn as_run_images(value: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&value) {
        return Ok(crate::js::undefined());
    }
    let Some(arr) = value.as_array() else {
        return Err("images must be a non-empty list".to_string());
    };
    if arr.is_empty() {
        return Err("images must be a non-empty list".to_string());
    }
    if arr.len() > MAX_CHAT_ATTACHMENTS {
        return Err(format!(
            "Attach at most {MAX_CHAT_ATTACHMENTS} images per message"
        ));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (index, entry) in arr.iter().enumerate() {
        let Some(image) = entry.as_object() else {
            return Err(format!("Image {} must be an object", index + 1));
        };
        let Some(media_type) = image.get("mediaType").and_then(|v| v.as_str()) else {
            return Err(format!(
                "Image {} must be a PNG, JPEG, WebP, or GIF",
                index + 1
            ));
        };
        if !MEDIA_TYPES.contains(&media_type) {
            return Err(format!(
                "Image {} must be a PNG, JPEG, WebP, or GIF",
                index + 1
            ));
        }
        let Some(data) = image.get("data").and_then(|v| v.as_str()) else {
            return Err(format!(
                "Image {} must be base64-encoded and under 6 MB",
                index + 1
            ));
        };
        if !is_valid_base64(data) || utf16_len(data) > MAX_PASTED_IMAGE_LENGTH {
            return Err(format!(
                "Image {} must be base64-encoded and under 6 MB",
                index + 1
            ));
        }
        let name_val = image.get("name").filter(|v| !crate::js::is_undefined(v));
        let trimmed_name = if let Some(nv) = name_val {
            let Some(ns) = nv.as_str() else {
                return Err(format!(
                    "Image {} name must be a short non-empty string",
                    index + 1
                ));
            };
            let t = js_trim(ns);
            if t.is_empty() || utf16_len(ns) > 128 {
                return Err(format!(
                    "Image {} name must be a short non-empty string",
                    index + 1
                ));
            }
            Some(t.to_string())
        } else {
            None
        };
        let mut obj = Map::new();
        obj.insert("data".to_string(), Value::String(data.to_string()));
        obj.insert(
            "mediaType".to_string(),
            Value::String(media_type.to_string()),
        );
        if let Some(n) = trimmed_name {
            obj.insert("name".to_string(), Value::String(n));
        }
        out.push(Value::Object(obj));
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ping_and_completion_helpers() {
        assert_eq!(
            provider_ping_url("https://api.example.com/v1///".to_string()).unwrap(),
            "https://api.example.com/v1/models"
        );
        assert_eq!(classify_ping_status(401.0).unwrap(), "auth");
        assert_eq!(classify_ping_status(200.0).unwrap(), "ok");
        assert_eq!(
            classify_completion_status(200.0, true).unwrap(),
            "unreachable"
        );
        assert_eq!(classify_completion_status(200.0, false).unwrap(), "ok");
    }

    #[test]
    fn test_parse_context_window_and_protocol() {
        assert_eq!(
            parse_context_window("128K".to_string()).unwrap(),
            Some(128_000.0)
        );
        assert_eq!(
            parse_context_window("1M".to_string()).unwrap(),
            Some(1_000_000.0)
        );
        assert_eq!(parse_context_window("0".to_string()).unwrap(), None);
        assert_eq!(
            protocol_from_api_format("openai-responses".to_string()).unwrap(),
            Some("openai-responses".to_string())
        );
        assert!(protocol_from_api_format("bogus".to_string()).is_err());
    }

    #[test]
    fn test_run_attachments_validation() {
        let imgs = as_run_images(json!([{"data":"AQID","mediaType":"image/png","name":" a.png "}]))
            .unwrap();
        assert_eq!(imgs[0]["name"], "a.png");
        assert!(as_run_images(json!([])).is_err());

        let files =
            as_run_files(json!([{"data":"AQID","name":"a.txt","relativePath":"sub\\a.txt"}]))
                .unwrap();
        assert_eq!(files[0]["relativePath"], "sub/a.txt");
        assert!(
            as_run_files(json!([{"data":"AQID","name":"a.txt","relativePath":"../etc"}])).is_err()
        );
        assert!(assert_run_attachment_budget(imgs, files).is_ok());
    }
}
