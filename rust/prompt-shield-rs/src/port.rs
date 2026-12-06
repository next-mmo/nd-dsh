//! The Rust port of `src/main/prompt-shield/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regress::Regex;
use serde_json::{Map, Value, json};

static TEST_CARD_NUMBERS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    HashSet::from([
        "4012888888881881",
        "4111111111111111",
        "4222222222222",
        "4242424242424242",
        "5105105105105100",
        "5555555555554444",
        "30569309025904",
        "3530111333300000",
        "3566002020360505",
        "371449635398431",
        "378282246310005",
        "378734493671000",
        "38520000023237",
        "6011000990139424",
        "6011111111111117",
    ])
});

fn compile_re(pattern: &str, flags: &str) -> Regex {
    // INFALLIBLE: static built-in detector pattern validated at compile/test time.
    Regex::with_flags(pattern, flags).expect("valid static regex")
}

static PLACEHOLDER_VALUES: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"placeholder|example|dummy|redacted|your[-_ ]?(?:api[-_ ]?)?key|x{6,}",
        "i",
    )
});

static INDIRECT_VALUES: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"(?:^[$<]|\$\{|\{\{|process\.env|os\.environ|env\[|env\.|%[A-Z0-9_]+%)",
        "",
    )
});

static API_KEY_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"\bsk-(?:proj-|ant-(?:api\d+-)?|live-|test-)?[A-Za-z0-9_-]{16,}\b",
        r"\bgh[pousr]_[A-Za-z0-9]{20,}\b",
        r"\bgithub_pat_[A-Za-z0-9_]{20,}\b",
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
        r"\bAIza[0-9A-Za-z_-]{35}\b",
        r"\bxox[abprs]-[A-Za-z0-9-]{10,}\b",
        r"\bglpat-[A-Za-z0-9_-]{20,}\b",
        r"\bnpm_[A-Za-z0-9]{36}\b",
        r"\bhf_[A-Za-z0-9]{30,}\b",
        r"\bpypi-[A-Za-z0-9_-]{20,}\b",
        r"\bdckr_pat_[A-Za-z0-9_-]{20,}\b",
        r"\bsbp_[A-Za-z0-9]{20,}\b",
        r"\bshpat_[A-Za-z0-9]{20,}\b",
        r"\bSG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{16,}\b",
        r"\bAC[a-f0-9]{32}\b",
    ]
    .into_iter()
    .map(|p| compile_re(p, ""))
    .collect()
});

static PRIVATE_KEY_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----[\s\S]*?-----END (?:[A-Z0-9]+ )*PRIVATE KEY-----",
        "",
    )
});

static JWT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b",
        "",
    )
});

static BEARER_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| compile_re(r"(\bBearer\s+)([A-Za-z0-9._~+/=-]{16,})", "i"));

static CREDIT_CARD_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| compile_re(r"(?<![\dA-Za-z])(?:\d[ -]?){14,18}\d(?![\dA-Za-z])", ""));

static SECRET_ASSIGNMENT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    compile_re(
        r#"(\b[A-Za-z0-9_.-]*(?:api[_-]?key|access[_-]?key|secret[_-]?key|client[_-]?secret|private[_-]?key|password|passwd|token|secret)\b\s*[:=]\s*)("?)([^\s"',;]{6,})\2"#,
        "i",
    )
});

struct BuiltinCategory {
    id: &'static str,
    label: &'static str,
    default_action: &'static str,
}

const BUILTIN_CATEGORIES: &[BuiltinCategory] = &[
    BuiltinCategory {
        id: "api_key",
        label: "API keys",
        default_action: "block",
    },
    BuiltinCategory {
        id: "private_key",
        label: "Private keys",
        default_action: "block",
    },
    BuiltinCategory {
        id: "credit_card",
        label: "Credit cards",
        default_action: "block",
    },
    BuiltinCategory {
        id: "jwt",
        label: "JSON Web Tokens",
        default_action: "mask",
    },
    BuiltinCategory {
        id: "bearer_token",
        label: "Bearer tokens",
        default_action: "mask",
    },
    BuiltinCategory {
        id: "secret_assignment",
        label: "Secret assignments",
        default_action: "mask",
    },
];

