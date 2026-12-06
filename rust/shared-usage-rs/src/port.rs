//! The Rust port of `src/shared/usage.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn js_num(v: Option<&serde_json::Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(serde_json::Value::Null) | Some(serde_json::Value::Bool(false)) => 0.0,
        Some(serde_json::Value::Bool(true)) => 1.0,
        Some(serde_json::Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Some(val) => js::as_number(val).unwrap_or(f64::NAN),
    }
}

fn check_obj<'a>(
    v: &'a serde_json::Value,
    prop: &str,
) -> Result<Option<&'a serde_json::Map<String, serde_json::Value>>, String> {
    if v.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{prop}')"
        ));
    }
    if js::is_undefined(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{prop}')"
        ));
    }
    Ok(v.as_object())
}

fn field(obj: Option<&serde_json::Map<String, serde_json::Value>>, key: &str) -> f64 {
    js_num(obj.and_then(|o| o.get(key)))
}

/// Port of `billedInputTokens` (`src/shared/usage.ts:33`).
pub fn billed_input_tokens(totals: serde_json::Value) -> Result<f64, String> {
    let o = check_obj(&totals, "uncachedInputTokens")?;
    Ok(
        field(o, "uncachedInputTokens")
            + field(o, "cacheReadTokens")
            + field(o, "cacheWriteTokens"),
    )
}

/// Port of `cacheHitRate` (`src/shared/usage.ts:38`).
pub fn cache_hit_rate(totals: serde_json::Value) -> Result<Option<f64>, String> {
    let input = billed_input_tokens(totals.clone())?;
    if input > 0.0 {
        let reads = field(totals.as_object(), "cacheReadTokens");
        Ok(Some(reads / input * 100.0))
    } else {
        Ok(None)
    }
}

/// Port of `addUsageTotals` (`src/shared/usage.ts:43`).
pub fn add_usage_totals(
    target: serde_json::Value,
    source: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let t = check_obj(&target, "steps")?;
    let s = check_obj(&source, "steps")?;
    let sum = |k: &str| js::number(field(t, k) + field(s, k));
    Ok(serde_json::json!({
        "steps": sum("steps"),
        "uncachedInputTokens": sum("uncachedInputTokens"),
        "cacheReadTokens": sum("cacheReadTokens"),
        "cacheWriteTokens": sum("cacheWriteTokens"),
        "outputTokens": sum("outputTokens"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_and_computes_hit_rate() {
        let a = serde_json::json!({"steps":1,"uncachedInputTokens":10,"cacheReadTokens":30,"cacheWriteTokens":10,"outputTokens":5});
        let b = serde_json::json!({"steps":2,"uncachedInputTokens":20,"cacheReadTokens":10,"cacheWriteTokens":20,"outputTokens":15});
        assert_eq!(billed_input_tokens(a.clone()).unwrap(), 50.0);
        assert_eq!(cache_hit_rate(a.clone()).unwrap(), Some(60.0));
        let added = add_usage_totals(a, b).unwrap();
        assert_eq!(added["steps"], 3);
        assert_eq!(added["outputTokens"], 20);
    }
}
