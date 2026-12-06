//! The Rust port of `src/main/vault/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::sync::LazyLock;

use regress::Regex;
use serde_json::{Value, json};

const VAULT_REF_PREFIX: &str = "ndvault://";
const VAULT_REF_FIELDS: &[&str] = &["secret", "username", "url", "notes"];
const MAX_REF_LENGTH: usize = 512;

static TEMPLATE_REF: LazyLock<Regex> = LazyLock::new(|| {
    // INFALLIBLE: static regex pattern validated at compile/test time.
    Regex::with_flags(r"\{\{\s*(ndvault://[^}\s]+)\s*\}\}", "").expect("valid static regex")
});

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_uri_component_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
        )
}

fn encode_uri_component(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if is_uri_component_unreserved(b) {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_uri_component(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_val(bytes[i + 1])?;
            let lo = hex_val(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Port of `isVaultRefField` (`src/main/vault/vault-refs.ts:25`).
pub fn is_vault_ref_field(value: String) -> Result<bool, String> {
    Ok(VAULT_REF_FIELDS.contains(&value.as_str()))
}

fn parse_vault_ref_inner(value: &str) -> Option<Value> {
    if utf16_len(value) > MAX_REF_LENGTH {
        return None;
    }
    let trimmed = js_trim(value);
    let body = trimmed.strip_prefix(VAULT_REF_PREFIX)?;
    if body.is_empty() {
        return None;
    }
    let mut target = body;
    let mut field = "secret";
    if let Some(slash) = body.rfind('/')
        && slash > 0
    {
        let candidate = &body[slash + 1..];
        if VAULT_REF_FIELDS.contains(&candidate) {
            field = candidate;
            target = &body[..slash];
        }
    }
    if target.is_empty() || target.contains('\0') {
        return None;
    }
    let decoded = decode_uri_component(target)?;
    if js_trim(&decoded).is_empty()
        || decoded.contains('\0')
        || utf16_len(&decoded) > MAX_REF_LENGTH
    {
        return None;
    }
    Some(json!({
        "raw": trimmed,
        "target": decoded,
        "field": field,
    }))
}

/// Port of `parseVaultRef` (`src/main/vault/vault-refs.ts:30`).
pub fn parse_vault_ref(value: String) -> Result<Option<Value>, String> {
    Ok(parse_vault_ref_inner(&value))
}

fn js_to_string(val: &Value) -> String {
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f == 0.0 {
                    "0".to_string()
                } else {
                    n.to_string()
                }
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if matches!(item, Value::Null)
                    || item
                        .as_object()
                        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
                {
                    String::new()
                } else {
                    js_to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(Value::String(num)) = map.get("$num") {
                    return if num == "-0" {
                        "0".to_string()
                    } else {
                        num.clone()
                    };
                }
                if map.contains_key("$undefined") {
                    return "secret".to_string();
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// Port of `formatVaultRef` (`src/main/vault/vault-refs.ts:57`).
pub fn format_vault_ref(entry_id: String, field: Value) -> Result<String, String> {
    let field_str = if field
        .as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
    {
        "secret".to_string()
    } else {
        js_to_string(&field)
    };
    Ok(format!(
        "{VAULT_REF_PREFIX}{}/{field_str}",
        encode_uri_component(&entry_id)
    ))
}

/// Port of `extractTemplateRefs` (`src/main/vault/vault-refs.ts:66`).
pub fn extract_template_refs(template: String) -> Result<Vec<Value>, String> {
    let mut order: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for m in TEMPLATE_REF.find_iter(&template) {
        let Some(group1) = m.group(1) else {
            continue;
        };
        let raw = &template[group1];
        if raw.is_empty() {
            continue;
        }
        let parsed = parse_vault_ref_inner(raw)
            .ok_or_else(|| format!("Invalid vault reference in template: {raw}"))?;
        let key = parsed
            .get("raw")
            .and_then(Value::as_str)
            .unwrap_or(raw)
            .to_string();
        if seen.insert(key) {
            order.push(parsed);
        }
    }
    Ok(order)
}

fn lookup_map_value<'a>(values: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    let entries = values
        .as_object()
        .and_then(|m| m.get("$map"))
        .and_then(Value::as_array)
        .ok_or_else(|| "TypeError: values.get is not a function".to_string())?;
    let mut found: Option<&str> = None;
    for pair in entries {
        let Some(arr) = pair.as_array() else {
            continue;
        };
        if arr.len() >= 2 && arr[0].as_str() == Some(key) {
            found = arr[1].as_str();
        }
    }
    Ok(found)
}

/// Port of `replaceTemplateRefs` (`src/main/vault/vault-refs.ts:79`).
pub fn replace_template_refs(template: String, values: Value) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut last = 0usize;
    for m in TEMPLATE_REF.find_iter(&template) {
        let range = m.range();
        out.push_str(&template[last..range.start]);
        let whole = &template[range.clone()];
        let raw = m.group(1).map(|r| &template[r]).unwrap_or("");
        match lookup_map_value(&values, js_trim(raw))? {
            Some(val) => out.push_str(val),
            None => out.push_str(whole),
        }
        last = range.end;
    }
    out.push_str(&template[last..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ref_fields() {
        for field in ["secret", "username", "url", "notes"] {
            assert!(is_vault_ref_field(field.to_string()).unwrap());
        }
        assert!(!is_vault_ref_field("password".to_string()).unwrap());
    }

    #[test]
    fn parses_and_formats_refs() {
        let parsed = parse_vault_ref("  ndvault://My%20Title/username  ".to_string())
            .unwrap()
            .expect("parsed");
        assert_eq!(parsed["raw"], "ndvault://My%20Title/username");
        assert_eq!(parsed["target"], "My Title");
        assert_eq!(parsed["field"], "username");

        let default_field = parse_vault_ref("ndvault://entry-1".to_string())
            .unwrap()
            .expect("parsed");
        assert_eq!(default_field["field"], "secret");

        assert!(
            parse_vault_ref("ndvault://bad%ZZ/secret".to_string())
                .unwrap()
                .is_none()
        );
        assert!(parse_vault_ref("ndvault://".to_string()).unwrap().is_none());

        assert_eq!(
            format_vault_ref("My Title!".to_string(), json!({"$undefined": true})).unwrap(),
            "ndvault://My%20Title!/secret"
        );
    }

    #[test]
    fn extracts_and_replaces_template_refs() {
        let tpl = "TOKEN={{ ndvault://e1/secret }}\nUSER={{ndvault://e1/username}}\nDUP={{ ndvault://e1/secret }}";
        let refs = extract_template_refs(tpl.to_string()).unwrap();
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0]["field"], "secret");
        assert_eq!(refs[1]["field"], "username");

        let err = extract_template_refs("{{ ndvault://bad%ZZ/secret }}".to_string()).unwrap_err();
        assert!(err.contains("Invalid vault reference in template"));

        let values = json!({
            "$map": [
                ["ndvault://e1/secret", "dummy-secret-val"],
                ["ndvault://e1/username", "octocat"]
            ]
        });
        let replaced = replace_template_refs(tpl.to_string(), values).unwrap();
        assert_eq!(
            replaced,
            "TOKEN=dummy-secret-val\nUSER=octocat\nDUP=dummy-secret-val"
        );
    }
}
