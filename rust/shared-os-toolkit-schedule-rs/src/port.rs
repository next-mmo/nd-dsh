//! The Rust port of `src/shared/os-toolkit-schedule.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

const OS_TOOLKIT_EXTENSION_ID: &str = "nd.os-toolkit";
const MINUTES_PER_DAY: f64 = 24.0 * 60.0;
const OS_TOOLKIT_BACKENDS: &[&str] = &["auto", "native", "powertoys"];

const SETTING_KEYS: &[&str] = &[
    "schedulerEnabled",
    "backend",
    "dayStart",
    "nightStart",
    "applyApps",
    "applySystem",
    "lightSwitchSync",
    "startupReconcile",
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Port of `isOsToolkitBackendChoice` (`src/shared/os-toolkit-schedule.ts:28`).
pub fn is_os_toolkit_backend_choice(value: Value) -> Result<bool, String> {
    Ok(value
        .as_str()
        .is_some_and(|s| OS_TOOLKIT_BACKENDS.contains(&s)))
}

/// Port of `parseHHMM` (`src/shared/os-toolkit-schedule.ts:63`).
pub fn parse_hhmm(value: Value) -> Result<Option<f64>, String> {
    let Some(raw) = value.as_str() else {
        return Ok(None);
    };
    let trimmed = js_trim(raw);
    let Some((h_str, m_str)) = trimmed.split_once(':') else {
        return Ok(None);
    };
    if !((1..=2).contains(&h_str.len())
        && m_str.len() == 2
        && h_str.bytes().all(|b| b.is_ascii_digit())
        && m_str.bytes().all(|b| b.is_ascii_digit()))
    {
        return Ok(None);
    }
    let Ok(hours) = h_str.parse::<u32>() else {
        return Ok(None);
    };
    let Ok(minutes) = m_str.parse::<u32>() else {
        return Ok(None);
    };
    if hours > 23 || minutes > 59 {
        return Ok(None);
    }
    Ok(Some(f64::from(hours * 60 + minutes)))
}

/// Port of `formatHHMM` (`src/shared/os-toolkit-schedule.ts:74`).
pub fn format_hhmm(minutes: f64) -> Result<Value, String> {
    if !minutes.is_finite() || minutes.fract() != 0.0 || minutes < 0.0 || minutes >= MINUTES_PER_DAY
    {
        return Ok(Value::Null);
    }
    let m = minutes as u32;
    Ok(Value::String(format!("{:02}:{:02}", m / 60, m % 60)))
}

/// Port of `isLightNow` (`src/shared/os-toolkit-schedule.ts:105`).
pub fn is_light_now(day: f64, night: f64, current: f64) -> Result<bool, String> {
    Ok(if day < night {
        current >= day && current < night
    } else {
        current >= day || current < night
    })
}

fn read_times(schedule: Option<&Value>) -> Option<(f64, f64)> {
    let obj = schedule.and_then(|v| v.as_object())?;
    let day_val = obj.get("dayStart").cloned().unwrap_or(Value::Null);
    let night_val = obj.get("nightStart").cloned().unwrap_or(Value::Null);
    let day = parse_hhmm(day_val).ok().flatten()?;
    let night = parse_hhmm(night_val).ok().flatten()?;
    if day == night {
        return None;
    }
    Some((day, night))
}

/// Port of `timelineSegments` (`src/shared/os-toolkit-schedule.ts:129`).
pub fn timeline_segments(schedule: Option<Value>) -> Result<Vec<Value>, String> {
    let Some((day, night)) = read_times(schedule.as_ref()) else {
        return Ok(Vec::new());
    };
    let d = crate::js::number(day);
    let n = crate::js::number(night);
    let end = crate::js::number(MINUTES_PER_DAY);
    Ok(if day < night {
        vec![
            json!({ "theme": "dark", "start": 0, "end": d }),
            json!({ "theme": "light", "start": d, "end": n }),
            json!({ "theme": "dark", "start": n, "end": end }),
        ]
    } else {
        vec![
            json!({ "theme": "light", "start": 0, "end": n }),
            json!({ "theme": "dark", "start": n, "end": d }),
            json!({ "theme": "light", "start": d, "end": end }),
        ]
    })
}

/// Port of `describeScheduleIssue` (`src/shared/os-toolkit-schedule.ts:147`).
pub fn describe_schedule_issue(reason: String) -> Result<String, String> {
    Ok(if reason == "invalid-time" {
        "Both times must be 24-hour HH:MM, for example 07:00 and 19:00.".to_string()
    } else {
        "The light and dark start times must differ, otherwise there is nothing to schedule."
            .to_string()
    })
}

fn read_boolean(value: Option<&Value>, fallback: bool) -> bool {
    value.and_then(|v| v.as_bool()).unwrap_or(fallback)
}

fn read_time(value: Option<&Value>, fallback: &str) -> String {
    let Some(s) = value.and_then(|v| v.as_str()) else {
        return fallback.to_string();
    };
    let trimmed = js_trim(s);
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    if let Ok(Some(minutes)) = parse_hhmm(Value::String(trimmed.to_string()))
        && let Ok(Value::String(formatted)) = format_hhmm(minutes)
    {
        return formatted;
    }
    trimmed.to_string()
}

/// Port of `resolveOsToolkitSettings` (`src/shared/os-toolkit-schedule.ts:209`).
pub fn resolve_os_toolkit_settings(raw: Option<Value>) -> Result<Value, String> {
    let obj = raw.as_ref().and_then(|v| v.as_object());
    let backend = obj
        .and_then(|o| o.get("backend"))
        .filter(|v| is_os_toolkit_backend_choice((*v).clone()).unwrap_or(false))
        .and_then(|v| v.as_str())
        .unwrap_or("auto");

    Ok(json!({
        "schedulerEnabled": read_boolean(obj.and_then(|o| o.get("schedulerEnabled")), false),
        "backend": backend,
        "dayStart": read_time(obj.and_then(|o| o.get("dayStart")), "07:00"),
        "nightStart": read_time(obj.and_then(|o| o.get("nightStart")), "19:00"),
        "applyApps": read_boolean(obj.and_then(|o| o.get("applyApps")), true),
        "applySystem": read_boolean(obj.and_then(|o| o.get("applySystem")), true),
        "lightSwitchSync": read_boolean(obj.and_then(|o| o.get("lightSwitchSync")), true),
        "startupReconcile": read_boolean(obj.and_then(|o| o.get("startupReconcile")), true),
    }))
}

/// Port of `validateOsToolkitSetting` (`src/shared/os-toolkit-schedule.ts:230`).
pub fn validate_os_toolkit_setting(key: String, value: Value) -> Result<Value, String> {
    if !SETTING_KEYS.contains(&key.as_str()) {
        return Err(format!("OS Toolkit has no setting named \"{key}\"."));
    }
    if matches!(
        key.as_str(),
        "schedulerEnabled" | "applyApps" | "applySystem" | "lightSwitchSync" | "startupReconcile"
    ) {
        let Some(b) = value.as_bool() else {
            return Err(format!("\"{key}\" must be true or false."));
        };
        return Ok(Value::Bool(b));
    }
    if key == "backend" {
        if !is_os_toolkit_backend_choice(value.clone())? {
            return Err(format!(
                "\"{key}\" must be one of: {}.",
                OS_TOOLKIT_BACKENDS.join(", ")
            ));
        }
        return Ok(value);
    }
    let Some(minutes) = parse_hhmm(value)? else {
        return Err(format!("\"{key}\" must be a 24-hour time such as 07:00."));
    };
    let formatted = format_hhmm(minutes)?;
    Ok(formatted)
}

/// Port of `osToolkitApplyTarget` (`src/shared/os-toolkit-schedule.ts:269`).
pub fn os_toolkit_apply_target(
    extension_id: String,
    contribution_id: String,
    raw_mode: Value,
) -> Result<Value, String> {
    if extension_id != OS_TOOLKIT_EXTENSION_ID {
        return Err("Only OS Toolkit can change the Windows theme.".to_string());
    }
    match contribution_id.as_str() {
        "light-now" => return Ok(Value::String("light".to_string())),
        "dark-now" => return Ok(Value::String("dark".to_string())),
        "toggle" => return Ok(Value::String("toggle".to_string())),
        _ => {}
    }
    if let Some(mode) = raw_mode.as_str()
        && matches!(mode, "light" | "dark" | "toggle")
    {
        return Ok(Value::String(mode.to_string()));
    }
    Err("Choose light, dark, or toggle.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_format_hhmm() {
        assert_eq!(parse_hhmm(json!("7:00")).unwrap(), Some(420.0));
        assert_eq!(parse_hhmm(json!("24:00")).unwrap(), None);
        assert_eq!(format_hhmm(420.0).unwrap(), json!("07:00"));
        assert_eq!(format_hhmm(1440.0).unwrap(), Value::Null);
    }

    #[test]
    fn test_timeline_and_validation() {
        let segs =
            timeline_segments(Some(json!({"dayStart":"07:00","nightStart":"19:00"}))).unwrap();
        assert_eq!(segs.len(), 3);
        assert!(validate_os_toolkit_setting("dayStart".to_string(), json!("7:00")).is_ok());
        assert!(validate_os_toolkit_setting("dayStart".to_string(), json!("bad")).is_err());
        assert_eq!(
            os_toolkit_apply_target(
                OS_TOOLKIT_EXTENSION_ID.to_string(),
                "dark-now".to_string(),
                Value::Null
            )
            .unwrap(),
            "dark"
        );
    }
}
