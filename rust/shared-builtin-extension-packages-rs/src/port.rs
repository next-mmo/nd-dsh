//! The Rust port of `src/shared/builtin-extension-packages.ts`.

#![forbid(unsafe_code)]

use serde_json::Value;

fn is_undefined_marker(v: &Value) -> bool {
    matches!(v, Value::Object(map) if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)))
}

/// Port of `defaultActivationContexts` (`src/shared/builtin-extension-packages.ts:318`).
pub fn default_activation_contexts(manifest: serde_json::Value) -> Result<Vec<String>, String> {
    if matches!(manifest, Value::Null) || is_undefined_marker(&manifest) {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'contexts')".to_string(),
        );
    }
    let contexts = match &manifest {
        Value::Object(map) => map.get("contexts"),
        _ => None,
    };
    let Some(contexts_val) = contexts else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'includes')".to_string(),
        );
    };
    if matches!(contexts_val, Value::Null) || is_undefined_marker(contexts_val) {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'includes')".to_string(),
        );
    }
    match contexts_val {
        Value::Array(items) => {
            if items.iter().any(|item| item == "personal") {
                Ok(vec!["personal".to_string()])
            } else {
                Ok(Vec::new())
            }
        }
        Value::String(s) => {
            if s.contains("personal") {
                Ok(vec!["personal".to_string()])
            } else {
                Ok(Vec::new())
            }
        }
        _ => Err("TypeError: manifest.contexts.includes is not a function".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn activates_personal_only_when_declared() {
        assert_eq!(
            default_activation_contexts(json!({ "contexts": ["personal", "company", "project"] })),
            Ok(vec!["personal".to_string()])
        );
        assert_eq!(
            default_activation_contexts(json!({ "contexts": ["project"] })),
            Ok(Vec::<String>::new())
        );
        assert_eq!(
            default_activation_contexts(json!({ "contexts": [] })),
            Ok(Vec::<String>::new())
        );
    }

    #[test]
    fn errors_when_manifest_or_contexts_missing() {
        assert!(default_activation_contexts(Value::Null).is_err());
        assert!(default_activation_contexts(json!({})).is_err());
    }
}
