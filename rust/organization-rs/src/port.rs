//! The Rust port of `src/main/organization/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Datelike, TimeZone, Timelike};
use chrono_tz::Tz;
use regress::Regex;
use serde_json::{Map, Value, json};

const MINUTE_MS: i64 = 60_000;
const MAX_SCAN_MINUTES: usize = 366 * 24 * 60;
const DEFAULT_STALL_TIMEOUT_MS: f64 = 10.0 * 60.0 * 1_000.0;
const MAX_WORK_SCOPES: usize = 32;
const MAX_TITLE: usize = 200;

fn compile_re(pattern: &str, flags: &str) -> Regex {
    // INFALLIBLE: static regex pattern validated at compile/test time.
    Regex::with_flags(pattern, flags).expect("valid static regex")
}

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn is_undefined_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

fn is_null_or_undefined(v: &Value) -> bool {
    matches!(v, Value::Null) || is_undefined_marker(v)
}

fn js_json_stringify(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                if !f.is_finite() {
                    "null".to_string()
                } else if f == 0.0 {
                    "0".to_string()
                } else if f.fract() == 0.0 && f.abs() < 9_223_372_036_854_775_808.0 {
                    (f as i64).to_string()
                } else {
                    serde_json::to_string(&f).unwrap_or_else(|_| "null".to_string())
                }
            } else {
                "null".to_string()
            }
        }
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string()),
        Value::Array(arr) => {
            let mut out = String::from("[");
            for (idx, item) in arr.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                if is_undefined_marker(item) {
                    out.push_str("null");
                } else {
                    out.push_str(&js_json_stringify(item));
                }
            }
            out.push(']');
            out
        }
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(Value::String(num)) = map.get("$num") {
                    return if num == "-0" {
                        "0".to_string()
                    } else {
                        "null".to_string()
                    };
                }
                if map.contains_key("$undefined") {
                    return "null".to_string();
                }
            }
            let mut out = String::from("{");
            let mut first = true;
            for (k, val) in map {
                if is_undefined_marker(val) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_string()));
                out.push(':');
                out.push_str(&js_json_stringify(val));
            }
            out.push('}');
            out
        }
    }
}

fn js_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(map) if map.len() == 1 => match map.get("$num").and_then(Value::as_str) {
            Some("NaN") => Some(f64::NAN),
            Some("Infinity") => Some(f64::INFINITY),
            Some("-Infinity") => Some(f64::NEG_INFINITY),
            Some("-0") => Some(-0.0),
            _ => None,
        },
        _ => None,
    }
}

fn is_js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(map) => {
            if map.len() == 1 {
                if map.contains_key("$undefined") {
                    return false;
                }
                if let Some(Value::String(num)) = map.get("$num") {
                    return num != "NaN" && num != "-0";
                }
            }
            true
        }
    }
}

// ---- approval-policy.ts -------------------------------------------------------------------------

static DESTRUCTIVE_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(terraform\s+destroy|drop\s+(?:database|schema|table)|truncate\s+table|delete\s+from|rm\s+-rf|kubectl\s+delete|destroy\s+(?:prod|production)|delete\s+(?:prod|production))\b",
        "",
    )
});
static PROD_DEPLOY_1_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:prod|production)\b[\s\S]{0,80}\b(?:deploy|release|publish|push|apply)\b",
        "",
    )
});
static PROD_DEPLOY_2_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:deploy|release)\b[\s\S]{0,80}\b(?:prod|production)\b",
        "",
    )
});
static MONEY_SPEND_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:purchase|buy|payment|charge\s+(?:card|customer)|spend\s+money|paid\s+action|billing\s+purchase)\b",
        "",
    )
});
static EXTERNAL_PUBLISH_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:git\s+push|gh\s+pr\s+create|publish\s+(?:post|message|article|package)|send\s+(?:email|message)|post\s+externally|external\s+publish)\b",
        "",
    )
});

/// Port of `classifyRuntimeApproval` (`src/main/organization/approval-policy.ts:13`).
pub fn classify_runtime_approval(
    tool_name: Option<String>,
    reason: Option<String>,
) -> Result<String, String> {
    let text = format!(
        "{} {}",
        tool_name.as_deref().unwrap_or(""),
        reason.as_deref().unwrap_or("")
    )
    .to_lowercase();

    if DESTRUCTIVE_RE.find(&text).is_some() {
        return Ok("data.destructive".to_string());
    }
    if PROD_DEPLOY_1_RE.find(&text).is_some() || PROD_DEPLOY_2_RE.find(&text).is_some() {
        return Ok("production.deploy".to_string());
    }
    if MONEY_SPEND_RE.find(&text).is_some() {
        return Ok("money.spend".to_string());
    }
    if EXTERNAL_PUBLISH_RE.find(&text).is_some() {
        return Ok("external.publish".to_string());
    }
    Ok("runtime.escalation".to_string())
}

// ---- cron.ts ------------------------------------------------------------------------------------

struct CronField {
    values: HashSet<u32>,
    wildcard: bool,
}

static WS_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| compile_re(r"\s+", ""));

