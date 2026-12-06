//! The Rust port of `src/shared/extension-runtime-policy.ts`.

#![forbid(unsafe_code)]

use crate::js;
use std::collections::HashSet;

const DEFAULT_BG: &[&str] = &["nd.phone-audio", "nd.tutor"];

fn is_ext_id(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=160).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'.' || c == b'-')
}

fn ext_id_list(v: Option<&serde_json::Value>) -> Vec<String> {
    let Some(arr) = v.and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    arr.iter()
        .filter_map(|x| x.as_str().filter(|s| is_ext_id(s)))
        .take(1000)
        .filter(|s| seen.insert((*s).to_string()))
        .map(str::to_string)
        .collect()
}

fn bounded(
    raw: Option<&serde_json::Map<String, serde_json::Value>>,
    key: &str,
    fallback: i64,
    min: f64,
    max: f64,
) -> i64 {
    raw.and_then(|r| r.get(key))
        .and_then(js::as_number)
        .filter(|n| n.is_finite())
        .map(|n| n.floor().max(min).min(max) as i64)
        .unwrap_or(fallback)
}

/// Port of `normalizeExtensionRuntimePolicy` (`src/shared/extension-runtime-policy.ts:36`).
pub fn normalize_extension_runtime_policy(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let raw = value.as_object();
    Ok(serde_json::json!({
        "backgroundExtensionIds": ext_id_list(raw.and_then(|r| r.get("backgroundExtensionIds"))),
        "backgroundDisabledExtensionIds": ext_id_list(raw.and_then(|r| r.get("backgroundDisabledExtensionIds"))),
        "fullscreenDisabledExtensionIds": ext_id_list(raw.and_then(|r| r.get("fullscreenDisabledExtensionIds"))),
        "maxBackgroundViews": bounded(raw, "maxBackgroundViews", 4, 0.0, 16.0),
        "idleTimeoutMinutes": bounded(raw, "idleTimeoutMinutes", 5, 1.0, 20.0),
    }))
}

fn get_str_list(policy: &serde_json::Value, key: &str) -> Result<Vec<String>, String> {
    if policy.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    if js::is_undefined(policy) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    let Some(arr) = policy
        .as_object()
        .and_then(|o| o.get(key))
        .and_then(serde_json::Value::as_array)
    else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'includes')".to_string(),
        );
    };
    Ok(arr
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_string)
        .collect())
}

fn dedup_push(mut list: Vec<String>, item: String) -> Vec<String> {
    let mut seen = HashSet::new();
    list.push(item);
    list.retain(|x| seen.insert(x.clone()));
    list
}

/// Port of `extensionRunsInBackground` (`src/shared/extension-runtime-policy.ts:52`).
pub fn extension_runs_in_background(
    policy: serde_json::Value,
    extension_id: String,
) -> Result<bool, String> {
    if get_str_list(&policy, "backgroundDisabledExtensionIds")?.contains(&extension_id) {
        return Ok(false);
    }
    if get_str_list(&policy, "backgroundExtensionIds")?.contains(&extension_id) {
        return Ok(true);
    }
    Ok(DEFAULT_BG.contains(&extension_id.as_str()))
}

/// Port of `setBackgroundExtension` (`src/shared/extension-runtime-policy.ts:59`).
pub fn set_background_extension(
    policy: serde_json::Value,
    extension_id: String,
    enabled: bool,
) -> Result<serde_json::Value, String> {
    let bg = get_str_list(&policy, "backgroundExtensionIds")?;
    let dis = get_str_list(&policy, "backgroundDisabledExtensionIds")?;
    let mut out = policy.as_object().cloned().unwrap_or_default();
    out.insert(
        "backgroundExtensionIds".into(),
        serde_json::json!(if enabled {
            dedup_push(bg, extension_id.clone())
        } else {
            bg.into_iter().filter(|id| id != &extension_id).collect()
        }),
    );
    out.insert(
        "backgroundDisabledExtensionIds".into(),
        serde_json::json!(if enabled {
            dis.into_iter().filter(|id| id != &extension_id).collect()
        } else {
            dedup_push(dis, extension_id)
        }),
    );
    Ok(serde_json::Value::Object(out))
}

/// Port of `extensionOpensFullscreen` (`src/shared/extension-runtime-policy.ts:69`).
pub fn extension_opens_fullscreen(
    policy: serde_json::Value,
    extension_id: String,
) -> Result<bool, String> {
    Ok(!get_str_list(&policy, "fullscreenDisabledExtensionIds")?.contains(&extension_id))
}

/// Port of `setExtensionFullscreen` (`src/shared/extension-runtime-policy.ts:74`).
pub fn set_extension_fullscreen(
    policy: serde_json::Value,
    extension_id: String,
    enabled: bool,
) -> Result<serde_json::Value, String> {
    let fs = get_str_list(&policy, "fullscreenDisabledExtensionIds")?;
    let mut out = policy.as_object().cloned().unwrap_or_default();
    out.insert(
        "fullscreenDisabledExtensionIds".into(),
        serde_json::json!(if enabled {
            fs.into_iter().filter(|id| id != &extension_id).collect()
        } else {
            dedup_push(fs, extension_id)
        }),
    );
    Ok(serde_json::Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_runtime_policy() {
        let p = normalize_extension_runtime_policy(serde_json::json!({})).unwrap();
        assert!(extension_runs_in_background(p.clone(), "nd.tutor".into()).unwrap());
        let p2 = set_background_extension(p, "nd.tutor".into(), false).unwrap();
        assert!(!extension_runs_in_background(p2.clone(), "nd.tutor".into()).unwrap());
        let p3 = set_extension_fullscreen(p2, "nd.tutor".into(), false).unwrap();
        assert!(!extension_opens_fullscreen(p3, "nd.tutor".into()).unwrap());
    }
}
