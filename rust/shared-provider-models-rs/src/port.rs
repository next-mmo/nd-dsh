//! The Rust port of `src/shared/provider-models.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Port of `parseModelTokenLimit` (`src/shared/provider-models.ts:4`).
pub fn parse_model_token_limit(value: String) -> Result<Option<f64>, String> {
    let cleaned = js_trim(&value).replace(',', "");
    let Some(last) = cleaned.as_bytes().last().copied() else {
        return Ok(None);
    };
    let (num_part, mult) = match last {
        b'm' | b'M' => (js_trim(&cleaned[..cleaned.len() - 1]), 1_000_000.0),
        b'k' | b'K' => (js_trim(&cleaned[..cleaned.len() - 1]), 1_000.0),
        _ => (cleaned.as_str(), 1.0),
    };
    let valid_num = if let Some((int_p, frac_p)) = num_part.split_once('.') {
        !int_p.is_empty()
            && int_p.bytes().all(|b| b.is_ascii_digit())
            && !frac_p.is_empty()
            && frac_p.bytes().all(|b| b.is_ascii_digit())
    } else {
        !num_part.is_empty() && num_part.bytes().all(|b| b.is_ascii_digit())
    };
    if !valid_num {
        return Ok(None);
    }
    let Ok(n) = num_part.parse::<f64>() else {
        return Ok(None);
    };
    let res = n * mult;
    if res.is_finite() && res.fract() == 0.0 && res > 0.0 && res <= 9_007_199_254_740_991.0 {
        Ok(Some(res))
    } else {
        Ok(None)
    }
}

/// Port of `sanitizeProviderModel` (`src/shared/provider-models.ts:13`).
pub fn sanitize_provider_model(
    value: serde_json::Value,
    default_context: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let Some(entry) = value.as_object() else {
        return Ok(None);
    };
    let id = entry
        .get("id")
        .and_then(serde_json::Value::as_str)
        .map(js_trim)
        .unwrap_or("");
    if id.is_empty() {
        return Ok(None);
    }
    let input_types = entry
        .get("inputTypes")
        .and_then(serde_json::Value::as_array)
        .filter(|arr| {
            !arr.is_empty()
                && arr
                    .iter()
                    .all(|t| matches!(t.as_str(), Some("text" | "image")))
        })
        .map(|arr| {
            if arr.iter().any(|t| t.as_str() == Some("image")) {
                vec!["text", "image"]
            } else {
                vec!["text"]
            }
        });
    let max_out = entry
        .get("maxOutputTokens")
        .and_then(js::as_number)
        .filter(|&n| n.is_finite() && n.fract() == 0.0 && n > 0.0 && n <= 9_007_199_254_740_991.0);
    let ctx = entry
        .get("context")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| default_context.unwrap_or_else(|| "1M".to_string()));
    let mut out = serde_json::Map::new();
    out.insert("id".into(), id.into());
    out.insert("context".into(), ctx.into());
    if let Some(it) = input_types {
        out.insert("inputTypes".into(), serde_json::json!(it));
    }
    if let Some(mo) = max_out {
        out.insert("maxOutputTokens".into(), js::number(mo));
    }
    Ok(Some(serde_json::Value::Object(out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_limits_and_sanitizes_model() {
        assert_eq!(
            parse_model_token_limit(" 128K ".into()).unwrap(),
            Some(128_000.0)
        );
        assert_eq!(
            parse_model_token_limit("1.5m".into()).unwrap(),
            Some(1_500_000.0)
        );
        assert_eq!(parse_model_token_limit("bad".into()).unwrap(), None);
        let m = sanitize_provider_model(
            serde_json::json!({"id":" m1 ","inputTypes":["image"],"maxOutputTokens":4096}),
            None,
        )
        .unwrap()
        .unwrap();
        assert_eq!(m["id"], "m1");
        assert_eq!(m["context"], "1M");
        assert_eq!(m["inputTypes"], serde_json::json!(["text", "image"]));
    }
}