fn is_stripped_prompt_char(c: char) -> bool {
    matches!(
        c,
        '\u{200B}'..='\u{200D}'
            | '\u{2060}'
            | '\u{FEFF}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{0000}'..='\u{0008}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000E}'..='\u{001F}'
            | '\u{007F}'
    )
}

/// Port of `normalizePromptText` (`src/main/prompt-shield/detectors.ts:66`).
pub fn normalize_prompt_text(text: String) -> Result<String, String> {
    Ok(text
        .chars()
        .filter(|&c| !is_stripped_prompt_char(c))
        .collect())
}

fn is_placeholder_allowed_ascii(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '-'
}

/// Port of `redactionPlaceholder` (`src/main/prompt-shield/detectors.ts:71`).
pub fn redaction_placeholder(category_id: String, label: Option<String>) -> Result<String, String> {
    let source = label.as_deref().unwrap_or(&category_id);
    let mut cleaned = String::with_capacity(source.len());
    let mut in_bad_run = false;
    for ch in source.chars() {
        if is_placeholder_allowed_ascii(ch) {
            in_bad_run = false;
            cleaned.push(ch);
        } else if !in_bad_run {
            in_bad_run = true;
            cleaned.push(' ');
        }
    }
    let trimmed = cleaned.trim();
    let sliced = if trimmed.len() > 40 {
        &trimmed[..40]
    } else {
        trimmed
    };
    let inner = if sliced.is_empty() {
        category_id.as_str()
    } else {
        sliced
    };
    Ok(format!("[ND-REDACTED:{inner}]"))
}

struct Replacement {
    text: String,
    count: usize,
}

fn replace_with_regex<F>(text: &str, re: &Regex, mut replacer: F) -> Replacement
where
    F: FnMut(&str, &regress::Match) -> Option<String>,
{
    let mut out = String::with_capacity(text.len());
    let mut last = 0usize;
    let mut count = 0usize;
    for m in re.find_iter(text) {
        let range = m.range();
        out.push_str(&text[last..range.start]);
        let matched = &text[range.clone()];
        if let Some(rep) = replacer(matched, &m) {
            count += 1;
            out.push_str(&rep);
        } else {
            out.push_str(matched);
        }
        last = range.end;
    }
    out.push_str(&text[last..]);
    Replacement { text: out, count }
}

fn luhn_valid(digits: &str) -> bool {
    let mut sum = 0u32;
    let mut double = false;
    for b in digits.bytes().rev() {
        let mut digit = u32::from(b.wrapping_sub(b'0'));
        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum += digit;
        double = !double;
    }
    sum.is_multiple_of(10)
}

fn mask_api_keys(text: &str, placeholder: &str) -> Replacement {
    let mut count = 0usize;
    let mut next = text.to_string();
    for pattern in API_KEY_PATTERNS.iter() {
        let rep = replace_with_regex(&next, pattern, |matched, _| {
            if PLACEHOLDER_VALUES.find(matched).is_some() {
                None
            } else {
                Some(placeholder.to_string())
            }
        });
        count += rep.count;
        next = rep.text;
    }
    Replacement { text: next, count }
}

fn mask_private_keys(text: &str, placeholder: &str) -> Replacement {
    replace_with_regex(text, &PRIVATE_KEY_PATTERN, |_, _| {
        Some(placeholder.to_string())
    })
}

fn mask_credit_cards(text: &str, placeholder: &str) -> Replacement {
    replace_with_regex(text, &CREDIT_CARD_PATTERN, |matched, _| {
        let digits: String = matched.chars().filter(|&c| c != ' ' && c != '-').collect();
        if digits.len() < 15 || digits.len() > 19 {
            return None;
        }
        if !luhn_valid(&digits) || TEST_CARD_NUMBERS.contains(digits.as_str()) {
            return None;
        }
        Some(placeholder.to_string())
    })
}

