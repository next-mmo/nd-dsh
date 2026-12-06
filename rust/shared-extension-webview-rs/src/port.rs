//! The Rust port of `src/shared/extension-webview.ts`.

#![forbid(unsafe_code)]

use serde_json::Value;

const ND_WEBVIEW_BRIDGE_PROTOCOL: &str = "nd.webview/1";
const ND_WEBVIEW_URL_SCHEME: &str = "nd-extension-ui";

fn is_undefined_marker(v: &Value) -> bool {
    matches!(v, Value::Object(map) if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)))
}

fn prop<'a>(obj: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a Value> {
    obj.get(key).filter(|v| !is_undefined_marker(v))
}

fn is_str(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_plain_object(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_))) && v.is_some_and(|val| !is_undefined_marker(val))
}

fn is_theme(v: Option<&Value>) -> bool {
    matches!(is_str(v), Some("light" | "dark"))
}

/// Port of `isNdWebViewBridgeMessage` (`src/shared/extension-webview.ts:199`).
pub fn is_nd_web_view_bridge_message(value: serde_json::Value) -> Result<bool, String> {
    let Value::Object(map) = value else {
        return Ok(false);
    };
    if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)) {
        return Ok(false);
    }
    let Some(kind) = is_str(prop(&map, "kind")) else {
        return Ok(false);
    };
    let ok = match kind {
        "nd-webview:ready" | "nd-webview:live-stop" => true,
        "nd-webview:hello" => {
            is_str(prop(&map, "protocol")) == Some(ND_WEBVIEW_BRIDGE_PROTOCOL)
                && is_str(prop(&map, "extensionId")).is_some()
                && is_str(prop(&map, "viewId")).is_some()
                && is_theme(prop(&map, "theme"))
        }
        "nd-webview:theme" => {
            is_str(prop(&map, "protocol")) == Some(ND_WEBVIEW_BRIDGE_PROTOCOL)
                && is_theme(prop(&map, "theme"))
        }
        "nd-webview:invoke" => {
            is_str(prop(&map, "requestId")).is_some_and(|id| utf16_len(id) <= 128)
                && is_plain_object(prop(&map, "input"))
        }
        "nd-webview:result" => {
            is_str(prop(&map, "requestId")).is_some_and(|id| utf16_len(id) <= 128)
                && matches!(prop(&map, "ok"), Some(Value::Bool(_)))
        }
        "nd-webview:live-start" => {
            let lesson_ok =
                is_str(prop(&map, "lessonContext")).is_some_and(|s| utf16_len(s) <= 12_000);
            let lang_ok = match prop(&map, "language") {
                None => true,
                Some(v) => matches!(v.as_str(), Some("en" | "km")),
            };
            let model_ok = match prop(&map, "model") {
                None => true,
                Some(v) => v.as_str().is_some_and(|s| utf16_len(s) <= 128),
            };
            let voice_ok = match prop(&map, "voice") {
                None => true,
                Some(v) => v.as_str().is_some_and(|s| utf16_len(s) <= 64),
            };
            let tools_ok = match prop(&map, "tools") {
                None => true,
                Some(Value::Array(items)) => items.len() <= 8,
                Some(_) => false,
            };
            lesson_ok && lang_ok && model_ok && voice_ok && tools_ok
        }
        "nd-webview:live-send-text" => {
            is_str(prop(&map, "text")).is_some_and(|s| !s.is_empty() && utf16_len(s) <= 16_000)
        }
        "nd-webview:live-mute" => matches!(prop(&map, "muted"), Some(Value::Bool(_))),
        "nd-webview:live-tool-result" => {
            is_str(prop(&map, "id")).is_some_and(|s| !s.is_empty() && utf16_len(s) <= 128)
                && is_str(prop(&map, "name")).is_some_and(|s| !s.is_empty() && utf16_len(s) <= 64)
                && is_plain_object(prop(&map, "response"))
        }
        "nd-webview:live-state" => matches!(
            is_str(prop(&map, "status")),
            Some("connecting" | "live" | "muted" | "ended" | "error")
        ),
        "nd-webview:live-transcript" => {
            matches!(is_str(prop(&map, "role")), Some("user" | "teacher"))
                && is_str(prop(&map, "text")).is_some()
                && matches!(prop(&map, "final"), Some(Value::Bool(_)))
        }
        "nd-webview:live-level" => prop(&map, "level")
            .and_then(Value::as_f64)
            .is_some_and(|n| n.is_finite() && (0.0..=1.0).contains(&n)),
        "nd-webview:live-tool-call" => {
            is_str(prop(&map, "id")).is_some_and(|s| utf16_len(s) <= 128)
                && is_str(prop(&map, "name")).is_some_and(|s| utf16_len(s) <= 64)
                && is_plain_object(prop(&map, "args"))
        }
        "nd-webview:phone-audio-state" | "nd-webview:phone-input-state" => {
            is_plain_object(prop(&map, "state"))
        }
        _ => false,
    };
    Ok(ok)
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
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

/// Port of `webviewAssetUrl` (`src/shared/extension-webview.ts:277`).
pub fn webview_asset_url(
    token: String,
    package_id: String,
    package_path: String,
) -> Result<String, String> {
    let path = package_path
        .split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/");
    Ok(format!(
        "{ND_WEBVIEW_URL_SCHEME}://{token}/{package_id}/{path}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_webview_bridge_messages() {
        assert_eq!(
            is_nd_web_view_bridge_message(json!({ "kind": "nd-webview:ready" })),
            Ok(true)
        );
        assert_eq!(
            is_nd_web_view_bridge_message(json!({
                "kind": "nd-webview:hello",
                "protocol": "nd.webview/1",
                "extensionId": "nd.demo",
                "viewId": "main",
                "context": { "kind": "personal" },
                "theme": "dark"
            })),
            Ok(true)
        );
        assert_eq!(
            is_nd_web_view_bridge_message(json!({
                "kind": "nd-webview:live-level",
                "level": 0.5
            })),
            Ok(true)
        );
        assert_eq!(
            is_nd_web_view_bridge_message(json!({
                "kind": "nd-webview:live-level",
                "level": 1.5
            })),
            Ok(false)
        );
        assert_eq!(
            is_nd_web_view_bridge_message(json!({ "kind": "unknown" })),
            Ok(false)
        );
    }

    #[test]
    fn builds_encoded_webview_asset_urls() {
        assert_eq!(
            webview_asset_url("tok-1".into(), "nd.demo".into(), "ui/my page.html".into()),
            Ok("nd-extension-ui://tok-1/nd.demo/ui/my%20page.html".to_string())
        );
    }
}