fn js_str_to_number(s: &str) -> f64 {
    let trimmed = js_trim(s);
    if trimmed.is_empty() {
        return 0.0;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

fn parse_cron_int(value: &str, min: u32, max: u32) -> Result<u32, String> {
    let parsed = js_str_to_number(value);
    if !parsed.is_finite()
        || parsed.fract() != 0.0
        || parsed < f64::from(min)
        || parsed > f64::from(max)
    {
        return Err(format!(
            "Cron value {value} must be between {min} and {max}"
        ));
    }
    Ok(parsed as u32)
}

fn parse_cron_field(input: &str, min: u32, max: u32) -> Result<CronField, String> {
    let mut values = HashSet::new();
    let wildcard = input == "*";
    for part in input.split(',') {
        let mut slash_iter = part.split('/');
        let base = slash_iter.next().unwrap_or("");
        let step_raw = slash_iter.next();
        let step = match step_raw {
            None => 1,
            Some(s) => parse_cron_int(s, 1, max - min + 1)?,
        };
        if base == "*" {
            let mut v = min;
            while v <= max {
                values.insert(v);
                v += step;
            }
            continue;
        }
        let mut dash_iter = base.split('-');
        let start_raw = dash_iter.next().unwrap_or("");
        let end_raw = dash_iter.next();
        let start = parse_cron_int(start_raw, min, max)?;
        let end = match end_raw {
            None => start,
            Some(e) => parse_cron_int(e, min, max)?,
        };
        if end < start {
            return Err(format!("Invalid cron range: {part}"));
        }
        let mut v = start;
        while v <= end {
            values.insert(v);
            v += step;
        }
    }
    if values.is_empty() {
        return Err(format!("Invalid cron field: {input}"));
    }
    Ok(CronField { values, wildcard })
}

fn split_cron_fields(expression: &str) -> Vec<&str> {
    let trimmed = js_trim(expression);
    let mut fields = Vec::new();
    let mut last = 0usize;
    for m in WS_SPLIT_RE.find_iter(trimmed) {
        let r = m.range();
        fields.push(&trimmed[last..r.start]);
        last = r.end;
    }
    fields.push(&trimmed[last..]);
    fields
}

/// Port of `nextCronAt` (`src/main/organization/cron.ts:6`).
pub fn next_cron_at(
    expression: String,
    timezone: Option<String>,
    from_ms: f64,
) -> Result<f64, String> {
    let fields = split_cron_fields(&expression);
    if fields.len() != 5 {
        return Err(
            "Cron must contain 5 fields: minute hour day-of-month month day-of-week".to_string(),
        );
    }
    let limits = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 6)];
    let minute = parse_cron_field(fields[0], limits[0].0, limits[0].1)?;
    let hour = parse_cron_field(fields[1], limits[1].0, limits[1].1)?;
    let dom = parse_cron_field(fields[2], limits[2].0, limits[2].1)?;
    let month = parse_cron_field(fields[3], limits[3].0, limits[3].1)?;
    let dow = parse_cron_field(fields[4], limits[4].0, limits[4].1)?;

    let zone = timezone
        .as_deref()
        .map(js_trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("UTC");
    let tz = Tz::from_str(zone).map_err(|_| format!("Invalid timezone: {zone}"))?;

    if !from_ms.is_finite() {
        return Err("RangeError: Invalid time value".to_string());
    }
    let mut candidate = ((from_ms / (MINUTE_MS as f64)).floor() as i64)
        .saturating_mul(MINUTE_MS)
        .saturating_add(MINUTE_MS);

    for _ in 0..MAX_SCAN_MINUTES {
        let dt = tz
            .timestamp_millis_opt(candidate)
            .single()
            .ok_or_else(|| "RangeError: Invalid time value".to_string())?;
        let m = dt.minute();
        let h = dt.hour();
        let d = dt.day();
        let mo = dt.month();
        let w = dt.weekday().num_days_from_sunday();
        let dom_match = dom.values.contains(&d);
        let dow_match = dow.values.contains(&w);
        let day_match = if dom.wildcard || dow.wildcard {
            dom_match && dow_match
        } else {
            dom_match || dow_match
        };
        if minute.values.contains(&m)
            && hour.values.contains(&h)
            && month.values.contains(&mo)
            && day_match
        {
            return Ok(candidate as f64);
        }
        candidate = candidate.saturating_add(MINUTE_MS);
    }
    Err("Cron expression has no occurrence within the next 366 days".to_string())
}

/// Port of `validateCron` (`src/main/organization/cron.ts:31`).
pub fn validate_cron(expression: String, timezone: Option<String>) -> Result<(), String> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    let _ = next_cron_at(expression, timezone, now_ms)?;
    Ok(())
}

// ---- decision-support-contract.ts ---------------------------------------------------------------

/// Port of `reviewAssistState` (`src/main/organization/decision-support-contract.ts:110`).
pub fn review_assist_state(input: Value) -> Result<Value, String> {
    let Some(obj) = input.as_object() else {
        return Err("TypeError: Cannot read properties of null (reading 'company')".to_string());
    };
    let task_val = obj.get("task");
    let Some(task) = task_val.and_then(Value::as_object) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'id')".to_string());
    };
    let work_scopes = task
        .get("workScopes")
        .filter(|v| !is_null_or_undefined(v))
        .cloned()
        .unwrap_or_else(|| json!([]));
    let worker_summary = task
        .get("resultSummary")
        .filter(|v| !is_null_or_undefined(v))
        .cloned()
        .unwrap_or_else(|| json!(""));
    let company = obj
        .get("company")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));
    let project = obj
        .get("project")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));
    let id = task
        .get("id")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));
    let title = task
        .get("title")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));
    let description = task
        .get("description")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));
    let acceptance_criteria = task
        .get("acceptanceCriteria")
        .cloned()
        .unwrap_or_else(|| json!({"$undefined": true}));

    Ok(json!({
        "company": company,
        "project": project,
        "task": {
            "id": id,
            "title": title,
            "description": description,
            "acceptanceCriteria": acceptance_criteria,
            "workScopes": work_scopes,
            "workerSummary": worker_summary,
        }
    }))
}

fn clamp01(value: f64) -> f64 {
    let clamped = value.clamp(0.0, 1.0);
    if clamped == 0.0 { 0.0 } else { clamped }
}

fn format_fixed3(value: f64) -> String {
    let normalized = if value == 0.0 { 0.0 } else { value };
    format!("{normalized:.3}")
}