fn mask_jwts(text: &str, placeholder: &str) -> Replacement {
    replace_with_regex(text, &JWT_PATTERN, |_, _| Some(placeholder.to_string()))
}

fn mask_bearer_tokens(text: &str, placeholder: &str) -> Replacement {
    replace_with_regex(text, &BEARER_PATTERN, |_, m| {
        let prefix = m.group(1).map(|r| &text[r]).unwrap_or("");
        Some(format!("{prefix}{placeholder}"))
    })
}

fn mask_secret_assignments(text: &str, placeholder: &str) -> Replacement {
    replace_with_regex(text, &SECRET_ASSIGNMENT_PATTERN, |_, m| {
        let prefix = m.group(1).map(|r| &text[r]).unwrap_or("");
        let quote = m.group(2).map(|r| &text[r]).unwrap_or("");
        let value = m.group(3).map(|r| &text[r]).unwrap_or("");
        if PLACEHOLDER_VALUES.find(value).is_some() || INDIRECT_VALUES.find(value).is_some() {
            return None;
        }
        Some(format!("{prefix}{quote}{placeholder}{quote}"))
    })
}

fn run_builtin(id: &str, text: &str, placeholder: &str) -> Replacement {
    match id {
        "api_key" => mask_api_keys(text, placeholder),
        "private_key" => mask_private_keys(text, placeholder),
        "credit_card" => mask_credit_cards(text, placeholder),
        "jwt" => mask_jwts(text, placeholder),
        "bearer_token" => mask_bearer_tokens(text, placeholder),
        "secret_assignment" => mask_secret_assignments(text, placeholder),
        _ => Replacement {
            text: text.to_string(),
            count: 0,
        },
    }
}

fn mask_custom(text: &str, pattern: &str, placeholder: &str) -> Replacement {
    let Ok(re) = Regex::with_flags(pattern, "") else {
        return Replacement {
            text: text.to_string(),
            count: 0,
        };
    };
    replace_with_regex(text, &re, |matched, _| {
        if matched.is_empty() {
            None
        } else {
            Some(placeholder.to_string())
        }
    })
}

fn is_js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(map) => {
            if map.len() == 1 && map.contains_key("$undefined") {
                return false;
            }
            if let Some(Value::String(num)) = map.get("$num")
                && map.len() == 1
            {
                return num != "NaN" && num != "-0";
            }
            true
        }
    }
}

#[derive(Clone)]
struct Finding {
    category_id: String,
    label: String,
    action: String,
    count: usize,
}

impl Finding {
    fn to_json(&self) -> Value {
        json!({
            "categoryId": self.category_id,
            "label": self.label,
            "action": self.action,
            "count": self.count,
        })
    }
}

struct ShieldOutcome {
    text: String,
    findings: Vec<Finding>,
    blocked: bool,
    masked: usize,
}

impl ShieldOutcome {
    fn to_json(&self) -> Value {
        json!({
            "text": self.text,
            "findings": self.findings.iter().map(Finding::to_json).collect::<Vec<_>>(),
            "blocked": self.blocked,
            "masked": self.masked,
        })
    }
}

