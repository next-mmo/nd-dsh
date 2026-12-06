//! The Rust port of `src/shared/diff-risk.ts`.

#![forbid(unsafe_code)]

use crate::{js, utf16};

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn is_record(v: &serde_json::Value) -> bool {
    v.as_object().is_some_and(|o| {
        !(o.len() == 1
            && (o.contains_key("$undefined") || o.contains_key("$num") || o.contains_key("$utf16")))
    })
}

fn js_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => {
            "undefined".to_string()
        }
        serde_json::Value::Object(o) if o.len() == 1 && o.contains_key("$num") => {
            o["$num"].as_str().unwrap_or("NaN").to_string()
        }
        _ => "[object Object]".to_string(),
    }
}

/// Port of `parseGitNumstat` (`src/shared/diff-risk.ts:53`).
pub fn parse_git_numstat(output: String) -> Result<serde_json::Value, String> {
    let entries: Vec<&str> = if output.contains('\0') {
        output.split('\0').collect()
    } else {
        output
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .collect()
    };
    let mut changed_lines = 0_f64;
    let mut binary = false;
    for raw in entries {
        let line = js_trim(raw);
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('\t');
        let Some(added) = parts.next() else {
            continue;
        };
        let Some(removed) = parts.next() else {
            continue;
        };
        if added == "-" || removed == "-" {
            binary = true;
            continue;
        }
        let parse_num = |s: &str| -> Option<f64> {
            let t = js_trim(s);
            if t.is_empty() {
                return Some(0.0);
            }
            t.parse::<f64>().ok().filter(|n| n.is_finite())
        };
        if let (Some(a), Some(r)) = (parse_num(added), parse_num(removed)) {
            changed_lines += a.max(0.0) + r.max(0.0);
        }
    }
    Ok(serde_json::json!({
        "changedLines": js::number(changed_lines),
        "binary": binary,
    }))
}

/// Port of `validateDiffRiskSelfReview` (`src/shared/diff-risk.ts:79`).
pub fn validate_diff_risk_self_review(
    input: serde_json::Value,
) -> Result<Option<serde_json::Value>, String> {
    if !is_record(&input) {
        return Ok(None);
    }
    let record = &input;
    let Some(score) = record.get("score").and_then(js::as_number) else {
        return Ok(None);
    };
    if !score.is_finite() || score.fract() != 0.0 || !(1.0..=10.0).contains(&score) {
        return Ok(None);
    }
    let Some(serde_json::Value::Bool(requires_human_review)) = record.get("requiresHumanReview")
    else {
        return Ok(None);
    };
    let Some(reason_str) = record.get("reason").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    let reason = js_trim(reason_str);
    if reason.is_empty() {
        return Ok(None);
    }
    let factors: Option<Vec<String>> = record
        .get("factors")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|item| js_trim(&js_to_string(item)).to_string())
                .filter(|s| !s.is_empty())
                .take(20)
                .collect()
        });
    let units = utf16::units(reason);
    let reason_sliced = utf16::slice(&units, 0, 500);
    let mut out = serde_json::Map::new();
    out.insert("score".into(), js::number(score));
    out.insert(
        "requiresHumanReview".into(),
        serde_json::Value::Bool(*requires_human_review),
    );
    out.insert("reason".into(), serde_json::Value::String(reason_sliced));
    if let Some(f) = factors
        && !f.is_empty()
    {
        out.insert("factors".into(), serde_json::json!(f));
    }
    Ok(Some(serde_json::Value::Object(out)))
}

fn is_truthy(v: Option<&serde_json::Value>) -> bool {
    match v {
        None | Some(serde_json::Value::Null) => false,
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::String(s)) => !s.is_empty(),
        Some(serde_json::Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(serde_json::Value::Object(o))
            if js::is_undefined(&serde_json::Value::Object(o.clone())) =>
        {
            false
        }
        Some(serde_json::Value::Object(o)) if o.len() == 1 && o.contains_key("$num") => {
            !matches!(o["$num"].as_str(), Some("NaN" | "-0"))
        }
        Some(_) => true,
    }
}

/// Port of `canAutoProceedWithRisk` (`src/shared/diff-risk.ts:189`).
pub fn can_auto_proceed_with_risk(params: serde_json::Value) -> Result<bool, String> {
    if params.is_null() {
        return Err(
            "TypeError: Cannot destructure property 'risk' of 'params' as it is null.".to_string(),
        );
    }
    if js::is_undefined(&params) {
        return Err(
            "TypeError: Cannot destructure property 'risk' of 'params' as it is undefined."
                .to_string(),
        );
    }
    let obj = params.as_object();
    let verification_passed = is_truthy(obj.and_then(|o| o.get("verificationPassed")));
    let risk = obj
        .and_then(|o| o.get("risk"))
        .filter(|v| is_truthy(Some(v)));
    let current_fp = obj.and_then(|o| o.get("currentFingerprint"));
    if !verification_passed || risk.is_none() || !is_truthy(current_fp) {
        return Ok(false);
    }
    let Some(risk_obj) = risk.and_then(serde_json::Value::as_object) else {
        return Ok(false);
    };
    let score_gt_2 = risk_obj
        .get("score")
        .and_then(js::as_number)
        .is_some_and(|s| s > 2.0);
    if score_gt_2 || is_truthy(risk_obj.get("requiresHumanReview")) {
        return Ok(false);
    }
    if risk_obj.get("fingerprint") != current_fp {
        return Ok(false);
    }
    if let Some(vfp) = obj
        .and_then(|o| o.get("verificationFingerprint"))
        .filter(|v| !js::is_undefined(v))
        && Some(vfp) != current_fp
    {
        return Ok(false);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numstat_and_validates_review() {
        assert_eq!(
            parse_git_numstat("10\t2\ta.ts\n-\t-\tb.png\n".into()).unwrap(),
            serde_json::json!({ "changedLines": 12, "binary": true })
        );
        assert!(
            validate_diff_risk_self_review(
                serde_json::json!({"score": 0, "requiresHumanReview": false, "reason": "ok"})
            )
            .unwrap()
            .is_none()
        );
        let ok = validate_diff_risk_self_review(serde_json::json!({"score": 2, "requiresHumanReview": false, "reason": "small", "factors": ["a"]})).unwrap().unwrap();
        assert_eq!(ok["score"], 2);
    }

    #[test]
    fn checks_auto_proceed() {
        assert!(
            !can_auto_proceed_with_risk(serde_json::json!({
                "verificationPassed": true,
                "currentFingerprint": "abc",
                "risk": { "score": 3, "requiresHumanReview": false, "fingerprint": "abc" }
            }))
            .unwrap()
        );
        assert!(
            can_auto_proceed_with_risk(serde_json::json!({
                "verificationPassed": true,
                "currentFingerprint": "abc",
                "risk": { "score": 2, "requiresHumanReview": false, "fingerprint": "abc" }
            }))
            .unwrap()
        );
    }
}