/// Port of `answerConfidence` (`src/main/organization/decision-support-contract.ts:125`).
pub fn answer_confidence(answer: Value) -> Result<f64, String> {
    if is_null_or_undefined(&answer) {
        return Err("TypeError: Cannot read properties of null (reading 'confidence')".to_string());
    }
    let Some(obj) = answer.as_object() else {
        return Ok(0.0);
    };
    if let Some(conf) = obj.get("confidence").and_then(js_f64)
        && conf.is_finite()
    {
        return Ok(clamp01(conf));
    }
    if obj.get("type").and_then(Value::as_str) == Some("noul") {
        let noul = obj.get("noul").and_then(js_f64).unwrap_or(f64::NAN);
        let max_val = if noul.is_nan() {
            f64::NAN
        } else {
            noul.max(1.0 - noul)
        };
        return Ok(if max_val.is_nan() {
            f64::NAN
        } else {
            clamp01(max_val)
        });
    }
    if let Some(probs) = obj.get("probabilities").and_then(Value::as_object) {
        let mut best: Option<f64> = None;
        for val in probs.values() {
            if let Some(x) = js_f64(val)
                && x.is_finite()
            {
                best = Some(best.map_or(x, |cur| cur.max(x)));
            }
        }
        if let Some(max_p) = best {
            return Ok(clamp01(max_p));
        }
    }
    Ok(0.0)
}

/// Port of `formatDecisionSupportForReviewer` (`src/main/organization/decision-support-contract.ts:135`).
pub fn format_decision_support_for_reviewer(receipt: Option<Value>) -> Result<String, String> {
    let Some(receipt_val) = receipt else {
        return Ok(String::new());
    };
    if !is_js_truthy(&receipt_val) {
        return Ok(String::new());
    }
    let Some(obj) = receipt_val.as_object() else {
        return Ok(String::new());
    };
    if obj.get("mode").and_then(Value::as_str) != Some("assist") {
        return Ok(String::new());
    }
    let Some(selected_provider) = obj.get("selectedProvider").filter(|v| is_js_truthy(v)) else {
        return Ok(String::new());
    };
    let selected_result = obj
        .get("attempts")
        .and_then(Value::as_array)
        .and_then(|attempts| {
            attempts.iter().find(|attempt| {
                attempt
                    .as_object()
                    .and_then(|a| a.get("provider"))
                    .is_some_and(|p| p == selected_provider)
            })
        })
        .and_then(Value::as_object)
        .and_then(|a| a.get("result"))
        .filter(|v| is_js_truthy(v));
    let Some(selected) = selected_result.and_then(Value::as_object) else {
        return Ok(String::new());
    };

    let mut lines = Vec::new();
    if let Some(answers) = selected.get("answers").and_then(Value::as_object) {
        for (key, answer) in answers {
            let conf = answer_confidence(answer.clone())?;
            let conf_str = format_fixed3(conf);
            let ans_type = answer
                .as_object()
                .and_then(|a| a.get("type"))
                .and_then(Value::as_str);
            if ans_type == Some("choice") {
                let choice = answer
                    .as_object()
                    .and_then(|a| a.get("choice"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                lines.push(format!("- {key}: {choice} (confidence {conf_str})"));
            } else if ans_type == Some("score") {
                let score = answer
                    .as_object()
                    .and_then(|a| a.get("score"))
                    .and_then(js_f64)
                    .unwrap_or(f64::NAN);
                lines.push(format!(
                    "- {key}: {} (confidence {conf_str})",
                    format_fixed3(score)
                ));
            } else {
                let noul = answer
                    .as_object()
                    .and_then(|a| a.get("noul"))
                    .and_then(js_f64)
                    .unwrap_or(f64::NAN);
                lines.push(format!(
                    "- {key}: P(true)={} (confidence {conf_str})",
                    format_fixed3(noul)
                ));
            }
        }
    }

    let provider = selected
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or("");
    let model = selected.get("model").and_then(Value::as_str).unwrap_or("");
    let min_conf = selected
        .get("minimumConfidence")
        .and_then(js_f64)
        .unwrap_or(f64::NAN);

    Ok(format!(
        "\nNon-authoritative System One review-assist signals:\n{}\nProvider: {provider}/{model}; minimum confidence {}.\nUse these only to choose where to inspect more deeply. They cannot establish PASS, override machine verification, waive policy, or replace your independent workspace review.\n",
        lines.join("\n"),
        format_fixed3(min_conf),
    ))
}

/// Port of `formatDecisionSupportReceipt` (`src/main/organization/decision-support-contract.ts:147`).
pub fn format_decision_support_receipt(receipt: Option<Value>) -> Result<String, String> {
    let Some(val) = receipt else {
        return Ok(String::new());
    };
    if !is_js_truthy(&val) {
        return Ok(String::new());
    }
    let serialized = js_json_stringify(&val);
    Ok(format!(
        "\n<nd-dsh-decision-support>{serialized}</nd-dsh-decision-support>"
    ))
}

// ---- defaults.ts --------------------------------------------------------------------------------

/// Port of `defaultPolicies` (`src/main/organization/defaults.ts:24`).
pub fn default_policies(company_id: String) -> Result<Vec<Value>, String> {
    const ROWS: &[(&str, &str, &str)] = &[
        (
            "internal.plan",
            "allow",
            "AI managers may create plans, goals, milestones, and internal tasks.",
        ),
        (
            "task.execute",
            "allow",
            "AI workers may execute internal project tasks using the configured workspace policy.",
        ),
        (
            "task.review",
            "allow",
            "Independent reviewers may inspect and validate completed work.",
        ),
        (
            "source.read",
            "allow",
            "Bounded workspace reads and searches are allowed for internal task execution.",
        ),
        (
            "git.status",
            "allow",
            "Read-only Git status inspection is allowed for internal task execution.",
        ),
        (
            "surface.open",
            "allow",
            "Opening an internal workspace surface is allowed.",
        ),
        (
            "browser.read",
            "allow",
            "Agents may inspect already-approved browser pages and tabs.",
        ),
        (
            "browser.navigate",
            "allow",
            "Agents may navigate approved browser targets unless a more specific policy applies.",
        ),
        (
            "browser.interact",
            "allow",
            "Ordinary browser interactions are allowed; the normalized action classifier upgrades consequential operations before execution.",
        ),
        (
            "browser.history",
            "ask",
            "Browser history access is sensitive and requires governed approval by default.",
        ),
        (
            "browser.extension.manage",
            "ask",
            "Installing, enabling, disabling, or removing browser extensions requires approval.",
        ),
        (
            "credential.use",
            "ask",
            "Using a saved browser credential requires human approval by default.",
        ),
        (
            "file.download",
            "ask",
            "Browser downloads require governed approval by default.",
        ),
        (
            "file.upload",
            "ask",
            "Uploading local files through a browser requires governed approval by default.",
        ),
        (
            "workflow.complete",
            "allow",
            "A task may report completion only through the normal machine-verification gate.",
        ),
        (
            "source.write",
            "ask",
            "Source mutations stay on the governed execution path.",
        ),
        (
            "shell.execute",
            "ask",
            "Shell execution stays on the governed execution path.",
        ),
        (
            "git.commit",
            "ask",
            "Git commits stay on the governed execution path.",
        ),
        (
            "git.push",
            "ask",
            "Remote Git mutation requires governed approval.",
        ),
        (
            "runtime.retry",
            "ask",
            "Retries that change execution state remain governed.",
        ),
        (
            "runtime.escalation",
            "ask",
            "Escalating to the full model tier remains governed.",
        ),
        (
            "external.publish",
            "ask",
            "Publishing content or messages outside the company requires human approval.",
        ),
        (
            "production.deploy",
            "ask",
            "Production deployment requires human approval unless explicitly changed.",
        ),
        (
            "money.spend",
            "ask",
            "Purchases and paid actions require human approval unless explicitly changed.",
        ),
        (
            "data.destructive",
            "deny",
            "Destructive production data operations are denied by default.",
        ),
    ];
    Ok(ROWS
        .iter()
        .map(|(action, effect, description)| {
            json!({
                "id": format!("{company_id}:policy:{action}"),
                "companyId": company_id,
                "action": action,
                "effect": effect,
                "description": description,
            })
        })
        .collect())
}

/// Port of `defaultWorkflow` (`src/main/organization/defaults.ts:61`).
pub fn default_workflow(company_id: String) -> Result<Value, String> {
    Ok(json!({
        "id": format!("{company_id}:workflow:delivery"),
        "companyId": company_id,
        "scope": "company",
        "name": "Plan → Execute → Review",
        "steps": [
            { "id": "plan", "name": "AI PM plans work", "kind": "plan", "requiredRole": "Product Manager" },
            { "id": "execute", "name": "Assigned worker executes", "kind": "execute", "requiredRole": "Software Engineer" },
            { "id": "review", "name": "Independent reviewer validates", "kind": "review", "requiredRole": "Reviewer" },
        ],
    }))
}

// ---- execution-reliability.ts -------------------------------------------------------------------

static NON_RETRYABLE_AUTH_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"auth|unauthori[sz]ed|forbidden|permission|policy|approval|invalid api key|missing api key|configuration|config error",
        "",
    )
});
static NON_RETRYABLE_WS_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"merge conflict|integration conflict|uncommitted human|workspace.*dirty|not a git|worktree path already exists|verification failed|test command failed",
        "",
    )
});
static RETRYABLE_FAILURE_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b429\b|too many requests|\b5\d\d\b|gateway-unreachable|unreachable|connection|econn|socket|network|timeout|timed out|rate.?limit|quota|temporar|overload|empty stream|aborted stream|runtime exited|app-server exited|provider",
        "",
    )
});