fn apply_shield_core(
    text: &str,
    settings: &Value,
    override_action: Option<&str>,
) -> Result<ShieldOutcome, String> {
    if override_action == Some("allow") {
        return Ok(ShieldOutcome {
            text: text.to_string(),
            findings: Vec::new(),
            blocked: false,
            masked: 0,
        });
    }

    let is_null_or_undef = matches!(settings, Value::Null)
        || settings
            .as_object()
            .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"));
    if is_null_or_undef {
        return Err("TypeError: Cannot read properties of null (reading 'enabled')".to_string());
    }

    let settings_obj = settings.as_object();
    let enabled = settings_obj
        .and_then(|m| m.get("enabled"))
        .is_some_and(is_js_truthy);
    if !enabled && override_action != Some("mask") {
        return Ok(ShieldOutcome {
            text: text.to_string(),
            findings: Vec::new(),
            blocked: false,
            masked: 0,
        });
    }

    let normalize = settings_obj
        .and_then(|m| m.get("normalize"))
        .is_some_and(is_js_truthy);
    let mut next = if normalize {
        normalize_prompt_text(text.to_string())?
    } else {
        text.to_string()
    };

    let actions_obj = settings_obj
        .and_then(|m| m.get("actions"))
        .and_then(Value::as_object);
    let mut findings = Vec::new();
    let mut masked = 0usize;

    for category in BUILTIN_CATEGORIES {
        let configured = actions_obj
            .and_then(|map| map.get(category.id))
            .and_then(Value::as_str)
            .unwrap_or(category.default_action);
        let action = if override_action == Some("mask") && configured == "block" {
            "mask"
        } else {
            configured
        };
        if action == "allow" {
            continue;
        }
        let placeholder = redaction_placeholder(category.id.to_string(), None)?;
        let replaced = run_builtin(category.id, &next, &placeholder);
        if replaced.count == 0 {
            continue;
        }
        next = replaced.text;
        if action == "mask" {
            masked += replaced.count;
        }
        findings.push(Finding {
            category_id: category.id.to_string(),
            label: category.label.to_string(),
            action: action.to_string(),
            count: replaced.count,
        });
    }

    if let Some(Value::Array(custom_list)) = settings_obj.and_then(|m| m.get("custom")) {
        for item in custom_list {
            let Some(obj) = item.as_object() else {
                continue;
            };
            let id = obj.get("id").and_then(Value::as_str).unwrap_or("");
            let label = obj.get("label").and_then(Value::as_str).unwrap_or("");
            let pattern = obj.get("pattern").and_then(Value::as_str).unwrap_or("");
            let configured = obj.get("action").and_then(Value::as_str).unwrap_or("mask");
            let action = if override_action == Some("mask") && configured == "block" {
                "mask"
            } else {
                configured
            };
            if action == "allow" {
                continue;
            }
            let placeholder = redaction_placeholder(id.to_string(), Some(label.to_string()))?;
            let replaced = mask_custom(&next, pattern, &placeholder);
            if replaced.count == 0 {
                continue;
            }
            next = replaced.text;
            if action == "mask" {
                masked += replaced.count;
            }
            findings.push(Finding {
                category_id: id.to_string(),
                label: label.to_string(),
                action: action.to_string(),
                count: replaced.count,
            });
        }
    }

    let blocked = findings.iter().any(|f| f.action == "block");
    Ok(ShieldOutcome {
        text: next,
        findings,
        blocked,
        masked,
    })
}

/// Port of `applyPromptShield` (`src/main/prompt-shield/detectors.ts:190`).
pub fn apply_prompt_shield(
    text: String,
    settings: Value,
    override_action: Option<String>,
) -> Result<Value, String> {
    let outcome = apply_shield_core(&text, &settings, override_action.as_deref())?;
    Ok(outcome.to_json())
}

#[derive(Default)]
struct PayloadTotals {
    findings: Vec<Finding>,
    index_by_key: HashMap<String, usize>,
    blocked: bool,
    masked: usize,
}

impl PayloadTotals {
    fn merge(&mut self, incoming: &[Finding]) {
        for f in incoming {
            let key = format!("{}:{}", f.category_id, f.action);
            if let Some(&idx) = self.index_by_key.get(&key) {
                self.findings[idx].count += f.count;
            } else {
                self.index_by_key.insert(key, self.findings.len());
                self.findings.push(f.clone());
            }
        }
    }
}

