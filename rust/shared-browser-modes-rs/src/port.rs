//! The Rust port of `src/shared/browser-modes.ts`.

#![forbid(unsafe_code)]

const MODES: &[&str] = &["auto", "extension", "cdp", "browser-agent"];

/// Port of `isWebBrowserMode` (`src/shared/browser-modes.ts:44`).
pub fn is_web_browser_mode(value: serde_json::Value) -> Result<bool, String> {
    Ok(value.as_str().is_some_and(|s| MODES.contains(&s)))
}

/// Port of `normalizeWebBrowserModeSettings` (`src/shared/browser-modes.ts:49`).
pub fn normalize_web_browser_mode_settings(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let input = value.as_object();
    let mode = input
        .and_then(|o| o.get("mode"))
        .and_then(serde_json::Value::as_str)
        .filter(|s| MODES.contains(s))
        .unwrap_or("auto");
    let agent_fallback = input
        .and_then(|o| o.get("agentFallback"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let visual_recovery = input
        .and_then(|o| o.get("visualRecovery"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    Ok(serde_json::json!({
        "mode": mode,
        "agentFallback": agent_fallback,
        "visualRecovery": visual_recovery,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalizes_modes() {
        assert!(is_web_browser_mode(serde_json::json!("cdp")).unwrap());
        assert!(!is_web_browser_mode(serde_json::json!("invalid")).unwrap());
        assert_eq!(
            normalize_web_browser_mode_settings(
                serde_json::json!({"mode":"extension","agentFallback":true})
            )
            .unwrap(),
            serde_json::json!({"mode":"extension","agentFallback":true,"visualRecovery":true})
        );
    }
}
