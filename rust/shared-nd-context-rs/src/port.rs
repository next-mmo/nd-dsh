//! The Rust port of `src/shared/nd-context.ts`.

#![forbid(unsafe_code)]

use crate::js;

const KINDS: &[&str] = &["personal", "company", "project"];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_ctx_id(v: Option<&serde_json::Value>) -> bool {
    v.and_then(serde_json::Value::as_str).is_some_and(|s| {
        let len = js_trim(s).encode_utf16().count();
        (1..=128).contains(&len)
    })
}

fn check_ctx<'a>(
    ctx: &'a serde_json::Value,
    prop: &str,
) -> Result<&'a serde_json::Map<String, serde_json::Value>, String> {
    if ctx.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{prop}')"
        ));
    }
    if js::is_undefined(ctx) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{prop}')"
        ));
    }
    Ok(ctx.as_object().unwrap_or_else(|| {
        static EMPTY: std::sync::OnceLock<serde_json::Map<String, serde_json::Value>> =
            std::sync::OnceLock::new();
        EMPTY.get_or_init(serde_json::Map::new)
    }))
}

fn js_str(v: Option<&serde_json::Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Null) => "null".into(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(o) if js::is_undefined(o) => "undefined".into(),
        Some(_) => "[object Object]".into(),
    }
}

/// Port of `isNdContextKind` (`src/shared/nd-context.ts:34`).
pub fn is_nd_context_kind(value: serde_json::Value) -> Result<bool, String> {
    Ok(value.as_str().is_some_and(|s| KINDS.contains(&s)))
}

/// Port of `isNdContext` (`src/shared/nd-context.ts:43`).
pub fn is_nd_context(value: serde_json::Value) -> Result<bool, String> {
    let Some(o) = value.as_object().filter(|m| {
        !(m.len() == 1
            && (m.contains_key("$undefined") || m.contains_key("$num") || m.contains_key("$utf16")))
    }) else {
        return Ok(false);
    };
    Ok(match o.get("kind").and_then(serde_json::Value::as_str) {
        Some("personal") => true,
        Some("company") => is_ctx_id(o.get("companyId")),
        Some("project") => is_ctx_id(o.get("companyId")) && is_ctx_id(o.get("projectId")),
        _ => false,
    })
}

/// Port of `asNdContext` (`src/shared/nd-context.ts:52`).
pub fn as_nd_context(value: serde_json::Value) -> Result<serde_json::Value, String> {
    if !is_nd_context(value.clone())? {
        return Err("A valid ND context (personal, company, or project) is required".into());
    }
    let Some(o) = value.as_object() else {
        return Err("A valid ND context (personal, company, or project) is required".into());
    };
    match o.get("kind").and_then(serde_json::Value::as_str) {
        Some("personal") => Ok(serde_json::json!({ "kind": "personal" })),
        Some("company") => Ok(
            serde_json::json!({ "kind": "company", "companyId": js_trim(&js_str(o.get("companyId"))) }),
        ),
        _ => Ok(serde_json::json!({
            "kind": "project",
            "companyId": js_trim(&js_str(o.get("companyId"))),
            "projectId": js_trim(&js_str(o.get("projectId"))),
        })),
    }
}

/// Port of `contextKey` (`src/shared/nd-context.ts:61`).
pub fn context_key(context: serde_json::Value) -> Result<serde_json::Value, String> {
    let o = check_ctx(&context, "kind")?;
    Ok(match o.get("kind").and_then(serde_json::Value::as_str) {
        Some("personal") => serde_json::Value::String("personal".into()),
        Some("company") => {
            serde_json::Value::String(format!("company:{}", js_str(o.get("companyId"))))
        }
        Some("project") => serde_json::Value::String(format!(
            "project:{}/{}",
            js_str(o.get("companyId")),
            js_str(o.get("projectId"))
        )),
        _ => js::undefined(),
    })
}

/// Port of `sameContext` (`src/shared/nd-context.ts:72`).
pub fn same_context(left: serde_json::Value, right: serde_json::Value) -> Result<bool, String> {
    Ok(context_key(left)? == context_key(right)?)
}

/// Port of `contextKind` (`src/shared/nd-context.ts:76`).
pub fn context_kind(context: serde_json::Value) -> Result<serde_json::Value, String> {
    let o = check_ctx(&context, "kind")?;
    Ok(o.get("kind").cloned().unwrap_or_else(js::undefined))
}

/// Port of `describeContext` (`src/shared/nd-context.ts:81`).
pub fn describe_context(context: serde_json::Value) -> Result<serde_json::Value, String> {
    let o = check_ctx(&context, "kind")?;
    Ok(match o.get("kind").and_then(serde_json::Value::as_str) {
        Some("personal") => serde_json::Value::String("Personal".into()),
        Some("company") => {
            serde_json::Value::String(format!("Company {}", js_str(o.get("companyId"))))
        }
        Some("project") => {
            serde_json::Value::String(format!("Project {}", js_str(o.get("projectId"))))
        }
        _ => js::undefined(),
    })
}

/// Port of `contributionSupportsContext` (`src/shared/nd-context.ts:92`).
pub fn contribution_supports_context(
    supported: Vec<String>,
    context: serde_json::Value,
) -> Result<bool, String> {
    let o = check_ctx(&context, "kind")?;
    Ok(o.get("kind")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|k| supported.iter().any(|s| s == k)))
}

/// Port of `personalContext` (`src/shared/nd-context.ts:97`).
pub fn personal_context() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "kind": "personal" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_formats_contexts() {
        let p = as_nd_context(
            serde_json::json!({"kind":"project","companyId":" c1 ","projectId":" p1 "}),
        )
        .unwrap();
        assert_eq!(context_key(p.clone()).unwrap(), "project:c1/p1");
        assert_eq!(describe_context(p).unwrap(), "Project p1");
        assert!(as_nd_context(serde_json::json!({})).is_err());
    }
}
