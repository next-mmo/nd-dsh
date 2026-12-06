//! The Rust port of `src/shared/shortcuts.ts`.

#![forbid(unsafe_code)]

use crate::js;

const SHORTCUT_IDS: &[(&str, &str)] = &[
    ("quickLauncher", "Quick launcher"),
    ("areaCapture", "Capture area"),
    ("fullCapture", "Capture full screen"),
    ("delayedCapture", "Capture full screen after a delay"),
];

const MODIFIER_FIELDS: &[(&str, &str)] = &[
    ("commandOrControl", "CommandOrControl"),
    ("control", "Control"),
    ("alt", "Alt"),
    ("shift", "Shift"),
    ("super", "Super"),
];

fn modifier_alias(lower: &str) -> Option<&'static str> {
    match lower {
        "commandorcontrol" | "cmdorctrl" | "command" | "cmd" => Some("commandOrControl"),
        "control" | "ctrl" => Some("control"),
        "alt" | "option" => Some("alt"),
        "shift" => Some("shift"),
        "super" | "meta" => Some("super"),
        _ => None,
    }
}

fn named_key(code: &str) -> Option<&'static str> {
    match code {
        "Space" => Some("Space"),
        "Tab" => Some("Tab"),
        "Enter" | "NumpadEnter" => Some("Enter"),
        "Escape" => Some("Escape"),
        "Backspace" => Some("Backspace"),
        "Delete" => Some("Delete"),
        "Insert" => Some("Insert"),
        "Home" => Some("Home"),
        "End" => Some("End"),
        "PageUp" => Some("PageUp"),
        "PageDown" => Some("PageDown"),
        "ArrowUp" => Some("Up"),
        "ArrowDown" => Some("Down"),
        "ArrowLeft" => Some("Left"),
        "ArrowRight" => Some("Right"),
        "PrintScreen" => Some("PrintScreen"),
        "Minus" => Some("Minus"),
        "Equal" => Some("Equal"),
        "Comma" => Some("Comma"),
        "Period" => Some("Period"),
        "Slash" => Some("Slash"),
        "Backslash" => Some("Backslash"),
        "Backquote" => Some("Backquote"),
        "Semicolon" => Some("Semicolon"),
        "Quote" => Some("Quote"),
        "MediaPlayPause" => Some("MediaPlayPause"),
        "MediaStop" => Some("MediaStop"),
        "MediaTrackNext" => Some("MediaNextTrack"),
        "MediaTrackPrevious" => Some("MediaPreviousTrack"),
        "AudioVolumeUp" => Some("VolumeUp"),
        "AudioVolumeDown" => Some("VolumeDown"),
        "AudioVolumeMute" => Some("VolumeMute"),
        _ => None,
    }
}

fn key_from_code(code: &str) -> Option<String> {
    if let Some(n) = named_key(code) {
        return Some(n.into());
    }
    if let Some(c) = code.strip_prefix("Key")
        && c.len() == 1
        && c.as_bytes()[0].is_ascii_uppercase()
    {
        return Some(c.into());
    }
    if let Some(d) = code.strip_prefix("Digit")
        && d.len() == 1
        && d.as_bytes()[0].is_ascii_digit()
    {
        return Some(d.into());
    }
    if let Some(f) = code.strip_prefix('F')
        && let Ok(n) = f.parse::<u8>()
        && (1..=24).contains(&n)
        && !f.starts_with('0')
    {
        return Some(format!("F{n}"));
    }
    None
}

fn is_valid_key_token(tok: &str) -> bool {
    if tok.len() == 1
        && (tok.as_bytes()[0].is_ascii_uppercase() || tok.as_bytes()[0].is_ascii_digit())
    {
        return true;
    }
    if let Some(f) = tok.strip_prefix('F')
        && let Ok(n) = f.parse::<u8>()
        && (1..=24).contains(&n)
        && !f.starts_with('0')
    {
        return true;
    }
    matches!(
        tok,
        "Space"
            | "Tab"
            | "Enter"
            | "Escape"
            | "Backspace"
            | "Delete"
            | "Insert"
            | "Home"
            | "End"
            | "PageUp"
            | "PageDown"
            | "Up"
            | "Down"
            | "Left"
            | "Right"
            | "PrintScreen"
            | "Minus"
            | "Equal"
            | "Comma"
            | "Period"
            | "Slash"
            | "Backslash"
            | "Backquote"
            | "Semicolon"
            | "Quote"
            | "MediaPlayPause"
            | "MediaStop"
            | "MediaNextTrack"
            | "MediaPreviousTrack"
            | "VolumeUp"
            | "VolumeDown"
            | "VolumeMute"
    )
}

