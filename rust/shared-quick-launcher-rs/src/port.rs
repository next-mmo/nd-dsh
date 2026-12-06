//! The Rust port of `src/shared/quick-launcher.ts`.

#![forbid(unsafe_code)]

const MODES: &[&str] = &["popup", "window-launcher", "window"];
const TARGETS: &[&str] = &[
    "launcher",
    "home",
    "kanban",
    "agent",
    "browser",
    "capture-screen",
    "capture-tools",
    "capture-clipboard",
    "extension-view",
    "session",
    "keepalive-view",
    "workspace",
];
const PREFIX: &str = "nd-browser-tab:";

/// Port of `isQuickLauncherShortcutMode` (`src/shared/quick-launcher.ts:21`).
pub fn is_quick_launcher_shortcut_mode(value: serde_json::Value) -> Result<bool, String> {
    Ok(value.as_str().is_some_and(|s| MODES.contains(&s)))
}

/// Port of `resolveShortcutBehavior` (`src/shared/quick-launcher.ts:34`).
pub fn resolve_shortcut_behavior(mode: String) -> Result<serde_json::Value, String> {
    let kind = match mode.as_str() {
        "popup" => "toggle-popup",
        "window-launcher" => "toggle-window-launcher",
        "window" => "toggle-window",
        _ => return Ok(crate::js::undefined()),
    };
    Ok(serde_json::json!({ "kind": kind }))
}

/// Port of `isLauncherHandoffTarget` (`src/shared/quick-launcher.ts:80`).
pub fn is_launcher_handoff_target(value: serde_json::Value) -> Result<bool, String> {
    Ok(value.as_str().is_some_and(|s| TARGETS.contains(&s)))
}

fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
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
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            out.push(((hi << 4) | lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Port of `launcherBrowserTabPayload` (`src/shared/quick-launcher.ts:88`).
pub fn launcher_browser_tab_payload(tab_id: String) -> Result<String, String> {
    Ok(format!("{PREFIX}{}", encode_uri_component(&tab_id)))
}

/// Port of `launcherBrowserTabId` (`src/shared/quick-launcher.ts:92`).
pub fn launcher_browser_tab_id(text: Option<String>) -> Result<serde_json::Value, String> {
    let Some(t) = text else {
        return Ok(serde_json::Value::Null);
    };
    let Some(rest) = t.strip_prefix(PREFIX) else {
        return Ok(serde_json::Value::Null);
    };
    Ok(match decode_uri_component(rest).filter(|s| !s.is_empty()) {
        Some(s) => serde_json::Value::String(s),
        None => serde_json::Value::Null,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_tab_payload() {
        let p = launcher_browser_tab_payload("tab 1/a".into()).unwrap();
        assert_eq!(
            launcher_browser_tab_id(Some(p)).unwrap(),
            serde_json::json!("tab 1/a")
        );
        assert_eq!(
            launcher_browser_tab_id(Some("nd-browser-tab:%ZZ".into())).unwrap(),
            serde_json::Value::Null
        );
    }
}
