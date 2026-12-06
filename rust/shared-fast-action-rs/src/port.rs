//! The Rust port of `src/shared/fast-action.ts`.

#![forbid(unsafe_code)]

use crate::js;

type JsonMap = serde_json::Map<String, serde_json::Value>;

fn check_verb(a: &serde_json::Value) -> Result<Option<(&JsonMap, &str)>, String> {
    if a.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'verb')".to_string());
    }
    if js::is_undefined(a) {
        return Err("TypeError: Cannot read properties of undefined (reading 'verb')".to_string());
    }
    let Some(o) = a.as_object() else {
        return Ok(None);
    };
    let Some(verb) = o.get("verb").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    Ok(Some((o, verb)))
}

fn check_git_op(o: &serde_json::Map<String, serde_json::Value>) -> Result<Option<&str>, String> {
    let Some(params) = o.get("params") else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'operation')".to_string(),
        );
    };
    if params.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'operation')".to_string());
    }
    Ok(params
        .as_object()
        .and_then(|p| p.get("operation"))
        .and_then(serde_json::Value::as_str))
}

/// Port of `normalizedActionKind` (`src/shared/fast-action.ts:18`).
pub fn normalized_action_kind(a: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some((o, verb)) = check_verb(&a)? else {
        return Ok(js::undefined());
    };
    let kind = match verb {
        "READ_FILE" | "SEARCH_CODE" => "source.read",
        "APPLY_PATCH" => "source.write",
        "RUN_COMMAND" => "shell.execute",
        "CHECK_GIT" => match check_git_op(o)? {
            Some("status") => "git.status",
            Some("commit") => "git.commit",
            _ => "git.push",
        },
        "OPEN_FILE" => "surface.open",
        "RETRY" => "runtime.retry",
        "DONE" => "workflow.complete",
        "ESCALATE" => "runtime.escalation",
        _ => return Ok(js::undefined()),
    };
    Ok(serde_json::Value::String(kind.to_string()))
}

/// Port of `isFastActionDeterministicRead` (`src/shared/fast-action.ts:19`).
pub fn is_fast_action_deterministic_read(
    a: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some((o, verb)) = check_verb(&a)? else {
        return Ok(serde_json::Value::Bool(false));
    };
    let is_read = match verb {
        "READ_FILE" | "SEARCH_CODE" | "OPEN_FILE" | "DONE" => true,
        "CHECK_GIT" => check_git_op(o)? == Some("status"),
        _ => false,
    };
    Ok(serde_json::Value::Bool(is_read))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_actions() {
        let read = serde_json::json!({"verb":"READ_FILE","params":{"path":"a"},"writeScope":[]});
        assert_eq!(normalized_action_kind(read.clone()).unwrap(), "source.read");
        assert_eq!(is_fast_action_deterministic_read(read).unwrap(), true);
        assert!(normalized_action_kind(serde_json::Value::Null).is_err());
    }
}