/// Port of `isRetryableExecutionFailure` (`src/main/organization/execution-reliability.ts:9`).
pub fn is_retryable_execution_failure(message: String) -> Result<bool, String> {
    let text = message.to_lowercase();
    if NON_RETRYABLE_AUTH_RE.find(&text).is_some() || NON_RETRYABLE_WS_RE.find(&text).is_some() {
        return Ok(false);
    }
    Ok(RETRYABLE_FAILURE_RE.find(&text).is_some())
}

fn js_value_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_str_to_number(s),
        Value::Array(arr) => {
            if arr.is_empty() {
                0.0
            } else if arr.len() == 1 {
                js_value_to_number(&arr[0])
            } else {
                f64::NAN
            }
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some(n) = js_f64(v)
            {
                return n;
            }
            f64::NAN
        }
    }
}

/// Port of `stallTimeoutMs` (`src/main/organization/execution-reliability.ts:16`).
pub fn stall_timeout_ms(environment: Option<Value>) -> Result<f64, String> {
    let effective = match environment {
        None => std::env::var("ND_DSH_STALL_TIMEOUT_MS")
            .ok()
            .map(Value::String)
            .unwrap_or_else(|| json!({"$undefined": true})),
        Some(ref v) if is_undefined_marker(v) => std::env::var("ND_DSH_STALL_TIMEOUT_MS")
            .ok()
            .map(Value::String)
            .unwrap_or_else(|| json!({"$undefined": true})),
        Some(v) => v,
    };
    let parsed = if is_js_truthy(&effective) {
        js_value_to_number(&effective)
    } else {
        f64::NAN
    };
    if !parsed.is_finite() {
        return Ok(DEFAULT_STALL_TIMEOUT_MS);
    }
    Ok(parsed.clamp(60_000.0, 60.0 * 60.0 * 1_000.0))
}

/// Port of `retryBackoffMs` (`src/main/organization/execution-reliability.ts:22`).
pub fn retry_backoff_ms(attempt: f64) -> Result<f64, String> {
    if attempt.is_nan() {
        return Ok(f64::NAN);
    }
    Ok((attempt * 1_000.0).clamp(750.0, 5_000.0))
}

// ---- plan-normalizer.ts -------------------------------------------------------------------------

#[derive(Clone)]
struct PlannedTask {
    title: String,
    description: String,
    priority: Option<String>,
    acceptance_criteria: Vec<String>,
    depends_on: Vec<String>,
    role: Option<String>,
    work_scopes: Vec<String>,
    evidence_kind: Option<String>,
    artifact_paths: Vec<String>,
}