fn sanitize_string(
    text: &str,
    settings: &Value,
    override_action: Option<&str>,
    totals: &mut PayloadTotals,
) -> Result<String, String> {
    let result = apply_shield_core(text, settings, override_action)?;
    if !result.findings.is_empty() {
        totals.merge(&result.findings);
        totals.blocked = totals.blocked || result.blocked;
        totals.masked += result.masked;
    }
    Ok(result.text)
}

fn visit_content(
    node: Value,
    settings: &Value,
    override_action: Option<&str>,
    totals: &mut PayloadTotals,
) -> Result<Value, String> {
    match node {
        Value::String(s) => Ok(Value::String(sanitize_string(
            &s,
            settings,
            override_action,
            totals,
        )?)),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(visit_content(item, settings, override_action, totals)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(mut block) => {
            if let Some(Value::String(text)) = block.get("text").cloned() {
                let sanitized = sanitize_string(&text, settings, override_action, totals)?;
                block.insert("text".to_string(), Value::String(sanitized));
            }
            if let Some(content) = block.get("content").cloned() {
                let sanitized = visit_content(content, settings, override_action, totals)?;
                block.insert("content".to_string(), sanitized);
            }
            if block.get("type").and_then(Value::as_str) == Some("function_call_output")
                && let Some(Value::String(output)) = block.get("output").cloned()
            {
                let sanitized = sanitize_string(&output, settings, override_action, totals)?;
                block.insert("output".to_string(), Value::String(sanitized));
            }
            Ok(Value::Object(block))
        }
        other => Ok(other),
    }
}

fn sanitize_object_field(
    obj: &mut Map<String, Value>,
    key: &str,
    settings: &Value,
    override_action: Option<&str>,
    totals: &mut PayloadTotals,
) -> Result<(), String> {
    if let Some(Value::String(val)) = obj.get(key).cloned() {
        let sanitized = sanitize_string(&val, settings, override_action, totals)?;
        obj.insert(key.to_string(), Value::String(sanitized));
    }
    Ok(())
}

/// Port of `applyPromptShieldToPayload` (`src/main/prompt-shield/detectors.ts:260`).
pub fn apply_prompt_shield_to_payload(
    payload: Value,
    settings: Value,
    override_action: Option<String>,
) -> Result<Value, String> {
    let Value::Object(mut clone) = payload else {
        return Ok(json!({
            "payload": payload,
            "findings": [],
            "blocked": false,
            "masked": 0,
        }));
    };

    let mut totals = PayloadTotals::default();
    let ov = override_action.as_deref();

    sanitize_object_field(&mut clone, "instructions", &settings, ov, &mut totals)?;
    sanitize_object_field(&mut clone, "prompt", &settings, ov, &mut totals)?;

    if let Some(system) = clone.get("system").cloned() {
        let sanitized = visit_content(system, &settings, ov, &mut totals)?;
        clone.insert("system".to_string(), sanitized);
    }

    if let Some(Value::Array(messages)) = clone.get("messages").cloned() {
        let mut next_messages = Vec::with_capacity(messages.len());
        for message in messages {
            if let Value::Object(mut entry) = message {
                if let Some(content) = entry.get("content").cloned() {
                    let sanitized = visit_content(content, &settings, ov, &mut totals)?;
                    entry.insert("content".to_string(), sanitized);
                }
                next_messages.push(Value::Object(entry));
            } else {
                next_messages.push(message);
            }
        }
        clone.insert("messages".to_string(), Value::Array(next_messages));
    }

    match clone.get("input").cloned() {
        Some(Value::String(s)) => {
            let sanitized = sanitize_string(&s, &settings, ov, &mut totals)?;
            clone.insert("input".to_string(), Value::String(sanitized));
        }
        Some(Value::Array(items)) => {
            let mut next_input = Vec::with_capacity(items.len());
            for item in items {
                next_input.push(visit_content(item, &settings, ov, &mut totals)?);
            }
            clone.insert("input".to_string(), Value::Array(next_input));
        }
        _ => {}
    }

    Ok(json!({
        "payload": Value::Object(clone),
        "findings": totals.findings.iter().map(Finding::to_json).collect::<Vec<_>>(),
        "blocked": totals.blocked,
        "masked": totals.masked,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_settings() -> Value {
        json!({
            "version": 1,
            "enabled": true,
            "normalize": true,
            "actions": {},
            "custom": [],
        })
    }

    #[test]
    fn normalizes_zero_width_and_bidi_chars() {
        let hidden = "sk-proj-abc\u{200B}123def456ghi789jkl012mno";
        assert_eq!(
            normalize_prompt_text(hidden.to_string()).unwrap(),
            "sk-proj-abc123def456ghi789jkl012mno"
        );
    }

    #[test]
    fn placeholder_sanitizes_and_falls_back() {
        assert_eq!(
            redaction_placeholder("api_key".to_string(), None).unwrap(),
            "[ND-REDACTED:api_key]"
        );
        assert_eq!(
            redaction_placeholder("custom_1".to_string(), Some("😀".to_string())).unwrap(),
            "[ND-REDACTED:custom_1]"
        );
    }

    #[test]
    fn blocks_api_key_and_ignores_placeholders() {
        let res = apply_prompt_shield(
            "Use sk-proj-abc123def456ghi789jkl012mno".to_string(),
            default_settings(),
            None,
        )
        .unwrap();
        assert_eq!(res["blocked"], true);
        assert_eq!(res["text"], "Use [ND-REDACTED:api_key]");

        let ph = apply_prompt_shield(
            "const k = \"sk-test-placeholder\"".to_string(),
            default_settings(),
            None,
        )
        .unwrap();
        assert_eq!(ph["blocked"], false);
        assert_eq!(ph["findings"], json!([]));
    }

    #[test]
    fn luhn_cards_and_test_cards() {
        let real = apply_prompt_shield(
            "charge 4532015112830366".to_string(),
            default_settings(),
            None,
        )
        .unwrap();
        assert_eq!(real["blocked"], true);

        let test_card = apply_prompt_shield(
            "stripe 4242 4242 4242 4242".to_string(),
            default_settings(),
            None,
        )
        .unwrap();
        assert_eq!(test_card["findings"], json!([]));
    }

    #[test]
    fn masks_jwt_bearer_and_assignments() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        let res = apply_prompt_shield(
            format!("{jwt}\nAuthorization: Bearer abcdefghijklmnopqrstuvwxyz\napi_key = \"Abc123Def456Ghi789\""),
            default_settings(),
            None,
        )
        .unwrap();
        assert_eq!(res["blocked"], false);
        assert_eq!(res["masked"], 3);
        assert!(res["text"].as_str().unwrap().contains("[ND-REDACTED:jwt]"));
        assert!(
            res["text"]
                .as_str()
                .unwrap()
                .contains("Bearer [ND-REDACTED:bearer_token]")
        );
        assert!(
            res["text"]
                .as_str()
                .unwrap()
                .contains("api_key = \"[ND-REDACTED:secret_assignment]\"")
        );
    }

    #[test]
    fn payload_sanitizes_without_touching_tool_arguments() {
        let payload = json!({
            "instructions": "token ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "messages": [
                {
                    "role": "assistant",
                    "content": "",
                    "tool_calls": [{ "id": "call-1", "type": "function", "function": { "name": "run", "arguments": "{\"token\":\"sk-proj-abc123def456ghi789jkl012mno\"}" } }]
                }
            ],
            "input": [{ "type": "function_call_output", "call_id": "call-1", "output": "Bearer abcdefghijklmnopqrstuvwxyz" }]
        });
        let res = apply_prompt_shield_to_payload(payload, default_settings(), None).unwrap();
        assert_eq!(res["blocked"], true);
        assert_eq!(res["masked"], 1);
        assert_eq!(
            res["payload"]["messages"][0]["tool_calls"][0]["function"]["arguments"],
            "{\"token\":\"sk-proj-abc123def456ghi789jkl012mno\"}"
        );
    }
}
