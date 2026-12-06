//! The Rust port of `src/shared/workspace-profile.ts`.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Port of `isWorkspaceProfile` (`src/shared/workspace-profile.ts:15`).
pub fn is_workspace_profile(value: serde_json::Value) -> Result<bool, String> {
    Ok(matches!(value, Value::String(ref s) if s == "general" || s == "coding"))
}

#[cfg(test)]
mod tests {
    use super::is_workspace_profile;
    use serde_json::json;

    #[test]
    fn validates_workspace_profiles() {
        assert!(is_workspace_profile(json!("general")).unwrap());
        assert!(is_workspace_profile(json!("coding")).unwrap());
        assert!(!is_workspace_profile(json!("other")).unwrap());
        assert!(!is_workspace_profile(json!(null)).unwrap());
        assert!(!is_workspace_profile(json!(123)).unwrap());
    }
}