impl PlannedTask {
    fn into_json(self) -> Value {
        let mut obj = Map::new();
        obj.insert("title".to_string(), Value::String(self.title));
        obj.insert("description".to_string(), Value::String(self.description));
        if let Some(p) = self.priority {
            obj.insert("priority".to_string(), Value::String(p));
        }
        if !self.acceptance_criteria.is_empty() {
            obj.insert(
                "acceptanceCriteria".to_string(),
                Value::Array(
                    self.acceptance_criteria
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        if !self.depends_on.is_empty() {
            obj.insert(
                "dependsOn".to_string(),
                Value::Array(self.depends_on.into_iter().map(Value::String).collect()),
            );
        }
        if let Some(r) = self.role {
            obj.insert("role".to_string(), Value::String(r));
        }
        if !self.work_scopes.is_empty() {
            obj.insert(
                "workScopes".to_string(),
                Value::Array(self.work_scopes.into_iter().map(Value::String).collect()),
            );
        }
        if let Some(kind) = self.evidence_kind {
            obj.insert("evidenceKind".to_string(), Value::String(kind));
        }
        if !self.artifact_paths.is_empty() {
            obj.insert(
                "artifactPaths".to_string(),
                Value::Array(self.artifact_paths.into_iter().map(Value::String).collect()),
            );
        }
        Value::Object(obj)
    }
}

static TASK_NUM_RE: LazyLock<Regex> =
    LazyLock::new(|| compile_re(r"^(?:task\s*#?|t|#)?\s*(\d+)$", "i"));

fn utf16_slice(s: &str, max_units: usize) -> String {
    let mut out = String::new();
    let mut units = 0usize;
    for ch in s.chars() {
        let len = ch.len_utf16();
        if units + len > max_units {
            break;
        }
        out.push(ch);
        units += len;
    }
    out
}

fn title_key(value: &str) -> String {
    let lower = value.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    let mut in_sep = false;
    for ch in lower.chars() {
        if ch.is_alphanumeric() {
            in_sep = false;
            out.push(ch);
        } else if !in_sep {
            in_sep = true;
            out.push(' ');
        }
    }
    js_trim(&out).to_string()
}

fn opt_text(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .map(js_trim)
        .unwrap_or("")
        .to_string()
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    let Some(arr) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(Value::as_str)
        .map(|s| js_trim(s).to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn canonical_json(value: &Value, depth: usize) -> Result<Value, String> {
    if depth > 128 {
        return Err(
            "Invalid ND-DSH project plan: task signature exceeds the nesting limit".to_string(),
        );
    }
    match value {
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(canonical_json(item, depth + 1)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), canonical_json(&map[key], depth + 1)?);
            }
            Ok(Value::Object(sorted))
        }
        other => Ok(other.clone()),
    }
}

fn recover_repeated_plan_tasks(
    input: Value,
    adjustments: &mut Vec<String>,
) -> Result<Value, String> {
    let Some(mut root) = input.as_object().cloned() else {
        return Ok(input);
    };
    let Some(milestones) = root.get("milestones").and_then(Value::as_array).cloned() else {
        return Ok(Value::Object(root));
    };

    struct Loc {
        owner: usize,
        counts: HashMap<usize, usize>,
    }
    let mut locations: HashMap<String, Loc> = HashMap::new();
    let signature = |task: &Value| -> Result<Option<String>, String> {
        if !task.is_object() {
            return Ok(None);
        }
        let canon = canonical_json(task, 0)?;
        let s = js_json_stringify(&canon);
        Ok(Some(s))
    };

    for (idx, milestone) in milestones.iter().enumerate() {
        let Some(tasks) = milestone
            .as_object()
            .and_then(|m| m.get("tasks"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for task in tasks {
            let Some(key) = signature(task)? else {
                continue;
            };
            let loc = locations.entry(key).or_insert_with(|| Loc {
                owner: idx,
                counts: HashMap::new(),
            });
            loc.owner = idx;
            *loc.counts.entry(idx).or_insert(0) += 1;
        }
    }

    let duplicates: HashMap<String, usize> = locations
        .into_iter()
        .filter(|(_, loc)| loc.counts.len() > 1 && loc.counts.values().all(|&c| c == 1))
        .map(|(k, loc)| (k, loc.owner))
        .collect();
    if duplicates.is_empty() {
        return Ok(Value::Object(root));
    }

    let has_numeric_dep = milestones.iter().any(|m| {
        m.as_object()
            .and_then(|o| o.get("tasks"))
            .and_then(Value::as_array)
            .is_some_and(|tasks| {
                tasks.iter().any(|t| {
                    t.as_object()
                        .and_then(|to| to.get("dependsOn"))
                        .and_then(Value::as_array)
                        .is_some_and(|deps| {
                            deps.iter().any(|dep| {
                                dep.is_number()
                                    || dep
                                        .as_str()
                                        .is_some_and(|s| TASK_NUM_RE.find(js_trim(s)).is_some())
                            })
                        })
                })
            })
    });
    if has_numeric_dep {
        return Err("Invalid ND-DSH project plan: repeated task lists contain numeric dependencies; use exact task titles so duplicate recovery cannot change their targets".to_string());
    }

    let mut removed = 0usize;
    let mut new_milestones = Vec::with_capacity(milestones.len());
    for (idx, milestone) in milestones.into_iter().enumerate() {
        let Some(mut m_obj) = milestone.as_object().cloned() else {
            new_milestones.push(milestone);
            continue;
        };
        if let Some(Value::Array(tasks)) = m_obj.get("tasks").cloned() {
            let mut remaining = Vec::with_capacity(tasks.len());
            for task in tasks {
                let sig = signature(&task)?;
                if let Some(owner) = sig.as_deref().and_then(|k| duplicates.get(k))
                    && *owner != idx
                {
                    removed += 1;
                    continue;
                }
                remaining.push(task);
            }
            m_obj.insert("tasks".to_string(), Value::Array(remaining));
        }
        new_milestones.push(Value::Object(m_obj));
    }
    adjustments.push(format!(
        "Recovered {removed} identical task(s) repeated across milestone lists; retained their final milestone ownership."
    ));
    root.insert("milestones".to_string(), Value::Array(new_milestones));
    Ok(Value::Object(root))
}

fn normalize_task(
    input: Option<&Map<String, Value>>,
    title: String,
    adjustments: &mut Vec<String>,
) -> PlannedTask {
    let desc = opt_text(input.and_then(|m| m.get("description")));
    let description = if desc.is_empty() { title.clone() } else { desc };
    let priority = input
        .and_then(|m| m.get("priority"))
        .and_then(Value::as_str)
        .map(|s| s.to_lowercase())
        .filter(|s| matches!(s.as_str(), "low" | "medium" | "high" | "critical"));
    let acceptance_criteria = string_list(input.and_then(|m| m.get("acceptanceCriteria")));
    let depends_on = input
        .and_then(|m| m.get("dependsOn"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| {
                    if let Some(n) = js_f64(v) {
                        Some(n.to_string())
                    } else {
                        v.as_str().map(str::to_string)
                    }
                })
                .filter(|s| !js_trim(s).is_empty())
                .collect()
        })
        .unwrap_or_default();
    let role_text = opt_text(input.and_then(|m| m.get("role")));
    let role = if role_text.is_empty() {
        None
    } else {
        Some(role_text)
    };
    let valid_scopes: Vec<String> = string_list(input.and_then(|m| m.get("workScopes")))
        .into_iter()
        .filter(|s| s.encode_utf16().count() <= 512 && !s.bytes().any(|b| b < 0x20))
        .collect();
    if valid_scopes.len() > MAX_WORK_SCOPES {
        adjustments.push(format!(
            "Kept the first {MAX_WORK_SCOPES} work scopes of \"{title}\"."
        ));
    }
    let work_scopes: Vec<String> = valid_scopes.into_iter().take(MAX_WORK_SCOPES).collect();
    let raw_artifact_paths = string_list(input.and_then(|m| m.get("artifactPaths")));
    let raw_evidence_kind = input
        .and_then(|m| m.get("evidenceKind"))
        .and_then(Value::as_str);
    let (evidence_kind, artifact_paths) = if raw_evidence_kind == Some("artifact") {
        if !raw_artifact_paths.is_empty() {
            (Some("artifact".to_string()), raw_artifact_paths)
        } else {
            adjustments.push(format!(
                "\"{title}\" declared artifact evidence without paths; it will be verified as code."
            ));
            (None, Vec::new())
        }
    } else if raw_evidence_kind == Some("code") {
        (Some("code".to_string()), Vec::new())
    } else {
        (None, Vec::new())
    };

    PlannedTask {
        title,
        description,
        priority,
        acceptance_criteria,
        depends_on,
        role,
        work_scopes,
        evidence_kind,
        artifact_paths,
    }
}

fn resolve_dependencies(tasks: &mut [PlannedTask], adjustments: &mut Vec<String>) {
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let mut keys: Vec<String> = Vec::with_capacity(tasks.len());
    let mut titles: Vec<String> = Vec::with_capacity(tasks.len());
    for (idx, task) in tasks.iter().enumerate() {
        let k = title_key(&task.title);
        by_key.insert(k.clone(), idx);
        keys.push(k);
        titles.push(task.title.clone());
    }

    for (idx, task) in tasks.iter_mut().enumerate() {
        if task.depends_on.is_empty() {
            continue;
        }
        let mut resolved: Vec<String> = Vec::new();
        for reference in std::mem::take(&mut task.depends_on) {
            let ref_key = title_key(&reference);
            let target_idx = by_key
                .get(&ref_key)
                .copied()
                .or_else(|| {
                    let trimmed = js_trim(&reference);
                    TASK_NUM_RE.find(trimmed).and_then(|m| {
                        let num_str = m.group(1).map(|r| &trimmed[r])?;
                        let n: usize = num_str.parse().ok()?;
                        n.checked_sub(1).filter(|&i| i < titles.len())
                    })
                })
                .or_else(|| {
                    if ref_key.encode_utf16().count() < 4 {
                        return None;
                    }
                    let mut found: Option<usize> = None;
                    for (cand_idx, cand_key) in keys.iter().enumerate() {
                        if cand_key.contains(&ref_key) || ref_key.contains(cand_key) {
                            if found.is_some() {
                                return None;
                            }
                            found = Some(cand_idx);
                        }
                    }
                    found
                });

            let Some(t_idx) = target_idx else {
                adjustments.push(format!(
                    "Removed unknown dependency \"{reference}\" from \"{}\".",
                    task.title
                ));
                continue;
            };
            if t_idx == idx {
                adjustments.push(format!(
                    "Removed a self-dependency from \"{}\".",
                    task.title
                ));
                continue;
            }
            let target_title = &titles[t_idx];
            if !resolved.contains(target_title) {
                resolved.push(target_title.clone());
            }
        }
        task.depends_on = resolved;
    }
}

fn break_cycles(tasks: &mut [PlannedTask], adjustments: &mut Vec<String>) {
    #[derive(Copy, Clone, PartialEq, Eq)]
    enum VisitState {
        Visiting,
        Done,
    }
    let by_title: HashMap<String, usize> = tasks
        .iter()
        .enumerate()
        .map(|(i, t)| (t.title.clone(), i))
        .collect();
    let mut state: HashMap<usize, VisitState> = HashMap::new();

    fn visit(
        idx: usize,
        tasks: &mut [PlannedTask],
        by_title: &HashMap<String, usize>,
        state: &mut HashMap<usize, VisitState>,
        adjustments: &mut Vec<String>,
    ) {
        state.insert(idx, VisitState::Visiting);
        let deps = tasks[idx].depends_on.clone();
        for dep in deps {
            let Some(&target_idx) = by_title.get(&dep) else {
                continue;
            };
            match state.get(&target_idx).copied() {
                Some(VisitState::Visiting) => {
                    tasks[idx].depends_on.retain(|v| v != &dep);
                    adjustments.push(format!(
                        "Removed the dependency of \"{}\" on \"{dep}\" to break a cycle.",
                        tasks[idx].title
                    ));
                }
                None => visit(target_idx, tasks, by_title, state, adjustments),
                Some(VisitState::Done) => {}
            }
        }
        state.insert(idx, VisitState::Done);
    }

    for i in 0..tasks.len() {
        if !state.contains_key(&i) {
            visit(i, tasks, &by_title, &mut state, adjustments);
        }
    }
}

/// Port of `normalizeProjectPlan` (`src/main/organization/plan-normalizer.ts:21`).
pub fn normalize_project_plan(raw: Value, options: Option<Value>) -> Result<Value, String> {
    let mut adjustments = Vec::new();
    let recover = options
        .as_ref()
        .and_then(Value::as_object)
        .and_then(|o| o.get("recoverRepeatedLists"))
        .is_some_and(is_js_truthy);
    let mut input = if is_null_or_undefined(&raw) {
        json!({})
    } else {
        raw
    };
    if recover {
        input = recover_repeated_plan_tasks(input, &mut adjustments)?;
    }

    let input_obj = input.as_object();
    let goal_obj = input_obj
        .and_then(|o| o.get("goal"))
        .and_then(Value::as_object);
    let goal_title = opt_text(goal_obj.and_then(|g| g.get("title")));
    if goal_title.is_empty() {
        return Err("Invalid ND-DSH project plan: the goal needs a title".to_string());
    }
    let goal_desc_raw = opt_text(goal_obj.and_then(|g| g.get("description")));
    let goal_description = if goal_desc_raw.is_empty() {
        goal_title.clone()
    } else {
        goal_desc_raw
    };

    let raw_milestones = input_obj
        .and_then(|o| o.get("milestones"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let mut used_keys: HashMap<String, usize> = HashMap::new();
    let mut reserved_keys: HashSet<String> = HashSet::new();
    for m in raw_milestones {
        if let Some(tasks) = m
            .as_object()
            .and_then(|mo| mo.get("tasks"))
            .and_then(Value::as_array)
        {
            for t in tasks {
                let title_slice = utf16_slice(
                    &opt_text(t.as_object().and_then(|to| to.get("title"))),
                    MAX_TITLE,
                );
                reserved_keys.insert(title_key(&title_slice));
            }
        }
    }

    struct MilestoneBucket {
        title: String,
        description: String,
        range: std::ops::Range<usize>,
    }

    let mut flat: Vec<PlannedTask> = Vec::new();
    let mut buckets: Vec<MilestoneBucket> = Vec::new();

    for (m_idx, m_input) in raw_milestones.iter().enumerate() {
        let m_obj = m_input.as_object();
        let m_title_raw = opt_text(m_obj.and_then(|mo| mo.get("title")));
        let milestone_title = if m_title_raw.is_empty() {
            format!("Milestone {}", m_idx + 1)
        } else {
            m_title_raw
        };
        let start = flat.len();
        let raw_tasks = m_obj
            .and_then(|mo| mo.get("tasks"))
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        for task_input in raw_tasks {
            let t_obj = task_input.as_object();
            let mut title = utf16_slice(&opt_text(t_obj.and_then(|to| to.get("title"))), MAX_TITLE);
            if title.is_empty() {
                adjustments.push(format!(
                    "Dropped an untitled task in \"{milestone_title}\"."
                ));
                continue;
            }
            let key = title_key(&title);
            let seen = used_keys.get(&key).copied().unwrap_or(0);
            if seen > 0 {
                let mut suffix = seen + 1;
                let mut renamed;
                loop {
                    let ending = format!(" ({suffix})");
                    suffix += 1;
                    let prefix_cap = MAX_TITLE.saturating_sub(ending.encode_utf16().count());
                    renamed = format!("{}{ending}", utf16_slice(&title, prefix_cap));
                    let rk = title_key(&renamed);
                    if !used_keys.contains_key(&rk) && !reserved_keys.contains(&rk) {
                        break;
                    }
                }
                adjustments.push(format!(
                    "Renamed duplicate task \"{title}\" to \"{renamed}\"."
                ));
                title = renamed;
            }
            used_keys.insert(key, seen + 1);
            let tk = title_key(&title);
            used_keys.entry(tk).or_insert(1);
            flat.push(normalize_task(t_obj, title, &mut adjustments));
        }
        if flat.len() == start {
            adjustments.push(format!(
                "Dropped milestone \"{milestone_title}\" because it had no tasks."
            ));
            continue;
        }
        let m_desc_raw = opt_text(m_obj.and_then(|mo| mo.get("description")));
        let m_desc = if m_desc_raw.is_empty() {
            milestone_title.clone()
        } else {
            m_desc_raw
        };
        buckets.push(MilestoneBucket {
            title: milestone_title,
            description: m_desc,
            range: start..flat.len(),
        });
    }

    if flat.is_empty() {
        return Err("Invalid ND-DSH project plan: it contains no tasks".to_string());
    }

    resolve_dependencies(&mut flat, &mut adjustments);
    break_cycles(&mut flat, &mut adjustments);

    let mut flat_opts: Vec<Option<PlannedTask>> = flat.into_iter().map(Some).collect();
    let mut milestones_out = Vec::with_capacity(buckets.len());
    for bucket in buckets {
        let mut tasks_json = Vec::with_capacity(bucket.range.len());
        for slot in &mut flat_opts[bucket.range] {
            if let Some(t) = slot.take() {
                tasks_json.push(t.into_json());
            }
        }
        milestones_out.push(json!({
            "title": bucket.title,
            "description": bucket.description,
            "tasks": tasks_json,
        }));
    }

    let memory: Vec<Value> = input_obj
        .and_then(|o| o.get("memory"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let obj = item.as_object()?;
                    let t = opt_text(obj.get("title"));
                    let c = opt_text(obj.get("content"));
                    if t.is_empty() || c.is_empty() {
                        return None;
                    }
                    let mut entry = Map::new();
                    entry.insert("title".to_string(), Value::String(t));
                    entry.insert("content".to_string(), Value::String(c));
                    if let Some(Value::Array(tags)) = obj.get("tags") {
                        let filtered: Vec<Value> = tags
                            .iter()
                            .filter_map(|tag| tag.as_str().map(|s| Value::String(s.to_string())))
                            .collect();
                        entry.insert("tags".to_string(), Value::Array(filtered));
                    }
                    Some(Value::Object(entry))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut plan_obj = Map::new();
    plan_obj.insert(
        "goal".to_string(),
        json!({ "title": goal_title, "description": goal_description }),
    );
    plan_obj.insert("milestones".to_string(), Value::Array(milestones_out));
    if !memory.is_empty() {
        plan_obj.insert("memory".to_string(), Value::Array(memory));
    }

    Ok(json!({
        "plan": Value::Object(plan_obj),
        "adjustments": adjustments,
    }))
}

// ---- tool-router.ts -----------------------------------------------------------------------------

static BROWSER_HEURISTIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:browser|url|http|navigate|web|dom|page|scrape|accessibility|click button|form fill)\b",
        "",
    )
});
static GIT_HEURISTIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:git|commit|diff|branch|status|log|merge|worktree|stash|checkout)\b",
        "",
    )
});
static TERMINAL_HEURISTIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:terminal|cargo|pnpm|npm|build|compile|test runner|run test|bench|execute command)\b",
        "",
    )
});
static CODE_HEURISTIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\b(?:edit|write|refactor|fix|function|class|variable|module|import|typescript|syntax)\b",
        "",
    )
});

