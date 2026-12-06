//! The Rust port of `src/shared/browser-chrome-popup.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const BROWSER_CHROME_POPUP_GUTTER: f64 = 14.0;
const MAX_ITEMS: usize = 200;
const MAX_TEXT: usize = 256;

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn js_str_to_number(raw: &str) -> f64 {
    let s = trim_js(raw);
    if s.is_empty() {
        return 0.0;
    }
    if s == "Infinity" || s == "+Infinity" {
        return f64::INFINITY;
    }
    if s == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return f64::NAN;
        }
        return u128::from_str_radix(hex, 16)
            .map(|n| n as f64)
            .unwrap_or(f64::INFINITY);
    }
    if s.eq_ignore_ascii_case("inf")
        || s.eq_ignore_ascii_case("+inf")
        || s.eq_ignore_ascii_case("-inf")
        || s.eq_ignore_ascii_case("infinity")
        || s.eq_ignore_ascii_case("nan")
        || s.eq_ignore_ascii_case("+nan")
        || s.eq_ignore_ascii_case("-nan")
    {
        return f64::NAN;
    }
    s.parse::<f64>().unwrap_or(f64::NAN)
}

fn js_num_from_value(v: &Value) -> f64 {
    if crate::js::is_undefined(v) {
        return f64::NAN;
    }
    if let Some(obj) = v.as_object() {
        if obj.len() == 1
            && let Some(tag) = obj.get("$num").and_then(|x| x.as_str())
        {
            return match tag {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                "-0" => -0.0,
                _ => f64::NAN,
            };
        }
        return f64::NAN;
    }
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
        Value::Array(arr) => match arr.len() {
            0 => 0.0,
            1 => js_num_from_value(&arr[0]),
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

fn is_special_marker(v: &Value) -> bool {
    if crate::js::is_undefined(v) {
        return true;
    }
    let Some(obj) = v.as_object() else {
        return false;
    };
    obj.len() == 1 && (obj.contains_key("$num") || obj.contains_key("$utf16"))
}

fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if a < b { a } else { b }
}

fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_positive() || b.is_sign_positive() {
            0.0
        } else {
            -0.0
        };
    }
    if a > b { a } else { b }
}

fn js_round(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() || x == 0.0 {
        return x;
    }
    if (-0.5..0.0).contains(&x) {
        return -0.0;
    }
    if x < 0.0 && x.fract() == -0.5 {
        return x.ceil();
    }
    x.round()
}

fn slice_text_val(value: Option<&Value>, label: &str, max: usize) -> Result<Value, String> {
    let Some(v) = value else {
        return Err(format!("{label} must be a string"));
    };
    if let Some(units) = crate::js::string_units(v) {
        return Ok(if units.len() > max {
            crate::js::utf16_string(&units[..max])
        } else {
            v.clone()
        });
    }
    Err(format!("{label} must be a string"))
}

fn id_val(value: Option<&Value>, label: &str) -> Result<Value, String> {
    let result = slice_text_val(value, label, MAX_TEXT)?;
    let empty = match &result {
        Value::String(s) => s.is_empty(),
        _ => crate::js::string_units(&result).is_some_and(|u| u.is_empty()),
    };
    if empty {
        return Err(format!("{label} cannot be empty"));
    }
    Ok(result)
}

fn finite_val(value: Option<&Value>, label: &str, min: f64, max: f64) -> Result<f64, String> {
    let n = value.map(js_num_from_value).unwrap_or(f64::NAN);
    if !n.is_finite() {
        return Err(format!("{label} must be finite"));
    }
    Ok(js_min(max, js_max(min, n)))
}

fn record_val<'a>(value: &'a Value, label: &str) -> Result<&'a Map<String, Value>, String> {
    if is_special_marker(value) {
        return Err(format!("{label} must be an object"));
    }
    value
        .as_object()
        .ok_or_else(|| format!("{label} must be an object"))
}

fn list_val<'a>(value: Option<&'a Value>, label: &str) -> Result<&'a [Value], String> {
    let Some(v) = value else {
        return Err(format!("{label} must be a list"));
    };
    let Some(arr) = v.as_array() else {
        return Err(format!("{label} must be a list"));
    };
    if arr.len() > MAX_ITEMS {
        return Err(format!("{label} has too many entries"));
    }
    Ok(arr)
}

