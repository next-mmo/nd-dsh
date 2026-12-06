//! The Rust port of `src/main/usage/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_SAFE_INT: i64 = 9_007_199_254_740_991;

fn integer(value: &Value) -> Option<i64> {
    let Value::Number(n) = value else {
        return None;
    };
    if let Some(i) = n.as_i64() {
        (0..=MAX_SAFE_INT).contains(&i).then_some(i)
    } else if let Some(u) = n.as_u64() {
        i64::try_from(u).ok().filter(|&i| i <= MAX_SAFE_INT)
    } else {
        n.as_f64()
            .filter(|f| f.is_finite() && f.fract() == 0.0 && *f >= 0.0 && *f <= MAX_SAFE_INT as f64)
            .map(|f| f as i64)
    }
}

fn record(value: &Value) -> Option<&Map<String, Value>> {
    let map = value.as_object()?;
    if crate::js::is_undefined(value)
        || (map.len() == 1
            && [
                "$num", "$utf16", "$bigint", "$date", "$bytes", "$buffer", "$map", "$set",
            ]
            .iter()
            .any(|k| map.contains_key(*k)))
    {
        return None;
    }
    Some(map)
}

fn text(value: &Value) -> Option<String> {
    let s = value.as_str()?;
    let trimmed = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn insert_opt_str(map: &mut Map<String, Value>, key: &str, val: Option<String>) {
    if let Some(v) = val {
        map.insert(key.into(), Value::String(v));
    }
}

fn insert_opt_i64(map: &mut Map<String, Value>, key: &str, val: Option<i64>) {
    if let Some(v) = val {
        map.insert(key.into(), json!(v));
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Mirrors UsageStepLine fields verbatim"
)]
fn build_step_line(
    session_id: String,
    seq: i64,
    time: i64,
    turn: Option<i64>,
    step: Option<i64>,
    provider: Option<String>,
    model: Option<String>,
    uncached: i64,
    cache_read: i64,
    cache_write: i64,
    output: i64,
) -> Value {
    let mut out = Map::new();
    out.insert("v".into(), json!(1));
    out.insert("kind".into(), json!("step"));
    out.insert("sessionId".into(), json!(session_id));
    out.insert("seq".into(), json!(seq));
    out.insert("time".into(), json!(time));
    insert_opt_i64(&mut out, "turn", turn);
    insert_opt_i64(&mut out, "step", step);
    insert_opt_str(&mut out, "provider", provider);
    insert_opt_str(&mut out, "model", model);
    out.insert("uncachedInputTokens".into(), json!(uncached));
    out.insert("cacheReadTokens".into(), json!(cache_read));
    out.insert("cacheWriteTokens".into(), json!(cache_write));
    out.insert("outputTokens".into(), json!(output));
    Value::Object(out)
}

fn parse_totals(value: Option<&Value>) -> Option<Value> {
    let src = record(value?)?;
    Some(json!({
        "steps": integer(src.get("steps")?)?,
        "uncachedInputTokens": integer(src.get("uncachedInputTokens")?)?,
        "cacheReadTokens": integer(src.get("cacheReadTokens")?)?,
        "cacheWriteTokens": integer(src.get("cacheWriteTokens")?)?,
        "outputTokens": integer(src.get("outputTokens")?)?,
    }))
}

/// Port of `usageStepLine` (`src/main/usage/usage-ledger.ts:107`).
pub fn usage_step_line(
    session_id: String,
    event: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if event.is_null() || crate::js::is_undefined(&event) {
        return Err("Cannot read properties of null (reading 'type')".into());
    }
    if session_id.is_empty() {
        return Ok(crate::js::undefined());
    }
    let Some(ev) = event.as_object() else {
        return Ok(crate::js::undefined());
    };
    if ev.get("type").and_then(Value::as_str) != Some("assistant/message") {
        return Ok(crate::js::undefined());
    }
    let (Some(seq), Some(data)) = (
        ev.get("seq").and_then(integer),
        ev.get("data").and_then(record),
    ) else {
        return Ok(crate::js::undefined());
    };
    let Some(usage) = data.get("usage").and_then(record) else {
        return Ok(crate::js::undefined());
    };
    let (Some(uncached), Some(output)) = (
        usage.get("inputTokens").and_then(integer),
        usage.get("outputTokens").and_then(integer),
    ) else {
        return Ok(crate::js::undefined());
    };
    let source = data
        .get("message")
        .and_then(record)
        .and_then(|m| m.get("source"))
        .and_then(record);
    Ok(build_step_line(
        session_id,
        seq,
        ev.get("time").and_then(integer).unwrap_or_else(now_ms),
        data.get("turn").and_then(integer),
        data.get("step").and_then(integer),
        source.and_then(|s| s.get("provider")).and_then(text),
        source.and_then(|s| s.get("model")).and_then(text),
        uncached,
        usage.get("cacheReadTokens").and_then(integer).unwrap_or(0),
        usage.get("cacheWriteTokens").and_then(integer).unwrap_or(0),
        output,
    ))
}

/// Port of `parseLedgerLine` (`src/main/usage/usage-ledger.ts:153`).
pub fn parse_ledger_line(raw: String) -> Result<serde_json::Value, String> {
    let Ok(parsed) = serde_json::from_str::<Value>(&raw) else {
        return Ok(crate::js::undefined());
    };
    let Some(line) = record(&parsed) else {
        return Ok(crate::js::undefined());
    };
    if line.get("v").and_then(integer) != Some(1) {
        return Ok(crate::js::undefined());
    }
    let Some(session_id) = line.get("sessionId").and_then(text) else {
        return Ok(crate::js::undefined());
    };
    match line.get("kind").and_then(Value::as_str) {
        Some("session") => {
            let (Some(totals), Some(high_seq), Some(first_at), Some(last_at)) = (
                parse_totals(line.get("totals")),
                line.get("highSeq").and_then(integer),
                line.get("firstAt").and_then(integer),
                line.get("lastAt").and_then(integer),
            ) else {
                return Ok(crate::js::undefined());
            };
            let mut models = Vec::new();
            if let Some(arr) = line.get("models").and_then(Value::as_array) {
                for entry in arr {
                    let Some(row) = record(entry) else { continue };
                    let Some(row_totals) = parse_totals(row.get("totals")) else {
                        continue;
                    };
                    let mut m = Map::new();
                    insert_opt_str(&mut m, "provider", row.get("provider").and_then(text));
                    insert_opt_str(&mut m, "model", row.get("model").and_then(text));
                    m.insert("totals".into(), row_totals);
                    models.push(Value::Object(m));
                }
            }
            Ok(json!({
                "v": 1,
                "kind": "session",
                "sessionId": session_id,
                "highSeq": high_seq,
                "firstAt": first_at,
                "lastAt": last_at,
                "totals": totals,
                "models": models,
            }))
        }
        Some("step") => {
            let (
                Some(seq),
                Some(time),
                Some(uncached),
                Some(cache_read),
                Some(cache_write),
                Some(output),
            ) = (
                line.get("seq").and_then(integer),
                line.get("time").and_then(integer),
                line.get("uncachedInputTokens").and_then(integer),
                line.get("cacheReadTokens").and_then(integer),
                line.get("cacheWriteTokens").and_then(integer),
                line.get("outputTokens").and_then(integer),
            )
            else {
                return Ok(crate::js::undefined());
            };
            Ok(build_step_line(
                session_id,
                seq,
                time,
                line.get("turn").and_then(integer),
                line.get("step").and_then(integer),
                line.get("provider").and_then(text),
                line.get("model").and_then(text),
                uncached,
                cache_read,
                cache_write,
                output,
            ))
        }
        _ => Ok(crate::js::undefined()),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_ledger_line, usage_step_line};
    use serde_json::{Value, json};

    #[test]
    fn parses_step_event_and_drops_invalid() {
        let ev = json!({
            "type": "assistant/message",
            "seq": 4,
            "time": 1004,
            "data": {
                "turn": 1,
                "step": 4,
                "message": { "source": { "provider": "deepseek-official", "model": "deepseek-v4-flash" } },
                "usage": { "inputTokens": 120, "outputTokens": 40, "cacheReadTokens": 900, "cacheWriteTokens": 30 }
            }
        });
        let row = usage_step_line("session-1".into(), ev).unwrap();
        assert_eq!(row["uncachedInputTokens"], 120);
        assert_eq!(row["cacheReadTokens"], 900);
        assert!(crate::js::is_undefined(
            &usage_step_line("".into(), json!({"type": "assistant/message"})).unwrap()
        ));
        assert!(usage_step_line("s".into(), Value::Null).is_err());
    }

    #[test]
    fn parses_session_and_step_ledger_lines() {
        let s = r#"{"v":1,"kind":"session","sessionId":"s1","highSeq":9,"firstAt":1,"lastAt":2,"totals":{"steps":1,"uncachedInputTokens":2,"cacheReadTokens":3,"cacheWriteTokens":4,"outputTokens":5},"models":[{"provider":"p","totals":{"steps":1,"uncachedInputTokens":2,"cacheReadTokens":3,"cacheWriteTokens":4,"outputTokens":5}}]}"#;
        let parsed = parse_ledger_line(s.into()).unwrap();
        assert_eq!(parsed["kind"], "session");
        assert_eq!(parsed["models"].as_array().unwrap().len(), 1);
        assert!(crate::js::is_undefined(
            &parse_ledger_line("not json".into()).unwrap()
        ));
    }
}