/// Port of `classifyTaskHeuristic` (`src/main/organization/tool-router.ts:264`).
pub fn classify_task_heuristic(text: String) -> Result<String, String> {
    let lower = text.to_lowercase();
    let browser_match = BROWSER_HEURISTIC_RE.find(&lower).is_some();
    let git_match = GIT_HEURISTIC_RE.find(&lower).is_some();
    let terminal_match = TERMINAL_HEURISTIC_RE.find(&lower).is_some();
    let code_match = CODE_HEURISTIC_RE.find(&lower).is_some();
    let count = usize::from(browser_match)
        + usize::from(git_match)
        + usize::from(terminal_match)
        + usize::from(code_match);
    Ok(if count > 1 {
        "multi-tool"
    } else if browser_match {
        "browser"
    } else if git_match {
        "git"
    } else if terminal_match {
        "terminal"
    } else if code_match {
        "code-only"
    } else {
        "ambiguous"
    }
    .to_string())
}

// ---- verification-evidence.ts -------------------------------------------------------------------

/// Port of `formatVerificationEvidence` (`src/main/organization/verification-evidence.ts:246`).
pub fn format_verification_evidence(evidence: Value) -> Result<String, String> {
    let serialized = js_json_stringify(&evidence);
    Ok(format!(
        "\n\n<nd-dsh-verification>{serialized}</nd-dsh-verification>"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_runtime_approvals_and_heuristics() {
        assert_eq!(
            classify_runtime_approval(Some("bash".into()), Some("rm -rf /tmp/x".into())).unwrap(),
            "data.destructive"
        );
        assert_eq!(
            classify_runtime_approval(None, Some("deploy to production".into())).unwrap(),
            "production.deploy"
        );
        assert_eq!(
            classify_task_heuristic("run git commit and diff".into()).unwrap(),
            "git"
        );
        assert_eq!(
            classify_task_heuristic("refactor function and run cargo test".into()).unwrap(),
            "multi-tool"
        );
    }

    #[test]
    fn cron_next_and_validate() {
        let from_ms = 1_700_000_000_000.0;
        let next = next_cron_at("*/15 * * * *".into(), Some("UTC".into()), from_ms).unwrap();
        assert!(next > from_ms);
        assert_eq!((next as i64) % (15 * 60_000), 0);
        validate_cron("0 9 * * 1-5".into(), Some("America/New_York".into())).unwrap();
        assert!(validate_cron("bad cron".into(), None).is_err());
        assert!(validate_cron("0 9 * * *".into(), Some("Invalid/Zone".into())).is_err());
    }

    #[test]
    fn normalizes_plan_dependencies_and_breaks_cycles() {
        let plan = json!({
            "goal": { "title": "Ship feature" },
            "milestones": [{
                "title": "M1",
                "tasks": [
                    { "title": "First", "dependsOn": ["2"] },
                    { "title": "Second", "dependsOn": ["First"] },
                    { "title": "First", "dependsOn": ["unknown"] }
                ]
            }]
        });
        let res = normalize_project_plan(plan, None).unwrap();
        let tasks = res["plan"]["milestones"][0]["tasks"].as_array().unwrap();
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[2]["title"], "First (2)");
        assert!(res["adjustments"].as_array().unwrap().len() >= 2);
    }

    #[test]
    fn retry_and_decision_formatting() {
        assert!(is_retryable_execution_failure("HTTP 429 rate limit".into()).unwrap());
        assert!(!is_retryable_execution_failure("invalid api key".into()).unwrap());
        assert_eq!(retry_backoff_ms(0.0).unwrap(), 750.0);
        assert_eq!(retry_backoff_ms(10.0).unwrap(), 5000.0);
        assert!(retry_backoff_ms(f64::NAN).unwrap().is_nan());
        assert_eq!(stall_timeout_ms(Some(json!(0))).unwrap(), 600_000.0);
        assert_eq!(stall_timeout_ms(Some(json!(true))).unwrap(), 60_000.0);
    }
}
