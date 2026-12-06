//! The Rust port of `src/main/core/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const ND_CORE_PROTOCOL_VERSION: i64 = 1;
const ND_CORE_DEADLINE_MARGIN_MS: f64 = 250.0;
const ND_CORE_MIN_DEADLINE_MS: f64 = 50.0;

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

fn is_undefined_or_none(value: Option<&Value>) -> bool {
    match value {
        None => true,
        Some(v) => crate::js::is_undefined(v),
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn host_platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

/// Port of `backgroundProcessEnvironment` (`src/main/core/background-process-environment.ts:2`).
pub fn background_process_environment(
    environment: serde_json::Value,
    preload_path: String,
    platform: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let effective_is_win32 = if crate::js::is_undefined(&platform) {
        host_platform() == "win32"
    } else {
        matches!(platform.as_str(), Some("win32"))
    };

    if !effective_is_win32 {
        return Ok(environment);
    }

    if environment.is_null() || crate::js::is_undefined(&environment) {
        return Err(
            "TypeError: Cannot read properties of null (reading 'NODE_OPTIONS')".to_string(),
        );
    }

    let serialized_path = serde_json::to_string(&preload_path).map_err(|e| e.to_string())?;
    let requirement = format!("--require {serialized_path}");

    let mut out = match &environment {
        Value::Object(map) if !is_marker(&environment) => map.clone(),
        Value::Array(items) => {
            let mut map = Map::new();
            for (i, item) in items.iter().enumerate() {
                map.insert(i.to_string(), item.clone());
            }
            map
        }
        Value::String(s) => {
            let mut map = Map::new();
            for (i, ch) in s.encode_utf16().enumerate() {
                let s_ch = String::from_utf16_lossy(&[ch]);
                map.insert(i.to_string(), Value::String(s_ch));
            }
            map
        }
        _ => Map::new(),
    };

    let existing = match out.get("NODE_OPTIONS") {
        None | Some(Value::Null) => String::new(),
        Some(v) if crate::js::is_undefined(v) => String::new(),
        Some(Value::String(s)) => js_trim(s).to_string(),
        Some(_) => {
            return Err("TypeError: environment.NODE_OPTIONS?.trim is not a function".to_string());
        }
    };

    let node_options = if existing.contains(&requirement) {
        existing
    } else if existing.is_empty() {
        requirement
    } else {
        format!("{existing} {requirement}")
    };

    out.insert("NODE_OPTIONS".to_string(), Value::String(node_options));
    Ok(Value::Object(out))
}

/// Port of `validateOsThemeSetParams` (`src/main/core/core-os-theme.ts:37`).
pub fn validate_os_theme_set_params(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let params = match &value {
        Value::Object(map) if !is_marker(&value) => map,
        _ => return Err("Invalid theme update".to_string()),
    };

    if params
        .keys()
        .any(|key| key != "theme" && key != "apps" && key != "system")
    {
        return Err("Invalid theme update".to_string());
    }

    let theme = match params.get("theme").and_then(Value::as_str) {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => return Err("Invalid theme update".to_string()),
    };

    let apps = match params.get("apps") {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err("Invalid theme update".to_string()),
    };

    let system = match params.get("system") {
        None => None,
        Some(v) if crate::js::is_undefined(v) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err("Invalid theme update".to_string()),
    };

    if apps == Some(false) && system == Some(false) {
        return Err("A theme update must target apps or system".to_string());
    }

    let mut out = Map::new();
    out.insert("theme".to_string(), Value::String(theme.to_string()));
    if let Some(b) = apps {
        out.insert("apps".to_string(), Value::Bool(b));
    }
    if let Some(b) = system {
        out.insert("system".to_string(), Value::Bool(b));
    }
    Ok(Value::Object(out))
}

/// Port of `resolveCoreDeadlineMs` (`src/main/core/core-protocol.ts:110`).
pub fn resolve_core_deadline_ms(
    timeout_ms: f64,
    explicit: Option<f64>,
) -> Result<Option<f64>, String> {
    if let Some(value) = explicit {
        return Ok(Some(value.floor()));
    }
    let derived = timeout_ms.floor() - ND_CORE_DEADLINE_MARGIN_MS;
    if derived >= ND_CORE_MIN_DEADLINE_MS {
        Ok(Some(derived))
    } else {
        Ok(None)
    }
}

/// Port of `buildCoreRequestFrame` (`src/main/core/core-protocol.ts:130`).
pub fn build_core_request_frame(input: serde_json::Value) -> Result<serde_json::Value, String> {
    if input.is_null() || crate::js::is_undefined(&input) {
        return Err("TypeError: Cannot read properties of null (reading 'id')".to_string());
    }

    let obj = match &input {
        Value::Object(map) if !is_marker(&input) => Some(map),
        _ => None,
    };

    let id = obj
        .and_then(|m| m.get("id"))
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    let method = obj
        .and_then(|m| m.get("method"))
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    let deadline_ms = obj.and_then(|m| m.get("deadlineMs"));
    let params = obj
        .and_then(|m| m.get("params"))
        .cloned()
        .unwrap_or_else(crate::js::undefined);

    let mut out = Map::new();
    out.insert("version".to_string(), json!(ND_CORE_PROTOCOL_VERSION));
    out.insert("kind".to_string(), Value::String("request".to_string()));
    out.insert("id".to_string(), id);
    out.insert("method".to_string(), method);
    if let Some(dl) = deadline_ms
        && !crate::js::is_undefined(dl)
    {
        out.insert("deadlineMs".to_string(), dl.clone());
    }
    out.insert("params".to_string(), params);
    Ok(Value::Object(out))
}

/// Port of `validateSystemVolumeUpdate` (`src/main/core/core-system-volume.ts:9`).
pub fn validate_system_volume_update(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let update = match &value {
        Value::Object(map) if !is_marker(&value) => map,
        _ => return Err("Invalid system volume update".to_string()),
    };

    if update.keys().any(|key| key != "level" && key != "muted") {
        return Err("Invalid system volume update".to_string());
    }

    let level = update.get("level");
    let muted = update.get("muted");

    if is_undefined_or_none(level) && is_undefined_or_none(muted) {
        return Err("Invalid system volume update".to_string());
    }

    if let Some(lv) = level
        && !crate::js::is_undefined(lv)
    {
        let Some(n) = crate::js::as_number(lv) else {
            return Err("Invalid system volume update".to_string());
        };
        if !n.is_finite() || !(0.0..=100.0).contains(&n) {
            return Err("Invalid system volume update".to_string());
        }
    }

    if let Some(m) = muted
        && !crate::js::is_undefined(m)
        && !m.is_boolean()
    {
        return Err("Invalid system volume update".to_string());
    }

    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn background_process_env_adds_require_on_win32() {
        let out = background_process_environment(
            json!({ "FOO": "bar" }),
            "C:\\app\\preload.cjs".to_string(),
            json!("win32"),
        )
        .unwrap();
        assert_eq!(out["FOO"], "bar");
        assert_eq!(
            out["NODE_OPTIONS"],
            "--require \"C:\\\\app\\\\preload.cjs\""
        );

        let linux = background_process_environment(
            json!({ "FOO": "bar" }),
            "/app/preload.cjs".to_string(),
            json!("linux"),
        )
        .unwrap();
        assert_eq!(linux, json!({ "FOO": "bar" }));

        let null_platform = background_process_environment(
            json!({ "FOO": "bar" }),
            "C:\\app\\preload.cjs".to_string(),
            Value::Null,
        )
        .unwrap();
        assert_eq!(null_platform, json!({ "FOO": "bar" }));
    }

    #[test]
    fn validates_os_theme_set_params() {
        assert_eq!(
            validate_os_theme_set_params(json!({ "theme": "dark", "apps": true })).unwrap(),
            json!({ "theme": "dark", "apps": true })
        );
        assert!(validate_os_theme_set_params(json!({ "theme": "blue" })).is_err());
        assert_eq!(
            validate_os_theme_set_params(
                json!({ "theme": "light", "apps": false, "system": false })
            )
            .unwrap_err(),
            "A theme update must target apps or system"
        );
    }

    #[test]
    fn resolves_core_deadline_ms() {
        assert_eq!(
            resolve_core_deadline_ms(3000.0, None).unwrap(),
            Some(2750.0)
        );
        assert_eq!(resolve_core_deadline_ms(299.0, None).unwrap(), None);
        assert_eq!(resolve_core_deadline_ms(300.0, None).unwrap(), Some(50.0));
        assert_eq!(
            resolve_core_deadline_ms(500.0, Some(120.9)).unwrap(),
            Some(120.0)
        );
    }

    #[test]
    fn builds_core_request_frame() {
        let frame = build_core_request_frame(json!({
            "id": "1",
            "method": "health",
            "params": { "a": 1 }
        }))
        .unwrap();
        assert_eq!(
            frame,
            json!({
                "version": 1,
                "kind": "request",
                "id": "1",
                "method": "health",
                "params": { "a": 1 }
            })
        );
    }

    #[test]
    fn validates_system_volume_update() {
        assert_eq!(
            validate_system_volume_update(json!({ "level": 50, "muted": false })).unwrap(),
            json!({ "level": 50, "muted": false })
        );
        assert!(validate_system_volume_update(json!({ "level": 101 })).is_err());
        assert!(validate_system_volume_update(json!({})).is_err());
    }
}
