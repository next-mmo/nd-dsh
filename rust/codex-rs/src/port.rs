//! The Rust port of `src/main/engines/codex/`.

#![forbid(unsafe_code)]

use serde_json::Value;

const POSITIVE_DECISIONS: &[&str] = &[
    "accepted", "accept", "approved", "approve", "allow", "allowed",
];
const NEGATIVE_DECISIONS: &[&str] = &[
    "declined",
    "decline",
    "denied",
    "deny",
    "rejected",
    "reject",
    "cancel",
    "cancelled",
];

/// Port of `asRecord` (`src/main/engines/codex/codex-wire.ts:50`).
pub fn as_record(value: Value, label: String) -> Result<Value, String> {
    if value.is_object() && !crate::js::is_undefined(&value) {
        // Note: structured markers ($num, $utf16, etc.) represent JS primitives, not objects.
        if crate::js::as_number(&value).is_none() && crate::js::string_units(&value).is_none() {
            return Ok(value);
        }
    }
    Err(format!("Codex app-server returned an invalid {label}"))
}

/// Port of `asText` (`src/main/engines/codex/codex-wire.ts:55`).
pub fn as_text(value: Value, label: String) -> Result<String, String> {
    if let Some(units) = crate::js::string_units(&value)
        && !units.is_empty()
    {
        return Ok(String::from_utf16_lossy(&units));
    }
    Err(format!("Codex app-server returned an invalid {label}"))
}

/// Port of `pickDecision` (`src/main/engines/codex/codex-wire.ts:402`).
pub fn pick_decision(available_decisions: Value, allow: bool) -> Result<String, String> {
    let offered: Vec<String> = match available_decisions.as_array() {
        Some(arr) => arr
            .iter()
            .filter_map(crate::js::string_units)
            .map(|u| String::from_utf16_lossy(&u))
            .collect(),
        None => Vec::new(),
    };

    let preferred = if allow {
        POSITIVE_DECISIONS
    } else {
        NEGATIVE_DECISIONS
    };
    for candidate in preferred {
        if offered.iter().any(|item| item == candidate) {
            return Ok((*candidate).to_string());
        }
    }
    if !allow && offered.iter().any(|item| item == "cancel") {
        return Ok("cancel".to_string());
    }
    if allow {
        Ok(offered
            .into_iter()
            .next()
            .unwrap_or_else(|| "accepted".to_string()))
    } else {
        Ok("decline".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn as_record_accepts_objects_only() {
        assert_eq!(
            as_record(json!({"a": 1}), "payload".into()).unwrap(),
            json!({"a": 1})
        );
        assert!(as_record(json!([1, 2]), "payload".into()).is_err());
        assert!(as_record(json!(null), "payload".into()).is_err());
        assert!(as_record(json!({"$undefined": true}), "payload".into()).is_err());
    }

    #[test]
    fn as_text_requires_non_empty_string() {
        assert_eq!(as_text(json!("ok"), "id".into()).unwrap(), "ok");
        assert!(as_text(json!(""), "id".into()).is_err());
        assert!(as_text(json!(42), "id".into()).is_err());
    }

    #[test]
    fn pick_decision_prefers_known_tokens() {
        assert_eq!(
            pick_decision(json!(["allow", "accept"]), true).unwrap(),
            "accept"
        );
        assert_eq!(
            pick_decision(json!(["cancel", "deny"]), false).unwrap(),
            "deny"
        );
        assert_eq!(
            pick_decision(json!(["custom-yes"]), true).unwrap(),
            "custom-yes"
        );
        assert_eq!(pick_decision(json!(null), true).unwrap(), "accepted");
        assert_eq!(pick_decision(json!(null), false).unwrap(), "decline");
    }
}