fn is_self_sufficient(key: &str) -> bool {
    if let Some(f) = key.strip_prefix('F')
        && let Ok(n) = f.parse::<u8>()
        && (1..=24).contains(&n)
        && !f.starts_with('0')
    {
        return true;
    }
    matches!(
        key,
        "MediaPlayPause"
            | "MediaStop"
            | "MediaNextTrack"
            | "MediaPreviousTrack"
            | "VolumeUp"
            | "VolumeDown"
            | "VolumeMute"
    )
}

fn display_key(key: &str) -> &str {
    match key {
        "Escape" => "Esc",
        "Delete" => "Del",
        "Insert" => "Ins",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "Minus" => "-",
        "Equal" => "=",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "Backslash" => "\\",
        "Backquote" => "`",
        "Semicolon" => ";",
        "Quote" => "'",
        "PrintScreen" => "PrtScn",
        "MediaPlayPause" => "Media Play",
        "MediaStop" => "Media Stop",
        "MediaNextTrack" => "Media Next",
        "MediaPreviousTrack" => "Media Previous",
        "VolumeUp" => "Volume Up",
        "VolumeDown" => "Volume Down",
        "VolumeMute" => "Volume Mute",
        _ => key,
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn truthy(v: Option<&serde_json::Value>) -> bool {
    match v {
        None | Some(serde_json::Value::Null) => false,
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::String(s)) => !s.is_empty(),
        Some(serde_json::Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(o) if js::is_undefined(o) => false,
        Some(serde_json::Value::Object(o)) if o.len() == 1 && o.contains_key("$num") => {
            !matches!(o["$num"].as_str(), Some("NaN" | "-0"))
        }
        Some(_) => true,
    }
}

fn check_obj<'a>(
    v: &'a serde_json::Value,
    prop: &str,
) -> Result<&'a serde_json::Map<String, serde_json::Value>, String> {
    if v.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{prop}')"
        ));
    }
    if js::is_undefined(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{prop}')"
        ));
    }
    Ok(v.as_object().unwrap_or_else(|| {
        static EMPTY: std::sync::OnceLock<serde_json::Map<String, serde_json::Value>> =
            std::sync::OnceLock::new();
        EMPTY.get_or_init(serde_json::Map::new)
    }))
}

/// Port of `isGlobalShortcutId` (`src/shared/shortcuts.ts:23`).
pub fn is_global_shortcut_id(value: serde_json::Value) -> Result<bool, String> {
    Ok(value
        .as_str()
        .is_some_and(|s| SHORTCUT_IDS.iter().any(|(id, _)| *id == s)))
}

/// Port of `isCaptureDelaySeconds` (`src/shared/shortcuts.ts:49`).
pub fn is_capture_delay_seconds(value: serde_json::Value) -> Result<bool, String> {
    Ok(js::as_number(&value).is_some_and(|n| n == 3.0 || n == 5.0 || n == 10.0))
}

/// Port of `asShortcutPlatform` (`src/shared/shortcuts.ts:56`).
pub fn as_shortcut_platform(value: serde_json::Value) -> Result<String, String> {
    Ok(match value.as_str() {
        Some("darwin") => "darwin".into(),
        Some("win32") => "win32".into(),
        _ => "linux".into(),
    })
}

/// Port of `chordFromKeyboardEvent` (`src/shared/shortcuts.ts:175`).
pub fn chord_from_keyboard_event(
    event: serde_json::Value,
    platform: String,
) -> Result<Option<serde_json::Value>, String> {
    let o = check_obj(&event, "code")?;
    let Some(key) = o
        .get("code")
        .and_then(serde_json::Value::as_str)
        .and_then(key_from_code)
    else {
        return Ok(None);
    };
    let darwin = platform == "darwin";
    let ctrl = o.get("ctrlKey").cloned().unwrap_or_else(js::undefined);
    let meta = o.get("metaKey").cloned().unwrap_or_else(js::undefined);
    let alt = o.get("altKey").cloned().unwrap_or_else(js::undefined);
    let shift = o.get("shiftKey").cloned().unwrap_or_else(js::undefined);
    Ok(Some(serde_json::json!({
        "commandOrControl": if darwin { meta.clone() } else { ctrl.clone() },
        "control": if darwin { ctrl } else { serde_json::Value::Bool(false) },
        "alt": alt,
        "shift": shift,
        "super": if darwin { serde_json::Value::Bool(false) } else { meta },
        "key": key,
    })))
}

