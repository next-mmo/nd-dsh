//! The Rust port of `src/shared/phone-input.ts`.

#![forbid(unsafe_code)]

use serde_json::Value;

const PHONE_INPUT_KEYS: &[&str] = &[
    "enter",
    "backspace",
    "tab",
    "escape",
    "delete",
    "home",
    "end",
    "left",
    "up",
    "right",
    "down",
];

/// Port of `isPhoneInputKey` (`src/shared/phone-input.ts:40`).
pub fn is_phone_input_key(value: Value) -> Result<bool, String> {
    Ok(value
        .as_str()
        .is_some_and(|s| PHONE_INPUT_KEYS.contains(&s)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_is_phone_input_key() {
        assert!(is_phone_input_key(json!("enter")).unwrap());
        assert!(is_phone_input_key(json!("down")).unwrap());
        assert!(!is_phone_input_key(json!("space")).unwrap());
        assert!(!is_phone_input_key(json!(123)).unwrap());
    }
}
