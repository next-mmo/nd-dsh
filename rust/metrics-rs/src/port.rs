//! The Rust port of `src/main/metrics/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Number, Value};

fn optional_number(value: Option<&Value>) -> Option<f64> {
    let n = value.and_then(Value::as_f64)?;
    if n.is_finite() { Some(n) } else { None }
}

fn sum_defined(values: [Option<&Value>; 3]) -> Option<f64> {
    let mut total = 0.0_f64;
    let mut seen = false;
    for value in values {
        if let Some(parsed) = optional_number(value) {
            total += parsed;
            seen = true;
        }
    }
    if seen { Some(total) } else { None }
}

fn to_json_number(n: f64) -> Option<Value> {
    if n == 0.0 {
        return Some(Value::Number(Number::from(0)));
    }
    if n.fract() == 0.0 && (-9_007_199_254_740_991.0..=9_007_199_254_740_991.0).contains(&n) {
        return Some(Value::Number(Number::from(n as i64)));
    }
    Number::from_f64(n).map(Value::Number)
}

/// Port of `usageCounters` (`src/main/metrics/task-metrics.ts:324`).
pub fn usage_counters(usage: serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    let Value::Object(record) = usage else {
        return Ok(None);
    };
    let input = optional_number(record.get("inputTokens")).or_else(|| {
        sum_defined([
            record.get("uncachedInputTokens"),
            record.get("cacheReadTokens"),
            record.get("cacheWriteTokens"),
        ])
    });
    let output = optional_number(record.get("outputTokens"));
    if input.is_none() && output.is_none() {
        return Ok(None);
    }
    let mut result = Map::new();
    if let Some(val) = input.and_then(to_json_number) {
        result.insert("inputTokens".to_string(), val);
    }
    if let Some(val) = output.and_then(to_json_number) {
        result.insert("outputTokens".to_string(), val);
    }
    if result.is_empty() {
        return Ok(None);
    }
    Ok(Some(Value::Object(result)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_direct_and_split_input_tokens() {
        assert_eq!(
            usage_counters(json!({ "inputTokens": 5, "outputTokens": 2 })),
            Ok(Some(json!({ "inputTokens": 5, "outputTokens": 2 })))
        );
        assert_eq!(
            usage_counters(json!({
                "uncachedInputTokens": 5,
                "cacheReadTokens": 3,
                "cacheWriteTokens": 2
            })),
            Ok(Some(json!({ "inputTokens": 10 })))
        );
    }

    #[test]
    fn handles_missing_zero_and_non_object_inputs() {
        assert_eq!(
            usage_counters(json!({ "uncachedInputTokens": 0 })),
            Ok(Some(json!({ "inputTokens": 0 })))
        );
        assert_eq!(usage_counters(json!({})), Ok(None));
        assert_eq!(usage_counters(Value::Null), Ok(None));
        assert_eq!(usage_counters(json!([])), Ok(None));
        assert_eq!(usage_counters(json!({ "inputTokens": "5" })), Ok(None));
    }
}
