//! The Rust port of `src/main/browser-profiles/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

const DEFAULT_BROWSER_PROFILE_ID: &str = "default";
const LEGACY_BROWSER_PARTITION: &str = "persist:nd-dsh-browser";
const PROFILE_PARTITION_PREFIX: &str = "persist:nd-dsh-browser-";
const MAX_PROFILE_ID_LEN: usize = 64;

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn trim_js(value: &str) -> &str {
    value.trim_matches(is_js_whitespace)
}

fn is_valid_profile_id(clean: &str) -> bool {
    let bytes = clean.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_PROFILE_ID_LEN {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// Port of `browserProfilePartition` (`src/main/browser-profiles/browser-profile-store.ts:222`).
pub fn browser_profile_partition(profile_id: String) -> Result<String, String> {
    let clean = trim_js(&profile_id);
    if !is_valid_profile_id(clean) {
        return Err("Browser profile id is invalid".to_string());
    }
    if clean == DEFAULT_BROWSER_PROFILE_ID {
        return Ok(LEGACY_BROWSER_PARTITION.to_string());
    }
    Ok(format!("{PROFILE_PARTITION_PREFIX}{clean}"))
}

/// Port of `isBrowserProfileId` (`src/main/browser-profiles/browser-profile-store.ts:229`).
pub fn is_browser_profile_id(value: serde_json::Value) -> Result<bool, String> {
    let Some(s) = value.as_str() else {
        return Ok(false);
    };
    Ok(is_valid_profile_id(trim_js(s)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn partition_maps_default_and_custom_profiles() {
        assert_eq!(
            browser_profile_partition("default".into()).unwrap(),
            "persist:nd-dsh-browser"
        );
        assert_eq!(
            browser_profile_partition("  default\u{feff} ".into()).unwrap(),
            "persist:nd-dsh-browser"
        );
        assert_eq!(
            browser_profile_partition("0b6a2f5e-1f47-4a33-9c5c-6f0a2c1f9d11".into()).unwrap(),
            "persist:nd-dsh-browser-0b6a2f5e-1f47-4a33-9c5c-6f0a2c1f9d11"
        );
    }

    #[test]
    fn partition_rejects_invalid_ids() {
        for bad in [
            "",
            "   ",
            "-abc",
            "Default",
            "bad id!",
            "a_b",
            "\u{0085}default",
        ] {
            assert_eq!(
                browser_profile_partition(bad.into()),
                Err("Browser profile id is invalid".to_string()),
                "expected error for {bad:?}"
            );
        }
        let max_valid = "a".repeat(64);
        assert!(browser_profile_partition(max_valid).is_ok());
        let too_long = "a".repeat(65);
        assert!(browser_profile_partition(too_long).is_err());
    }

    #[test]
    fn is_browser_profile_id_checks_type_and_pattern() {
        assert!(is_browser_profile_id(json!("default")).unwrap());
        assert!(is_browser_profile_id(json!("  work-1  ")).unwrap());
        assert!(!is_browser_profile_id(json!("-bad")).unwrap());
        assert!(!is_browser_profile_id(json!("Default")).unwrap());
        assert!(!is_browser_profile_id(json!(null)).unwrap());
        assert!(!is_browser_profile_id(json!(123)).unwrap());
        assert!(!is_browser_profile_id(json!({})).unwrap());
        assert!(!is_browser_profile_id(json!([])).unwrap());
    }
}