fn is_hex_color(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 4 && b.len() <= 9 && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

/// Port of `asBrowserChromePopupAnchor` (`src/shared/browser-chrome-popup.ts:142`).
pub fn as_browser_chrome_popup_anchor(value: Value) -> Result<Value, String> {
    let input = record_val(&value, "Popup anchor")?;
    Ok(json!({
        "x": crate::js::number(finite_val(input.get("x"), "Anchor x", -100_000.0, 100_000.0)?),
        "y": crate::js::number(finite_val(input.get("y"), "Anchor y", -100_000.0, 100_000.0)?),
        "width": crate::js::number(finite_val(input.get("width"), "Anchor width", 0.0, 100_000.0)?),
        "height": crate::js::number(finite_val(input.get("height"), "Anchor height", 0.0, 100_000.0)?),
    }))
}

/// Port of `asBrowserChromePopupOpenRequest` (`src/shared/browser-chrome-popup.ts:152`).
pub fn as_browser_chrome_popup_open_request(value: Value) -> Result<Value, String> {
    let input = record_val(&value, "Popup request")?;
    let anchor = as_browser_chrome_popup_anchor(
        input
            .get("anchor")
            .cloned()
            .unwrap_or_else(crate::js::undefined),
    )?;
    let model = as_browser_chrome_popup_model(
        input
            .get("model")
            .cloned()
            .unwrap_or_else(crate::js::undefined),
    )?;
    Ok(json!({ "anchor": anchor, "model": model }))
}

/// Port of `asBrowserChromePopupSize` (`src/shared/browser-chrome-popup.ts:157`).
pub fn as_browser_chrome_popup_size(value: Value) -> Result<Value, String> {
    let input = record_val(&value, "Popup size")?;
    Ok(json!({
        "width": crate::js::number(finite_val(input.get("width"), "Popup width", 1.0, 4_000.0)?),
        "height": crate::js::number(finite_val(input.get("height"), "Popup height", 1.0, 4_000.0)?),
    }))
}

/// Port of `asBrowserChromePopupModel` (`src/shared/browser-chrome-popup.ts:165`).
pub fn as_browser_chrome_popup_model(value: Value) -> Result<Value, String> {
    let input = record_val(&value, "Popup model")?;
    let theme = if input.get("theme").and_then(|v| v.as_str()) == Some("light") {
        "light"
    } else {
        "dark"
    };
    let kind = input.get("kind").and_then(|v| v.as_str());
    if kind == Some("extensions") {
        let mut extensions = Vec::new();
        for entry in list_val(input.get("extensions"), "Extensions")? {
            let item = record_val(entry, "Extension")?;
            extensions.push(json!({
                "id": id_val(item.get("id"), "Extension id")?,
                "title": slice_text_val(item.get("title"), "Extension title", MAX_TEXT)?,
                "subtitle": slice_text_val(item.get("subtitle"), "Extension subtitle", MAX_TEXT)?,
                "enabled": item.get("enabled") == Some(&Value::Bool(true)),
                "canOpen": item.get("canOpen") == Some(&Value::Bool(true)),
            }));
        }
        return Ok(json!({
            "kind": "extensions",
            "theme": theme,
            "developerMode": input.get("developerMode") == Some(&Value::Bool(true)),
            "canManage": input.get("canManage") == Some(&Value::Bool(true)),
            "extensions": extensions,
        }));
    }
    if kind == Some("profiles") {
        let mut profiles = Vec::new();
        for entry in list_val(input.get("profiles"), "Profiles")? {
            let item = record_val(entry, "Profile")?;
            let color_val = slice_text_val(item.get("color"), "Profile color", 32)?;
            let color_out = match color_val.as_str() {
                Some(c) if is_hex_color(c) => Value::String(c.to_string()),
                _ => Value::String("#65717b".to_string()),
            };
            let tab_count = js_round(finite_val(
                item.get("tabCount"),
                "Profile tab count",
                0.0,
                100_000.0,
            )?);
            profiles.push(json!({
                "id": id_val(item.get("id"), "Profile id")?,
                "name": slice_text_val(item.get("name"), "Profile name", MAX_TEXT)?,
                "color": color_out,
                "tabCount": crate::js::number(tab_count),
                "isDefault": item.get("isDefault") == Some(&Value::Bool(true)),
                "active": item.get("active") == Some(&Value::Bool(true)),
            }));
        }
        return Ok(json!({
            "kind": "profiles",
            "theme": theme,
            "canManage": input.get("canManage") == Some(&Value::Bool(true)),
            "profiles": profiles,
        }));
    }
    Err("Unknown browser popup kind".to_string())
}

/// Port of `asBrowserChromePopupAction` (`src/shared/browser-chrome-popup.ts:208`).
pub fn as_browser_chrome_popup_action(value: Value) -> Result<Value, String> {
    let input = record_val(&value, "Popup action")?;
    let action_type = input.get("type").and_then(|v| v.as_str());
    match action_type {
        Some("extension-open") => Ok(json!({
            "type": "extension-open",
            "id": id_val(input.get("id"), "Extension id")?,
        })),
        Some("extension-toggle") => Ok(json!({
            "type": "extension-toggle",
            "id": id_val(input.get("id"), "Extension id")?,
            "enabled": input.get("enabled") == Some(&Value::Bool(true)),
        })),
        Some("profile-select") => Ok(json!({
            "type": "profile-select",
            "id": id_val(input.get("id"), "Profile id")?,
        })),
        Some(t @ ("extension-load-unpacked" | "profile-create" | "open-settings")) => {
            Ok(json!({ "type": t }))
        }
        _ => Err("Unknown browser popup action".to_string()),
    }
}

/// Port of `browserChromePopupActionDismisses` (`src/shared/browser-chrome-popup.ts:227`).
pub fn browser_chrome_popup_action_dismisses(action: Value) -> Result<bool, String> {
    if action.is_null() || crate::js::is_undefined(&action) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    let Some(obj) = action.as_object() else {
        return Ok(true);
    };
    Ok(obj.get("type").and_then(|v| v.as_str()) != Some("extension-toggle"))
}

fn prop_num(v: &Value, key: &str) -> Result<f64, String> {
    if v.is_null() || crate::js::is_undefined(v) {
        return Err(format!(
            "TypeError: Cannot read properties of null/undefined (reading '{key}')"
        ));
    }
    Ok(v.get(key).map(js_num_from_value).unwrap_or(f64::NAN))
}

/// Port of `browserChromePopupBounds` (`src/shared/browser-chrome-popup.ts:236`).
pub fn browser_chrome_popup_bounds(
    anchor: Value,
    card: Value,
    content: Value,
    gap: Option<f64>,
) -> Result<Value, String> {
    let gap = gap.unwrap_or(6.0);
    let ax = prop_num(&anchor, "x")?;
    let ay = prop_num(&anchor, "y")?;
    let aw = prop_num(&anchor, "width")?;
    let ah = prop_num(&anchor, "height")?;
    let cw = prop_num(&card, "width")?;
    let ch = prop_num(&card, "height")?;
    let cont_w = prop_num(&content, "width")?;
    let cont_h = prop_num(&content, "height")?;

    let gutter = BROWSER_CHROME_POPUP_GUTTER;
    let edge = 4.0;
    let max_card_width = js_max(1.0, cont_w - edge * 2.0);
    let card_width = js_min(js_round(cw), max_card_width);
    let below = cont_h - (ay + ah + gap) - edge;
    let above = ay - gap - edge;
    let place_above = ch > below && above > below;
    let room = js_max(1.0, if place_above { above } else { below });
    let card_height = js_min(js_round(ch), room);
    let mut card_x = js_round(ax + aw - card_width);
    card_x = js_min(js_max(edge, card_x), cont_w - edge - card_width);
    let card_y = js_round(if place_above {
        ay - gap - card_height
    } else {
        ay + ah + gap
    });

    Ok(json!({
        "x": crate::js::number(card_x - gutter),
        "y": crate::js::number(card_y - gutter),
        "width": crate::js::number(card_width + gutter * 2.0),
        "height": crate::js::number(card_height + gutter * 2.0),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_popup_models_and_actions() {
        let anchor = as_browser_chrome_popup_anchor(json!({
            "x": 10, "y": 20, "width": 32, "height": 28
        }))
        .unwrap();
        assert_eq!(anchor["x"], 10);
        assert!(as_browser_chrome_popup_anchor(json!({"x": "bad"})).is_err());

        let model = as_browser_chrome_popup_model(json!({
            "kind": "profiles",
            "theme": "light",
            "profiles": [{"id": "p1", "name": "Work", "color": "nope", "tabCount": 2.6}]
        }))
        .unwrap();
        assert_eq!(model["profiles"][0]["color"], "#65717b");
        assert_eq!(model["profiles"][0]["tabCount"], 3);

        let toggle =
            as_browser_chrome_popup_action(json!({"type": "extension-toggle", "id": "e1"}))
                .unwrap();
        assert!(!browser_chrome_popup_action_dismisses(toggle).unwrap());
        let open = as_browser_chrome_popup_action(json!({"type": "profile-create"})).unwrap();
        assert!(browser_chrome_popup_action_dismisses(open).unwrap());
    }

    #[test]
    fn computes_flipped_and_clamped_bounds() {
        let b = browser_chrome_popup_bounds(
            json!({"x": 10, "y": 550, "width": 30, "height": 30}),
            json!({"width": 280, "height": 200}),
            json!({"width": 800, "height": 600}),
            Some(8.0),
        )
        .unwrap();
        assert_eq!(b["x"], 4 - 14);
        assert_eq!(b["y"], 342 - 14);
        assert_eq!(b["width"], 280 + 28);
        assert_eq!(b["height"], 200 + 28);
    }
}
