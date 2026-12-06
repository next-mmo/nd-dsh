//! The Rust port of `src/shared/token-saver.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

/// Port of `defaultTokenSaverSettings` (`src/shared/token-saver.ts:108`).
pub fn default_token_saver_settings() -> Result<Value, String> {
    Ok(json!({
        "version": 1,
        "ndEnabled": true,
        "mode": "automatic",
        "externalEnabled": false,
        "externalApps": {},
        "qualityProtection": true,
    }))
}

/// Port of `emptyTokenSaverCounters` (`src/shared/token-saver.ts:119`).
pub fn empty_token_saver_counters() -> Result<Value, String> {
    Ok(json!({
        "originalChars": 0,
        "optimizedChars": 0,
        "avoidedChars": 0,
        "operations": 0,
        "fallbacks": 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_counters_match_contract() {
        let settings = default_token_saver_settings().unwrap();
        assert_eq!(settings["mode"], "automatic");
        assert_eq!(settings["ndEnabled"], true);
        let counters = empty_token_saver_counters().unwrap();
        assert_eq!(counters["operations"], 0);
    }
}