fn truthy_field(
    v: &serde_json::Value,
    o: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> bool {
    (v.is_array() && key == "shift") || truthy(o.get(key))
}

/// Port of `serializeChord` (`src/shared/shortcuts.ts:190`).
pub fn serialize_chord(chord: serde_json::Value) -> Result<String, String> {
    let o = check_obj(&chord, "commandOrControl")?;
    let mut parts: Vec<String> = MODIFIER_FIELDS
        .iter()
        .filter(|(f, _)| truthy_field(&chord, o, f))
        .map(|(_, tok)| (*tok).to_string())
        .collect();
    parts.push(
        o.get("key")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string(),
    );
    Ok(parts.join("+"))
}

/// Port of `parseAccelerator` (`src/shared/shortcuts.ts:197`).
pub fn parse_accelerator(accelerator: String) -> Result<Option<serde_json::Value>, String> {
    let text = js_trim(&accelerator);
    if text.is_empty() {
        return Ok(None);
    }
    let (mut cmd, mut ctrl, mut alt, mut shift, mut sup) = (false, false, false, false, false);
    let mut key: Option<String> = None;
    for raw in text.split('+') {
        let part = js_trim(raw);
        if part.is_empty() {
            return Ok(None);
        }
        if let Some(m) = modifier_alias(&part.to_lowercase()) {
            match m {
                "commandOrControl" => cmd = true,
                "control" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                "super" => sup = true,
                _ => {}
            }
            continue;
        }
        let canonical =
            key_from_code(part).or_else(|| is_valid_key_token(part).then(|| part.to_string()));
        let Some(c) = canonical else {
            return Ok(None);
        };
        if key.is_some() {
            return Ok(None);
        }
        key = Some(c);
    }
    let Some(k) = key else {
        return Ok(None);
    };
    Ok(Some(
        serde_json::json!({ "commandOrControl": cmd, "control": ctrl, "alt": alt, "shift": shift, "super": sup, "key": k }),
    ))
}

/// Port of `modifierCount` (`src/shared/shortcuts.ts:219`).
pub fn modifier_count(chord: serde_json::Value) -> Result<f64, String> {
    let o = check_obj(&chord, "commandOrControl")?;
    Ok(MODIFIER_FIELDS
        .iter()
        .filter(|(f, _)| truthy_field(&chord, o, f))
        .count() as f64)
}

fn os_reserved(
    o: &serde_json::Map<String, serde_json::Value>,
    platform: &str,
    accel: &str,
) -> Option<String> {
    if truthy(o.get("super")) && platform != "darwin" {
        return Some(if platform == "win32" {
            "Windows reserves Win+key combinations for the shell (Win+L locks, Win+D shows the desktop, Win+Shift+S captures the screen).".into()
        } else {
            "Your desktop shell reserves Super+key combinations (Super locks the screen, Super opens the overview).".into()
        });
    }
    let key = o
        .get("key")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if platform == "linux"
        && truthy(o.get("commandOrControl"))
        && truthy(o.get("alt"))
        && !truthy(o.get("shift"))
        && !truthy(o.get("super"))
        && let Some(f) = key.strip_prefix('F')
        && let Ok(n) = f.parse::<u8>()
        && (1..=12).contains(&n)
        && !f.starts_with('0')
    {
        return Some("Ctrl+Alt+F1\u{2026}F12 switches virtual consoles.".into());
    }
    let owner = match platform {
        "darwin" => match accel {
            "CommandOrControl+Space" => Some("Spotlight"),
            "CommandOrControl+Tab" => Some("the app switcher"),
            "CommandOrControl+Shift+Tab" => Some("the reverse app switcher"),
            "CommandOrControl+Alt+Space" => Some("the Finder search window"),
            "CommandOrControl+Shift+3" => Some("full-screen capture"),
            "CommandOrControl+Shift+4" => Some("selection capture"),
            "CommandOrControl+Shift+5" => Some("the screenshot toolbar"),
            "CommandOrControl+Alt+Escape" => Some("Force Quit Applications"),
            "CommandOrControl+Control+Q" => Some("screen lock"),
            "CommandOrControl+Alt+D" => Some("showing and hiding the Dock"),
            "Control+Up" => Some("Mission Control"),
            "Control+Down" => Some("Application Windows"),
            "Control+Left" => Some("the space on the left"),
            "Control+Right" => Some("the space on the right"),
            _ => None,
        },
        "win32" => match accel {
            "CommandOrControl+Alt+Delete" => Some("the Windows secure sign-in screen"),
            "CommandOrControl+Shift+Escape" => Some("Task Manager"),
            "Alt+F4" => Some("closing the foreground window"),
            "PrintScreen" => Some("the Windows screenshot key"),
            "Alt+PrintScreen" => Some("copying the active window to the clipboard"),
            _ => None,
        },
        _ => match accel {
            "CommandOrControl+Alt+T" => Some("opening a terminal"),
            "CommandOrControl+Alt+Delete" => Some("the session logout prompt"),
            "CommandOrControl+Alt+Up"
            | "CommandOrControl+Alt+Down"
            | "CommandOrControl+Alt+Left"
            | "CommandOrControl+Alt+Right" => Some("workspace switching"),
            "PrintScreen" => Some("the desktop screenshot action"),
            "Alt+PrintScreen" => Some("the window screenshot action"),
            "Shift+PrintScreen" => Some("the region screenshot action"),
            _ => None,
        },
    };
    owner.map(|who| format!("The operating system reserves this key for {who}."))
}

/// Port of `findShortcutConflict` (`src/shared/shortcuts.ts:351`).
pub fn find_shortcut_conflict(
    chord: serde_json::Value,
    platform: String,
    taken: Option<serde_json::Value>,
) -> Result<Option<serde_json::Value>, String> {
    let o = check_obj(&chord, "key")?;
    let key = o
        .get("key")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if !is_valid_key_token(key) {
        return Ok(Some(
            serde_json::json!({ "code": "unsupported", "message": "ND cannot bind that key." }),
        ));
    }
    let accel = serialize_chord(chord.clone())?;
    if let Some(msg) = os_reserved(o, &platform, &accel) {
        return Ok(Some(
            serde_json::json!({ "code": "os-reserved", "message": msg }),
        ));
    }
    let primary = truthy(o.get("commandOrControl")) || truthy(o.get("control"));
    if primary && truthy(o.get("alt")) && !truthy(o.get("shift")) && key == "E" {
        return Ok(Some(
            serde_json::json!({ "code": "nd-reserved", "message": "ND already uses this key for element inspect, which only runs while ND is focused." }),
        ));
    }
    if primary && key == "K" && !truthy(o.get("alt")) && !truthy(o.get("shift")) {
        return Ok(Some(
            serde_json::json!({ "code": "nd-reserved", "message": "ND already uses this key to open its in-app launcher." }),
        ));
    }
    if !is_self_sufficient(key)
        && MODIFIER_FIELDS
            .iter()
            .filter(|(f, _)| truthy(o.get(*f)))
            .count()
            < 2
    {
        return Ok(Some(
            serde_json::json!({ "code": "insufficient-modifiers", "message": "A global key needs at least two modifiers. With fewer, ND would swallow keystrokes in every other app." }),
        ));
    }
    if let Some(to) = taken.as_ref().and_then(serde_json::Value::as_object)
        && let Some((_, label)) = SHORTCUT_IDS
            .iter()
            .find(|(id, _)| to.get(*id).and_then(serde_json::Value::as_str) == Some(accel.as_str()))
    {
        return Ok(Some(
            serde_json::json!({ "code": "duplicate", "message": format!("ND already uses this key for {label}.") }),
        ));
    }
    Ok(None)
}

/// Port of `describeChord` (`src/shared/shortcuts.ts:407`).
pub fn describe_chord(chord: serde_json::Value, platform: String) -> Result<String, String> {
    let o = check_obj(&chord, "control")?;
    let key = o
        .get("key")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if platform == "darwin" {
        let mut mods = String::new();
        if truthy(o.get("control")) {
            mods.push('⌃');
        }
        if truthy(o.get("alt")) {
            mods.push('⌥');
        }
        if truthy_field(&chord, o, "shift") {
            mods.push('⇧');
        }
        if truthy(o.get("commandOrControl")) {
            mods.push('⌘');
        }
        let k = if key == "Enter" {
            "Return"
        } else {
            display_key(key)
        };
        return Ok(if mods.is_empty() {
            k.into()
        } else {
            format!("{mods} {k}")
        });
    }
    let mut parts = Vec::new();
    if truthy(o.get("control")) || truthy(o.get("commandOrControl")) {
        parts.push("Ctrl");
    }
    if truthy(o.get("alt")) {
        parts.push("Alt");
    }
    if truthy_field(&chord, o, "shift") {
        parts.push("Shift");
    }
    if truthy(o.get("super")) {
        parts.push("Win");
    }
    parts.push(display_key(key));
    Ok(parts.join("+"))
}

/// Port of `describeAccelerator` (`src/shared/shortcuts.ts:427`).
pub fn describe_accelerator(accelerator: String, platform: String) -> Result<String, String> {
    match parse_accelerator(accelerator.clone())? {
        Some(chord) => describe_chord(chord, platform),
        None => Ok(accelerator),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_checks_shortcuts() {
        let c = parse_accelerator("CmdOrCtrl+Alt+A".into())
            .unwrap()
            .unwrap();
        assert_eq!(
            serialize_chord(c.clone()).unwrap(),
            "CommandOrControl+Alt+A"
        );
        assert!(
            find_shortcut_conflict(c.clone(), "win32".into(), None)
                .unwrap()
                .is_none()
        );
        assert_eq!(describe_chord(c, "win32".into()).unwrap(), "Ctrl+Alt+A");
    }
}
