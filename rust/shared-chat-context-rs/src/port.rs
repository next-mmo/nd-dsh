//! The Rust port of `src/shared/chat-context.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn as_record(value: &serde_json::Value) -> Option<&serde_json::Map<String, serde_json::Value>> {
    value.as_object().filter(|o| {
        !(o.len() == 1
            && (o.contains_key("$undefined") || o.contains_key("$num") || o.contains_key("$utf16")))
    })
}

fn count(value: Option<&serde_json::Value>) -> Option<f64> {
    let n = value.and_then(js::as_number)?;
    if n.is_finite() && n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 && n >= 0.0 {
        Some(if n == 0.0 { 0.0 } else { n })
    } else {
        None
    }
}

fn opt_num(v: Option<f64>) -> serde_json::Value {
    match v {
        Some(n) => js::number(n),
        None => js::undefined(),
    }
}

/// Port of `readChatContextUsage` (`src/shared/chat-context.ts:22`).
pub fn read_chat_context_usage(values: serde_json::Value) -> Result<serde_json::Value, String> {
    let projections = as_record(&values);
    let pressure = projections
        .and_then(|p| p.get("contextPressure"))
        .and_then(as_record);
    let breakdown = projections
        .and_then(|p| p.get("contextBreakdown"))
        .and_then(as_record);
    let usage = projections
        .and_then(|p| p.get("tokenUsage"))
        .and_then(as_record);

    let projected = count(pressure.and_then(|p| p.get("projectedTokens")));
    let used = projected.or_else(|| count(pressure.and_then(|p| p.get("pressureTokens"))));
    let capacity = count(pressure.and_then(|p| p.get("contextWindow"))).filter(|&c| c != 0.0);

    let defs = [
        ("messageTokens", "Messages", "#429bfa"),
        ("toolsTokens", "Tool definitions", "#357dca"),
        ("systemTokens", "System prompt", "#315577"),
    ];
    let counts: Vec<Option<f64>> = defs
        .iter()
        .map(|(k, _, _)| count(breakdown.and_then(|b| b.get(*k))))
        .collect();
    let total: f64 = counts.iter().flatten().sum();
    let parts: Vec<serde_json::Value> = if counts.iter().all(Option::is_some) && total > 0.0 {
        defs.iter()
            .zip(counts.iter())
            .map(|((_, label, color), c)| {
                let tokens = c.unwrap_or(0.0);
                serde_json::json!({
                    "label": label,
                    "tokens": js::number(tokens),
                    "percent": js::number(tokens / total * 100.0),
                    "color": color,
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    let uncached = count(usage.and_then(|u| u.get("uncachedInputTokens")));
    let reads = count(usage.and_then(|u| u.get("cacheReadTokens")));
    let writes = count(usage.and_then(|u| u.get("cacheWriteTokens")));
    let input = match (uncached, reads, writes) {
        (Some(u), Some(r), Some(w)) => Some(u + r + w),
        _ => None,
    };
    let percent = match (used, capacity) {
        (Some(u), Some(c)) => Some(u / c * 100.0),
        _ => None,
    };
    let cache_hit_rate = match (input, reads) {
        (Some(i), Some(r)) if i > 0.0 => Some(r / i * 100.0),
        _ => None,
    };

    Ok(serde_json::json!({
        "used": opt_num(used),
        "capacity": opt_num(capacity),
        "percent": opt_num(percent),
        "estimated": projected.is_some(),
        "parts": parts,
        "cacheHitRate": opt_num(cache_hit_rate),
        "input": opt_num(input),
        "output": opt_num(count(usage.and_then(|u| u.get("outputTokens")))),
    }))
}

fn format_scaled_one_decimal(v: f64, suffix: char) -> String {
    if v.is_infinite() {
        return format!("Infinity{suffix}");
    }
    if v.abs() >= 1e21 {
        let s = format!("{v:e}");
        let js_exp = if let Some((m, e)) = s.split_once('e') {
            format!("{m}e+{e}")
        } else {
            s
        };
        return format!("{js_exp}{suffix}");
    }
    let rounded = format!("{v:.1}");
    let trimmed = rounded.strip_suffix(".0").unwrap_or(&rounded);
    format!("{trimmed}{suffix}")
}

/// Port of `formatContextTokens` (`src/shared/chat-context.ts:58`).
pub fn format_context_tokens(value: f64) -> Result<String, String> {
    if value >= 1_000_000.0 {
        return Ok(format_scaled_one_decimal(value / 1_000_000.0, 'M'));
    }
    if value >= 1_000.0 {
        return Ok(format_scaled_one_decimal(value / 1_000.0, 'K'));
    }
    if value.is_nan() {
        return Ok("NaN".to_string());
    }
    if value.is_infinite() {
        return Ok(if value.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        });
    }
    if value == 0.0 {
        return Ok("0".to_string());
    }
    if value.abs() < 1e-6 {
        return Ok(format!("{value:e}"));
    }
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_usage_with_breakdown() {
        let out = read_chat_context_usage(serde_json::json!({
            "contextPressure": { "projectedTokens": 500, "contextWindow": 1000 },
            "contextBreakdown": { "messageTokens": 200, "toolsTokens": 200, "systemTokens": 100 },
            "tokenUsage": { "uncachedInputTokens": 10, "cacheReadTokens": 30, "cacheWriteTokens": 10, "outputTokens": 25 }
        }))
        .unwrap();
        assert_eq!(out["used"], 500);
        assert_eq!(out["percent"], 50);
        assert_eq!(out["estimated"], true);
        assert_eq!(out["parts"].as_array().unwrap().len(), 3);
        assert_eq!(out["input"], 50);
        assert_eq!(out["cacheHitRate"], 60);
        assert_eq!(out["output"], 25);
    }

    #[test]
    fn formats_token_counts() {
        assert_eq!(format_context_tokens(1_500_000.0).unwrap(), "1.5M");
        assert_eq!(format_context_tokens(2_000.0).unwrap(), "2K");
        assert_eq!(format_context_tokens(42.0).unwrap(), "42");
    }
}
