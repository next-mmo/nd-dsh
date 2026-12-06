//! The Rust port of `src/shared/extension-package.ts`.

#![forbid(unsafe_code)]

use crate::utf16;
use serde_json::{Map, Value, json};
use std::collections::HashSet;

const ND_EXTENSION_PROTOCOL: &str = "nd.extension/1";
const ND_EXTENSION_API_VERSION: i64 = 1;
const ND_CONTEXT_KINDS: [&str; 3] = ["personal", "company", "project"];
const SEMVER_PARTS: usize = 3;

const ND_EXTENSION_PERMISSIONS: &[&str] = &[
    "security.read",
    "notes.read",
    "notes.write",
    "capture.screen",
    "capture.area",
    "capture.read",
    "clipboard.read",
    "clipboard.write",
    "browser.navigate",
    "browser.openExternal",
    "chat.compose",
    "media.download",
    "translate.history",
    "os.launch",
    "os.wallpaper.write",
    "process.read",
    "process.quit",
    "vault.read",
    "vault.write",
    "accountmgt.read",
    "accountmgt.write",
    "access.read",
    "access.write",
    "tictactoe.read",
    "tictactoe.write",
    "wizardchess.read",
    "wizardchess.write",
    "minibrowser.read",
    "minibrowser.write",
    "payguard.read",
    "payguard.write",
    "disk.read",
    "disk.write",
    "apistudio.read",
    "apistudio.write",
    "apistudio.execute",
    "chat.start",
    "workflow.read",
    "computer.read",
    "ninerouter.read",
    "ninerouter.write",
    "emulator.read",
    "emulator.write",
    "ostoolkit.read",
    "ostoolkit.write",
    "tutor.read",
    "tutor.write",
    "live.voice",
    "phoneaudio.read",
    "phoneaudio.write",
    "phoneinput.read",
    "phoneinput.write",
    "openspec.read",
    "openspec.write",
    "video-gen.generate",
];

type HostMethodRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    bool,
);

const ALL_CTX: &[&str] = &["personal", "company", "project"];
const PERS_CTX: &[&str] = &["personal"];
const PROJ_CTX: &[&str] = &["project"];

const ND_HOST_METHODS_TABLE: &str = "security.status|View ND Security state|security.read|A|0
note.create|Save a note|notes.write|A|0
note.search|Search notes|notes.read|A|0
note.open|Open a note|notes.read|A|0
note.delete|Delete a note|notes.write|A|0
capture.screen|Capture a display|capture.screen|A|1
capture.area|Capture a screen area|capture.area|A|1
capture.list|List captures|capture.read|A|0
capture.copy|Copy a capture|capture.read|A|0
capture.export|Export a capture|capture.read|A|0
clipboard.read|Read the clipboard|clipboard.read|A|1
clipboard.write|Write the clipboard|clipboard.write|A|0
clipboard.history.list|List recorded clipboard history|clipboard.read|P|1
clipboard.history.get|Read a recorded clipboard entry|clipboard.read|P|1
clipboard.history.pin|Pin or unpin a clipboard history entry|clipboard.read|P|0
clipboard.history.delete|Delete a clipboard history entry|clipboard.read|P|1
clipboard.history.clear|Clear clipboard history|clipboard.read|P|1
clipboard.history.copyAgain|Copy a history entry back to the clipboard|clipboard.write|P|0
vault.list|List saved vault entries|vault.read|P|0
vault.get|Read a vault entry including its secret|vault.read|P|1
vault.create|Save a new vault entry|vault.write|P|0
vault.update|Edit a vault entry|vault.write|P|0
vault.delete|Delete a vault entry|vault.write|P|1
vault.copy|Copy a vault secret to the clipboard|vault.read|P|1
accountmgt.accounts.list|List managed accounts and mailbox links|accountmgt.read|P|1
accountmgt.accounts.create|Create a managed account record|accountmgt.write|P|0
accountmgt.accounts.update|Update a managed account record|accountmgt.write|P|0
accountmgt.accounts.delete|Delete a managed account record|accountmgt.write|P|1
access.accounts.list|List ND Access accounts|access.read|P|1
access.accounts.create|Save an ND Access account|access.write|P|1
access.accounts.update|Update an ND Access account|access.write|P|1
access.accounts.delete|Delete an ND Access account|access.write|P|1
access.mail.inbox|Read a mailbox inbox|access.read|P|1
access.mail.message|Read a mailbox message|access.read|P|1
access.totp.code|Generate a 2FA code|access.read|P|1
tictactoe.stats.get|Read the 3D Tic-Tac-Toe scoreboard|tictactoe.read|P|0
tictactoe.stats.record|Record a 3D Tic-Tac-Toe result|tictactoe.write|P|0
tictactoe.stats.reset|Reset the 3D Tic-Tac-Toe scoreboard|tictactoe.write|P|0
wizardchess.stats.get|Read the Wizard Chess 3D scoreboard|wizardchess.read|P|0
wizardchess.stats.record|Record a Wizard Chess 3D result|wizardchess.write|P|0
wizardchess.stats.reset|Reset the Wizard Chess 3D scoreboard|wizardchess.write|P|0
minibrowser.session.list|List the Mini ND Browser session|minibrowser.read|P|0
minibrowser.link.list|List Mini ND Browser quick links|minibrowser.read|P|0
minibrowser.tab.open|Open a browser tab in the ND browser|minibrowser.write|P|0
minibrowser.tab.activate|Activate a browser tab in the ND browser|minibrowser.write|P|0
minibrowser.tab.close|Close a browser tab in the ND browser|minibrowser.write|P|0
minibrowser.link.save|Save a quick link for the Mini ND Browser|minibrowser.write|P|0
minibrowser.link.remove|Remove a quick link from the Mini ND Browser|minibrowser.write|P|0
payguard.subscriptions.list|List subscriptions and upcoming renewals|payguard.read|P|0
payguard.subscriptions.create|Add a tracked subscription|payguard.write|P|0
payguard.subscriptions.update|Edit a subscription|payguard.write|P|0
payguard.subscriptions.delete|Delete a subscription|payguard.write|P|0
payguard.subscriptions.markPaid|Mark subscription as paid and advance renewal|payguard.write|P|0
payguard.subscriptions.upcoming|List upcoming renewal charges|payguard.read|P|0
payguard.notifications.test|Send a test OS notification|payguard.write|P|0
disk.volumes.list|List volumes with capacity and free space|disk.read|P|0
disk.scan.start|Start a disk usage scan of a folder|disk.read|P|1
disk.scan.status|Read disk scan progress and results|disk.read|P|1
disk.scan.cancel|Cancel a running disk scan|disk.read|P|0
disk.trash.move|Move a scanned item to the trash|disk.write|P|1
disk.reveal|Reveal a scanned item in Finder or Explorer|disk.read|P|0
apistudio.workspace.get|Read the API Studio workspace|apistudio.read|P|1
apistudio.workspace.save|Save the API Studio workspace|apistudio.write|P|1
apistudio.spec.list|List imported API specifications|apistudio.read|P|1
apistudio.spec.read|Read an imported API specification|apistudio.read|P|1
apistudio.spec.import|Import an API specification|apistudio.write|P|1
apistudio.spec.delete|Delete an imported API specification|apistudio.write|P|1
apistudio.request.execute|Send an HTTP request for API Studio|apistudio.execute|P|1
browser.openUrl|Open a website|browser.navigate|A|0
skill.compose|Prepare a skill request in ND chat|chat.compose|A|0
video-gen.models|List ND Video Gen models|video-gen.generate|P|0
video-gen.generate|Generate ND Video Gen scene settings|video-gen.generate|P|1
browser.translate|Translate text in the ND browser|browser.navigate|A|0
browser.translate.history|Read translation history|translate.history|A|0
browser.translate.history.clear|Clear translation history|translate.history|A|0
browser.search|Search the web|browser.navigate|A|0
browser.openExternal|Open in the system browser|browser.openExternal|A|0
media.download.current|Read the active YouTube video|media.download|P|1
media.download.status|Read downloader setup and downloads|media.download|P|0
media.download.prepare|Set up the media downloader tools|media.download|P|1
media.download.start|Download a YouTube video or audio|media.download|P|1
media.download.cancel|Cancel a media download|media.download|P|0
media.download.reveal|Show a downloaded media file|media.download|P|0
os.openTarget|Open an app, file, or folder|os.launch|A|0
os.wallpaper.chooseAndSet|Choose and set desktop wallpaper|os.wallpaper.write|P|1
os.wallpaper.next|Cycle to next wallpaper|os.wallpaper.write|P|1
os.wallpaper.previous|Cycle to previous wallpaper|os.wallpaper.write|P|1
os.wallpaper.random|Set random wallpaper|os.wallpaper.write|P|1
os.wallpaper.folders.list|List linked wallpaper folders and play sources|os.wallpaper.write|P|0
os.wallpaper.folders.add|Link a wallpaper folder|os.wallpaper.write|P|0
os.wallpaper.folders.remove|Remove a linked wallpaper folder|os.wallpaper.write|P|0
os.wallpaper.playSources.set|Choose which folders and collections rotation plays|os.wallpaper.write|P|0
os.wallpaper.status|Read wallpaper status and library|os.wallpaper.write|P|0
os.wallpaper.thumbnails|Render wallpaper thumbnails|os.wallpaper.write|P|0
os.wallpaper.preview|Preview wallpaper image|os.wallpaper.write|P|0
os.wallpaper.applySelected|Apply selected wallpaper|os.wallpaper.write|P|1
os.wallpaper.links.list|List wallpaper links|os.wallpaper.write|P|0
os.wallpaper.links.add|Save a remote image link|os.wallpaper.write|P|0
os.wallpaper.links.remove|Remove a wallpaper link|os.wallpaper.write|P|0
os.wallpaper.links.apply|Set a linked image as the wallpaper|os.wallpaper.write|P|1
os.wallpaper.links.save|Save a curated link to your own list|os.wallpaper.write|P|0
os.wallpaper.links.next|Play the next saved link as wallpaper|os.wallpaper.write|P|1
os.wallpaper.links.random|Play a random saved link as wallpaper|os.wallpaper.write|P|1
os.wallpaper.collections.list|List wallpaper collections|os.wallpaper.write|P|0
os.wallpaper.collections.create|Create a wallpaper collection|os.wallpaper.write|P|0
os.wallpaper.collections.delete|Delete a wallpaper collection|os.wallpaper.write|P|0
os.wallpaper.collections.add|Save images into collections|os.wallpaper.write|P|0
os.wallpaper.collections.removeEntry|Remove an image from a collection|os.wallpaper.write|P|0
os.wallpaper.collections.apply|Set a collection image as the wallpaper|os.wallpaper.write|P|1
os.wallpaper.collections.next|Play the next image in a collection|os.wallpaper.write|P|1
os.wallpaper.collections.random|Play a random image from a collection|os.wallpaper.write|P|1
os.wallpaper.collections.rotate|Point auto-rotation at a collection|os.wallpaper.write|P|0
os.wallpaper.collections.preview|Preview a collection image|os.wallpaper.write|P|0
os.wallpaper.collections.thumbnails|Render collection thumbnails|os.wallpaper.write|P|0
os.wallpaper.links.preview|Preview a linked image|os.wallpaper.write|P|0
os.wallpaper.links.thumbnails|Render linked image thumbnails|os.wallpaper.write|P|0
os.wallpaper.links.import|Import wallpaper links from a file|os.wallpaper.write|P|0
os.wallpaper.links.export|Export wallpaper links to a file|os.wallpaper.write|P|0
os.wallpaper.bundle.add|Add a link to the ND bundle (dev builds)|os.wallpaper.write|P|1
os.wallpaper.bundle.update|Edit an ND bundle link (dev builds)|os.wallpaper.write|P|1
os.wallpaper.bundle.remove|Remove an ND bundle link (dev builds)|os.wallpaper.write|P|1
process.list|List running processes|process.read|P|0
process.quit|Quit a process|process.quit|P|1
process.forceQuit|Force quit a process|process.quit|P|1
chat.ask|Ask ND|chat.start|A|0
workflow.list|Read repository tasks|workflow.read|J|0
workflow.refresh|Refresh repository tasks|workflow.read|J|0
computer.apps.list|List running apps and windows|computer.read|P|0
computer.app.state|Read a window screenshot and accessibility tree|computer.read|P|1
ninerouter.status|View 9Router runtime status|ninerouter.read|A|0
ninerouter.start|Start 9Router runtime|ninerouter.write|A|0
ninerouter.stop|Stop 9Router runtime|ninerouter.write|A|0
emulator.devices.list|List connected Android devices and emulators|emulator.read|P|0
emulator.devices.connect|Connect to a device via wireless ADB|emulator.write|P|0
emulator.adb.exec|Execute an ADB command on a device|emulator.write|P|1
emulator.screenshot.capture|Capture a device screenshot|emulator.read|P|1
emulator.apk.install|Install an APK on a device|emulator.write|P|1
emulator.scrcpy.start|Start scrcpy screen mirroring|emulator.write|P|0
emulator.scrcpy.stop|Stop scrcpy screen mirroring|emulator.write|P|0
emulator.logcat.read|Read device logcat output|emulator.read|P|0
emulator.input.tap|Tap a device screen coordinate|emulator.write|P|1
emulator.input.swipe|Swipe across a device screen|emulator.write|P|1
emulator.mirror.resume|Resume the embedded MJPEG mirror stream|emulator.read|P|0
ostoolkit.theme.status|Read the current Windows theme and schedule state|ostoolkit.read|P|0
ostoolkit.backends.probe|Probe which theme backends are available|ostoolkit.read|P|0
ostoolkit.schedule.get|Read the day/night theme schedule|ostoolkit.read|P|0
ostoolkit.schedule.save|Save the day/night theme schedule|ostoolkit.write|P|0
ostoolkit.theme.apply|Change the Windows light/dark theme now|ostoolkit.write|P|1
tutor.progress.get|Read ND Tutor progress|tutor.read|P|0
tutor.progress.save|Save ND Tutor progress|tutor.write|P|0
tutor.progress.reset|Reset ND Tutor progress|tutor.write|P|0
phoneaudio.status.get|Read Phone Link audio status, devices, and pairing info|phoneaudio.read|P|0
phoneaudio.session.start|Start the Phone Link server (audio streaming + keyboard) on the local network|phoneaudio.write|P|1
phoneaudio.session.stop|Stop the Phone Link server (audio streaming + keyboard)|phoneaudio.write|P|0
phoneaudio.client.disconnect|Disconnect the active phone audio receiver|phoneaudio.write|P|0
phoneaudio.token.rotate|Rotate the Phone Link pairing URL and code|phoneaudio.write|P|0
phoneaudio.options.set|Update Phone Link capture and interface options|phoneaudio.write|P|0
phoneinput.status.get|Read Phone Link keyboard status and pairing info|phoneinput.read|P|0
phoneinput.session.start|Start the Phone Link server so a paired phone can type into this PC|phoneinput.write|P|1
phoneinput.session.stop|Stop the Phone Link server|phoneinput.write|P|0
phoneinput.client.disconnect|Disconnect the active phone keyboard|phoneinput.write|P|0
phoneinput.token.rotate|Rotate the Phone Link pairing URL and code|phoneinput.write|P|0
phoneinput.options.set|Update Phone Link network interface options|phoneinput.write|P|0
openspec.health|Check OpenSpec Hub availability|openspec.read|P|0
openspec.projects.list|List OpenSpec projects across workspaces|openspec.read|P|0
openspec.roots.list|List user-registered OpenSpec project directories|openspec.read|P|0
openspec.roots.add|Register an OpenSpec project directory|openspec.write|P|1
openspec.roots.remove|Unregister an OpenSpec project directory|openspec.write|P|1
openspec.projects.pick|Choose a project directory with the native picker|openspec.read|P|1
openspec.snapshot.get|Read an OpenSpec project snapshot|openspec.read|P|1
openspec.change.get|Read an OpenSpec change with deltas and tasks|openspec.read|P|1
openspec.spec.get|Read an OpenSpec capability spec|openspec.read|P|1
openspec.doc.get|Read an OpenSpec companion document|openspec.read|P|1
openspec.validation.get|Read OpenSpec validation and doctor findings|openspec.read|P|0
openspec.refresh|Re-scan and re-validate an OpenSpec project|openspec.read|P|0
openspec.tickets.list|List OpenSpec Hub tickets for a project|openspec.read|P|0
openspec.tickets.save|Create or update an OpenSpec Hub ticket|openspec.write|P|0
openspec.tickets.delete|Delete an OpenSpec Hub ticket|openspec.write|P|1
openspec.assistant.status|Read the OpenSpec assistant configuration|openspec.read|P|0
openspec.assistant.models|List ND Router models for the OpenSpec assistant|openspec.read|P|0
openspec.assistant.ask|Ask the OpenSpec assistant (starts a chat job)|openspec.read|P|1
openspec.assistant.poll|Poll an OpenSpec assistant chat job|openspec.read|P|0
openspec.assistant.active.get|Read the OpenSpec assistant default project|openspec.read|P|0
openspec.assistant.active.set|Set the OpenSpec assistant default project|openspec.write|P|0
openspec.actions.list|List pending OpenSpec write proposals|openspec.read|P|0
openspec.actions.approve|Approve and execute an OpenSpec write proposal|openspec.write|P|1
openspec.actions.reject|Reject an OpenSpec write proposal|openspec.write|P|0";

fn find_host_row(id: &str) -> Option<HostMethodRow> {
    for line in ND_HOST_METHODS_TABLE.lines() {
        let mut parts = line.split('|');
        let row_id = parts.next()?;
        if row_id != id {
            continue;
        }
        let title = parts.next()?;
        let permission = parts.next()?;
        let contexts = match parts.next()? {
            "A" => ALL_CTX,
            "J" => PROJ_CTX,
            _ => PERS_CTX,
        };
        let sensitive = parts.next()? == "1";
        return Some((row_id, title, permission, contexts, sensitive));
    }
    None
}

fn is_undefined_marker(v: &Value) -> bool {
    matches!(v, Value::Object(map) if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)))
}

fn is_nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null)) || v.is_some_and(is_undefined_marker)
}

fn is_js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn js_to_string(v: Option<&Value>) -> String {
    let Some(val) = v else {
        return "undefined".to_string();
    };
    if is_undefined_marker(val) {
        return "undefined".to_string();
    }
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if matches!(x, Value::Null) || is_undefined_marker(x) {
                    String::new()
                } else {
                    js_to_string(Some(x))
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn prop<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key).filter(|v| !is_undefined_marker(v))
}

/// Port of `normalizeExtensionCategory` (`src/shared/extension-package.ts:46`).
pub fn normalize_extension_category(
    raw: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let Some(raw_str) = raw else {
        return Ok(Some(json!({ "$undefined": true })));
    };
    if raw_str.is_empty() {
        return Ok(Some(json!({ "$undefined": true })));
    }
    let cleaned = js_trim(&raw_str.to_lowercase()).to_string();
    let cat = match cleaned.as_str() {
        "game" | "games" | "gaming" => Some("games"),
        "gateway" | "api" | "gateway-api" | "gateway & api" | "gateway_api" | "router" => {
            Some("gateway-api")
        }
        "ai" | "agent" | "agents" | "ai-agent" | "ai-agents" | "ai & agents" | "llm" | "model" => {
            Some("ai")
        }
        "system" | "os" | "system & os" | "system-os" | "process" | "disk" => Some("system"),
        "tool" | "tools" | "utility" | "utilities" | "tools & utilities" => Some("tools"),
        _ => None,
    };
    Ok(Some(match cat {
        Some(c) => Value::String(c.to_string()),
        None => json!({ "$undefined": true }),
    }))
}

/// Port of `detectExtensionCategory` (`src/shared/extension-package.ts:86`).
pub fn detect_extension_category(pkg: serde_json::Value) -> Result<serde_json::Value, String> {
    if is_nullish(Some(&pkg)) {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'category')".to_string(),
        );
    }
    let map = match &pkg {
        Value::Object(m) => Some(m),
        _ => None,
    };
    let category_arg = map
        .and_then(|m| prop(m, "category"))
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(norm) = normalize_extension_category(category_arg)?
        && !is_undefined_marker(&norm)
    {
        return Ok(norm);
    }
    let id_val = map.and_then(|m| prop(m, "id"));
    let Some(Value::String(id_raw)) = id_val else {
        return Err("TypeError: pkg.id.toLowerCase is not a function".to_string());
    };
    let id = id_raw.to_lowercase();
    let name = match map.and_then(|m| prop(m, "name")) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.to_lowercase(),
        Some(_) => return Err("TypeError: name.toLowerCase is not a function".to_string()),
    };
    let desc = match map.and_then(|m| prop(m, "description")) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.to_lowercase(),
        Some(_) => return Err("TypeError: description.toLowerCase is not a function".to_string()),
    };
    let text = format!("{id} {name} {desc}");

    if id.contains("router")
        || id.contains("9router")
        || id.contains("api-studio")
        || id.contains("gateway")
        || text.contains("gateway")
        || text.contains("api studio")
        || text.contains("api design")
        || text.contains("proxy runtime")
        || text.contains("model gateway")
    {
        return Ok(Value::String("gateway-api".to_string()));
    }
    if id.contains("chess")
        || id.contains("tic-tac-toe")
        || text.contains("game")
        || text.contains("chess")
        || text.contains("tic-tac-toe")
    {
        return Ok(Value::String("games".to_string()));
    }
    if id.contains("gpt")
        || id.contains("computer-use")
        || id.contains("translate")
        || id.contains("task-results")
        || id.contains("project-brief")
        || text.contains("gpt")
        || text.contains("translation")
        || text.contains("translate")
        || text.contains("computer use")
        || text.contains("ai agent")
    {
        return Ok(Value::String("ai".to_string()));
    }
    if id.contains("process")
        || id.contains("disk")
        || id.contains("wallpaper")
        || id.contains("security")
        || id.contains("account-mgt")
        || id.contains("phone-audio")
        || id.contains("phone-input")
        || text.contains("wallpaper")
        || text.contains("disk cleaner")
        || text.contains("quit process")
        || text.contains("account manager")
        || text.contains("security authority")
        || text.contains("phone audio")
    {
        return Ok(Value::String("system".to_string()));
    }
    Ok(Value::String("tools".to_string()))
}

/// Port of `extensionCategoryLabel` (`src/shared/extension-package.ts:164`).
pub fn extension_category_label(category: serde_json::Value) -> Result<String, String> {
    let label = match category.as_str() {
        Some("gateway-api") => "Gateway & API",
        Some("games") => "Games",
        Some("ai") => "AI & Agents",
        Some("system") => "System & OS",
        _ => "Tools & Utilities",
    };
    Ok(label.to_string())
}

/// Port of `ndHostMethod` (`src/shared/extension-package.ts:443`).
pub fn nd_host_method(id: String) -> Result<Option<serde_json::Value>, String> {
    Ok(find_host_row(&id).map(|row| {
        json!({
            "id": row.0,
            "title": row.1,
            "permission": row.2,
            "contexts": row.3,
            "sensitive": row.4
        })
    }))
}

/// Port of `isNdHostMethod` (`src/shared/extension-package.ts:447`).
pub fn is_nd_host_method(value: serde_json::Value) -> Result<bool, String> {
    Ok(value.as_str().is_some_and(|s| find_host_row(s).is_some()))
}

fn push_issue(issues: &mut Vec<Value>, path: &str, message: String) {
    issues.push(json!({ "path": path, "message": message }));
}

fn is_package_id(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=128).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b[1..].iter().all(|&c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'_' | b'-')
        })
}

fn is_contribution_id(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=128).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b[1..].iter().all(|&c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'_' | b'-')
        })
}

fn is_version_str(s: &str) -> bool {
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (s, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    pre.is_none_or(|p| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    })
}

fn is_env_name(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_alphabetic() || b[0] == b'_')
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || c == b'_')
}

fn is_setting_key(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=64).contains(&b.len())
        && b[0].is_ascii_alphabetic()
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

fn is_webview_entry_chars(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_alphanumeric()
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'/' | b'-'))
}

#[derive(Clone, Copy)]
enum TextPattern {
    None,
    PackageId,
    Version,
    SettingKey,
}

fn validate_text(
    value: Option<&Value>,
    path: &str,
    max: usize,
    pattern: TextPattern,
    issues: &mut Vec<Value>,
) -> String {
    let Some(Value::String(raw)) = value else {
        push_issue(issues, path, format!("{path} is required"));
        return String::new();
    };
    let trimmed = js_trim(raw);
    if trimmed.is_empty() {
        push_issue(issues, path, format!("{path} is required"));
        return String::new();
    }
    if utf16_len(trimmed) > max {
        push_issue(
            issues,
            path,
            format!("{path} must be at most {max} characters"),
        );
    }
    let pattern_ok = match pattern {
        TextPattern::None => true,
        TextPattern::PackageId => is_package_id(trimmed),
        TextPattern::Version => is_version_str(trimmed),
        TextPattern::SettingKey => is_setting_key(trimmed),
    };
    if !pattern_ok {
        push_issue(issues, path, format!("{path} has an unsupported format"));
    }
    trimmed.to_string()
}

fn validate_context_kinds(
    value: Option<&Value>,
    path: &str,
    issues: &mut Vec<Value>,
    required: bool,
) -> Vec<String> {
    if value.is_none() && !required {
        return ND_CONTEXT_KINDS.iter().map(|s| (*s).to_string()).collect();
    }
    let Some(Value::Array(arr)) = value else {
        push_issue(
            issues,
            path,
            format!(
                "{path} must list at least one of: {}",
                ND_CONTEXT_KINDS.join(", ")
            ),
        );
        return Vec::new();
    };
    if arr.is_empty() {
        push_issue(
            issues,
            path,
            format!(
                "{path} must list at least one of: {}",
                ND_CONTEXT_KINDS.join(", ")
            ),
        );
        return Vec::new();
    }
    let mut kinds = Vec::new();
    for item in arr {
        let Some(s) = item.as_str() else {
            push_issue(
                issues,
                path,
                format!("{path} contains an unknown context kind"),
            );
            continue;
        };
        if !ND_CONTEXT_KINDS.contains(&s) {
            push_issue(
                issues,
                path,
                format!("{path} contains an unknown context kind"),
            );
            continue;
        }
        if !kinds.iter().any(|k| k == s) {
            kinds.push(s.to_string());
        }
    }
    kinds
}

fn validate_permissions(value: Option<&Value>, issues: &mut Vec<Value>) -> Vec<String> {
    let Some(val) = value else {
        return Vec::new();
    };
    let Value::Array(arr) = val else {
        push_issue(
            issues,
            "permissions",
            "permissions must be an array".to_string(),
        );
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(s) = item.as_str() else {
            push_issue(
                issues,
                "permissions",
                format!("unknown permission: {}", js_to_string(Some(item))),
            );
            continue;
        };
        if !ND_EXTENSION_PERMISSIONS.contains(&s) {
            push_issue(issues, "permissions", format!("unknown permission: {s}"));
            continue;
        }
        if !out.iter().any(|p| p == s) {
            out.push(s.to_string());
        }
    }
    out
}

fn validate_settings(value: Option<&Value>, issues: &mut Vec<Value>) -> Vec<Value> {
    let Some(val) = value else {
        return Vec::new();
    };
    let Value::Array(arr) = val else {
        push_issue(issues, "settings", "settings must be an array".to_string());
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (index, item) in arr.iter().enumerate() {
        let path = format!("settings[{index}]");
        let Value::Object(record) = item else {
            push_issue(issues, &path, format!("{path} must be an object"));
            continue;
        };
        let key = validate_text(
            prop(record, "key"),
            &format!("{path}.key"),
            64,
            TextPattern::SettingKey,
            issues,
        );
        let title = validate_text(
            prop(record, "title"),
            &format!("{path}.title"),
            128,
            TextPattern::None,
            issues,
        );
        let Some(type_str) = prop(record, "type").and_then(Value::as_str) else {
            push_issue(
                issues,
                &format!("{path}.type"),
                format!("{path}.type must be string, boolean, or number"),
            );
            continue;
        };
        if !matches!(type_str, "string" | "boolean" | "number") {
            push_issue(
                issues,
                &format!("{path}.type"),
                format!("{path}.type must be string, boolean, or number"),
            );
            continue;
        }
        if !seen.insert(key.clone()) {
            push_issue(
                issues,
                &format!("{path}.key"),
                format!("duplicate setting key: {key}"),
            );
            continue;
        }
        if let Some(def) = prop(record, "default") {
            let type_matches = matches!(
                (type_str, def),
                ("string", Value::String(_))
                    | ("boolean", Value::Bool(_))
                    | ("number", Value::Number(_))
            );
            if !type_matches {
                push_issue(
                    issues,
                    &format!("{path}.default"),
                    format!("{path}.default must be a {type_str}"),
                );
                continue;
            }
        }
        let mut obj = Map::new();
        obj.insert("key".to_string(), Value::String(key));
        obj.insert("title".to_string(), Value::String(title));
        obj.insert("type".to_string(), Value::String(type_str.to_string()));
        if let Some(def) = prop(record, "default") {
            obj.insert("default".to_string(), def.clone());
        }
        if let Some(Value::String(desc)) = prop(record, "description") {
            let trimmed = js_trim(desc);
            if !trimmed.is_empty() {
                let units = utf16::units(trimmed);
                obj.insert(
                    "description".to_string(),
                    Value::String(utf16::slice(&units, 0, 500)),
                );
            }
        }
        out.push(Value::Object(obj));
    }
    out
}

fn validate_contribution_id(
    value: Option<&Value>,
    path: &str,
    seen: &mut HashSet<String>,
    issues: &mut Vec<Value>,
) -> String {
    let Some(Value::String(raw)) = value else {
        push_issue(
            issues,
            &format!("{path}.id"),
            format!("{path}.id must use lowercase letters, numbers, dots, dashes, or underscores"),
        );
        return String::new();
    };
    let trimmed = js_trim(raw);
    if !is_contribution_id(trimmed) {
        push_issue(
            issues,
            &format!("{path}.id"),
            format!("{path}.id must use lowercase letters, numbers, dots, dashes, or underscores"),
        );
        return String::new();
    }
    if !seen.insert(trimmed.to_string()) {
        push_issue(
            issues,
            &format!("{path}.id"),
            format!("duplicate contribution id across the package: {trimmed}"),
        );
    }
    trimmed.to_string()
}

fn validate_host_method(value: Option<&Value>, path: &str, issues: &mut Vec<Value>) -> String {
    if let Some(s) = value.and_then(Value::as_str)
        && find_host_row(s).is_some()
    {
        return s.to_string();
    }
    push_issue(
        issues,
        path,
        format!("{path} must be an allowlisted ND host method (see ND_HOST_METHODS)"),
    );
    "note.create".to_string()
}

fn validate_webview_entry(
    value: Option<&Value>,
    path: &str,
    issues: &mut Vec<Value>,
) -> Option<String> {
    let Some(Value::String(raw)) = value else {
        push_issue(
            issues,
            path,
            format!(
                "{path} is required for a web view (the package UI entry, e.g. \"ui/index.html\")"
            ),
        );
        return None;
    };
    let entry = js_trim(raw);
    if entry.is_empty() {
        push_issue(
            issues,
            path,
            format!(
                "{path} is required for a web view (the package UI entry, e.g. \"ui/index.html\")"
            ),
        );
        return None;
    }
    if utf16_len(entry) > 256
        || !is_webview_entry_chars(entry)
        || entry.ends_with('/')
        || entry.split('/').any(|seg| seg == "." || seg == "..")
    {
        push_issue(
            issues,
            path,
            format!("{path} must be a relative path inside the package, e.g. \"ui/index.html\""),
        );
        return None;
    }
    if !entry.to_ascii_lowercase().ends_with(".html") {
        push_issue(
            issues,
            path,
            format!("{path} must point at an .html document"),
        );
        return None;
    }
    Some(entry.to_string())
}

fn narrow_contexts(
    contexts: Vec<String>,
    declared: &[String],
    path: &str,
    issues: &mut Vec<Value>,
) -> Vec<String> {
    if declared.is_empty() {
        return contexts;
    }
    let widened: Vec<&str> = contexts
        .iter()
        .filter(|k| !declared.contains(k))
        .map(String::as_str)
        .collect();
    if !widened.is_empty() {
        push_issue(
            issues,
            path,
            format!(
                "contribution contexts ({}) must be declared in the package contexts",
                widened.join(", ")
            ),
        );
        return contexts
            .into_iter()
            .filter(|k| declared.contains(k))
            .collect();
    }
    contexts
}

fn optional_desc(record: &Map<String, Value>) -> Option<String> {
    let Value::String(s) = prop(record, "description")? else {
        return None;
    };
    let trimmed = js_trim(s);
    if trimmed.is_empty() {
        None
    } else {
        let units = utf16::units(trimmed);
        Some(utf16::slice(&units, 0, 500))
    }
}

fn array_of<'a>(
    value: Option<&'a Value>,
    path: &str,
    issues: &mut Vec<Value>,
) -> Vec<(&'a Map<String, Value>, String)> {
    let Some(val) = value else {
        return Vec::new();
    };
    let Value::Array(arr) = val else {
        push_issue(issues, path, format!("{path} must be an array"));
        return Vec::new();
    };
    let mut out = Vec::new();
    for (index, item) in arr.iter().enumerate() {
        let item_path = format!("{path}[{index}]");
        if let Value::Object(map) = item {
            out.push((map, item_path));
        } else {
            push_issue(issues, &item_path, format!("{item_path} must be an object"));
        }
    }
    out
}

fn validate_contributions(
    value: Option<&Value>,
    default_contexts: &[String],
    issues: &mut Vec<Value>,
) -> Value {
    let empty = json!({ "tools": [], "skills": [], "commands": [], "views": [], "workflows": [] });
    let Some(val) = value else {
        push_issue(
            issues,
            "contributions",
            "contributions is required (at least one contribution kind)".to_string(),
        );
        return empty;
    };
    let Value::Object(record) = val else {
        push_issue(
            issues,
            "contributions",
            "contributions must be an object".to_string(),
        );
        return empty;
    };
    let mut seen = HashSet::new();

    let tools: Vec<Value> = array_of(prop(record, "tools"), "contributions.tools", issues)
        .into_iter()
        .map(|(item, path)| {
            let id = validate_contribution_id(prop(item, "id"), &path, &mut seen, issues);
            let ctxs = validate_context_kinds(
                prop(item, "contexts"),
                &format!("{path}.contexts"),
                issues,
                false,
            );
            let tool_name = validate_text(
                prop(item, "toolName"),
                &format!("{path}.toolName"),
                128,
                TextPattern::None,
                issues,
            );
            let title = validate_text(
                prop(item, "title"),
                &format!("{path}.title"),
                128,
                TextPattern::None,
                issues,
            );
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::String(id));
            obj.insert("title".to_string(), Value::String(title));
            obj.insert(
                "contexts".to_string(),
                json!(narrow_contexts(
                    ctxs,
                    default_contexts,
                    &format!("{path}.contexts"),
                    issues
                )),
            );
            obj.insert("toolName".to_string(), Value::String(tool_name));
            if let Some(d) = optional_desc(item) {
                obj.insert("description".to_string(), Value::String(d));
            }
            Value::Object(obj)
        })
        .collect();

    let skills: Vec<Value> = array_of(prop(record, "skills"), "contributions.skills", issues)
        .into_iter()
        .map(|(item, path)| {
            let id = validate_contribution_id(prop(item, "id"), &path, &mut seen, issues);
            let ctxs = validate_context_kinds(
                prop(item, "contexts"),
                &format!("{path}.contexts"),
                issues,
                false,
            );
            let title = validate_text(
                prop(item, "title"),
                &format!("{path}.title"),
                128,
                TextPattern::None,
                issues,
            );
            let instructions = validate_text(
                prop(item, "instructions"),
                &format!("{path}.instructions"),
                16_000,
                TextPattern::None,
                issues,
            );
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::String(id));
            obj.insert("title".to_string(), Value::String(title));
            obj.insert(
                "contexts".to_string(),
                json!(narrow_contexts(
                    ctxs,
                    default_contexts,
                    &format!("{path}.contexts"),
                    issues
                )),
            );
            obj.insert("instructions".to_string(), Value::String(instructions));
            if let Some(d) = optional_desc(item) {
                obj.insert("description".to_string(), Value::String(d));
            }
            Value::Object(obj)
        })
        .collect();

    let commands: Vec<Value> = array_of(prop(record, "commands"), "contributions.commands", issues)
        .into_iter()
        .map(|(item, path)| {
            let id = validate_contribution_id(prop(item, "id"), &path, &mut seen, issues);
            let ctxs = validate_context_kinds(
                prop(item, "contexts"),
                &format!("{path}.contexts"),
                issues,
                false,
            );
            let host = validate_host_method(prop(item, "host"), &format!("{path}.host"), issues);
            let keywords: Vec<String> = match prop(item, "keywords") {
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(|e| e.as_str())
                    .map(js_trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| utf16::slice(&utf16::units(s), 0, 64))
                    .take(32)
                    .collect(),
                _ => Vec::new(),
            };
            let title = validate_text(
                prop(item, "title"),
                &format!("{path}.title"),
                128,
                TextPattern::None,
                issues,
            );
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::String(id));
            obj.insert("title".to_string(), Value::String(title));
            obj.insert(
                "contexts".to_string(),
                json!(narrow_contexts(
                    ctxs,
                    default_contexts,
                    &format!("{path}.contexts"),
                    issues
                )),
            );
            obj.insert("host".to_string(), Value::String(host));
            if let Some(Value::String(ov)) = prop(item, "openViewId") {
                let t = js_trim(ov);
                if !t.is_empty() {
                    obj.insert("openViewId".to_string(), Value::String(t.to_string()));
                }
            }
            if prop(item, "startsAgent") == Some(&Value::Bool(true)) {
                obj.insert("startsAgent".to_string(), Value::Bool(true));
            }
            if let Some(d) = optional_desc(item) {
                obj.insert("description".to_string(), Value::String(d));
            }
            if !keywords.is_empty() {
                obj.insert("keywords".to_string(), json!(keywords));
            }
            Value::Object(obj)
        })
        .collect();

    let views: Vec<Value> = array_of(prop(record, "views"), "contributions.views", issues)
        .into_iter()
        .map(|(item, path)| {
            let id = validate_contribution_id(prop(item, "id"), &path, &mut seen, issues);
            let ctxs = validate_context_kinds(prop(item, "contexts"), &format!("{path}.contexts"), issues, false);
            let kind = match prop(item, "kind").and_then(Value::as_str) {
                Some("web") => "web",
                Some("detail") => "detail",
                _ => "list",
            };
            let actions: Vec<Value> = array_of(prop(item, "actions"), &format!("{path}.actions"), issues)
                .into_iter()
                .map(|(act, act_path)| {
                    json!({
                        "id": validate_contribution_id(prop(act, "id"), &act_path, &mut seen, issues),
                        "title": validate_text(prop(act, "title"), &format!("{act_path}.title"), 128, TextPattern::None, issues),
                        "host": validate_host_method(prop(act, "host"), &format!("{act_path}.host"), issues),
                    })
                })
                .collect();
            let refresh_val = prop(item, "refreshIntervalMs");
            let valid_refresh = refresh_val
                .and_then(Value::as_f64)
                .filter(|&n| n.is_finite() && n.fract() == 0.0 && (2_000.0..=60_000.0).contains(&n));
            if refresh_val.is_some() && valid_refresh.is_none() {
                push_issue(
                    issues,
                    &format!("{path}.refreshIntervalMs"),
                    "refreshIntervalMs must be an integer from 2000 to 60000".to_string(),
                );
            }
            let host = if kind == "web" {
                match prop(item, "host") {
                    None | Some(Value::Null) => None,
                    some_host => Some(validate_host_method(some_host, &format!("{path}.host"), issues)),
                }
            } else {
                Some(validate_host_method(prop(item, "host"), &format!("{path}.host"), issues))
            };
            let item_title_key = if kind == "web" {
                None
            } else {
                Some(validate_text(prop(item, "itemTitleKey"), &format!("{path}.itemTitleKey"), 64, TextPattern::None, issues))
            };
            let entry = if kind == "web" {
                validate_webview_entry(prop(item, "entry"), &format!("{path}.entry"), issues)
            } else {
                None
            };
            let title = validate_text(prop(item, "title"), &format!("{path}.title"), 128, TextPattern::None, issues);
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::String(id));
            obj.insert("title".to_string(), Value::String(title));
            obj.insert("kind".to_string(), Value::String(kind.to_string()));
            if let Some(h) = host {
                obj.insert("host".to_string(), Value::String(h));
            }
            if let Some(k) = item_title_key {
                obj.insert("itemTitleKey".to_string(), Value::String(k));
            }
            obj.insert("contexts".to_string(), json!(narrow_contexts(ctxs, default_contexts, &format!("{path}.contexts"), issues)));
            obj.insert("actions".to_string(), Value::Array(actions));
            if let Some(ms) = valid_refresh {
                obj.insert("refreshIntervalMs".to_string(), json!(ms as i64));
            }
            if kind != "web"
                && let Some(Value::String(bk)) = prop(item, "itemBodyKey")
            {
                let trimmed = js_trim(bk);
                if !trimmed.is_empty() {
                    obj.insert(
                        "itemBodyKey".to_string(),
                        Value::String(utf16::slice(&utf16::units(trimmed), 0, 64)),
                    );
                }
            }
            if let Some(e) = entry {
                obj.insert("entry".to_string(), Value::String(e));
            }
            if let Some(d) = optional_desc(item) {
                obj.insert("description".to_string(), Value::String(d));
            }
            Value::Object(obj)
        })
        .collect();

    let workflows: Vec<Value> =
        array_of(prop(record, "workflows"), "contributions.workflows", issues)
            .into_iter()
            .map(|(item, path)| {
                let id = validate_contribution_id(prop(item, "id"), &path, &mut seen, issues);
                let ctxs = validate_context_kinds(
                    prop(item, "contexts"),
                    &format!("{path}.contexts"),
                    issues,
                    false,
                );
                let title = validate_text(
                    prop(item, "title"),
                    &format!("{path}.title"),
                    128,
                    TextPattern::None,
                    issues,
                );
                let plugin_id = validate_text(
                    prop(item, "pluginId"),
                    &format!("{path}.pluginId"),
                    128,
                    TextPattern::None,
                    issues,
                );
                let mut obj = Map::new();
                obj.insert("id".to_string(), Value::String(id));
                obj.insert("title".to_string(), Value::String(title));
                obj.insert("pluginId".to_string(), Value::String(plugin_id));
                obj.insert(
                    "contexts".to_string(),
                    json!(narrow_contexts(
                        ctxs,
                        default_contexts,
                        &format!("{path}.contexts"),
                        issues
                    )),
                );
                if let Some(d) = optional_desc(item) {
                    obj.insert("description".to_string(), Value::String(d));
                }
                Value::Object(obj)
            })
            .collect();

    for (index, cmd) in commands.iter().enumerate() {
        if let Some(open_id) = cmd.get("openViewId").and_then(Value::as_str)
            && !views
                .iter()
                .any(|v| v.get("id").and_then(Value::as_str) == Some(open_id))
        {
            push_issue(
                issues,
                &format!("contributions.commands[{index}].openViewId"),
                "openViewId must name a view in this package".to_string(),
            );
        }
    }

    let result = json!({
        "tools": tools,
        "skills": skills,
        "commands": commands,
        "views": views,
        "workflows": workflows,
    });
    if total_contributions(result.clone()).unwrap_or(0.0) == 0.0 {
        push_issue(
            issues,
            "contributions",
            "a package must contribute at least one tool, skill, command, view, or workflow"
                .to_string(),
        );
    }
    result
}

fn validate_host_contexts(contributions: &Value, issues: &mut Vec<Value>) {
    if let Some(commands) = contributions.get("commands").and_then(Value::as_array) {
        for (index, cmd) in commands.iter().enumerate() {
            let Some(host) = cmd.get("host").and_then(Value::as_str) else {
                continue;
            };
            let Some(row) = find_host_row(host) else {
                continue;
            };
            let Some(ctxs) = cmd.get("contexts").and_then(Value::as_array) else {
                continue;
            };
            if ctxs
                .iter()
                .any(|k| k.as_str().is_some_and(|s| !row.3.contains(&s)))
            {
                push_issue(
                    issues,
                    &format!("contributions.commands[{index}].contexts"),
                    format!("{host} supports only: {}", row.3.join(", ")),
                );
            }
        }
    }
    if let Some(views) = contributions.get("views").and_then(Value::as_array) {
        for (index, view) in views.iter().enumerate() {
            let mut hosts: Vec<&str> = Vec::new();
            if let Some(h) = view.get("host").and_then(Value::as_str) {
                hosts.push(h);
            }
            if let Some(acts) = view.get("actions").and_then(Value::as_array) {
                for a in acts {
                    if let Some(h) = a.get("host").and_then(Value::as_str) {
                        hosts.push(h);
                    }
                }
            }
            let Some(ctxs) = view.get("contexts").and_then(Value::as_array) else {
                continue;
            };
            for host in hosts {
                let Some(row) = find_host_row(host) else {
                    continue;
                };
                if ctxs
                    .iter()
                    .any(|k| k.as_str().is_some_and(|s| !row.3.contains(&s)))
                {
                    push_issue(
                        issues,
                        &format!("contributions.views[{index}].contexts"),
                        format!("{host} supports only: {}", row.3.join(", ")),
                    );
                }
            }
        }
    }
}

fn validate_executable(
    value: Option<&Value>,
    contributions: &Value,
    issues: &mut Vec<Value>,
) -> Option<Value> {
    let has_tools = contributions
        .get("tools")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let Some(val) = value else {
        if has_tools {
            push_issue(
                issues,
                "executable",
                "tool contributions require an mcp-stdio executable runtime".to_string(),
            );
        }
        return None;
    };
    if matches!(val, Value::Null) {
        if has_tools {
            push_issue(
                issues,
                "executable",
                "tool contributions require an mcp-stdio executable runtime".to_string(),
            );
        }
        return None;
    }
    let Value::Object(record) = val else {
        push_issue(
            issues,
            "executable",
            "executable must be an object".to_string(),
        );
        return None;
    };
    if prop(record, "kind").and_then(Value::as_str) != Some("mcp-stdio") {
        push_issue(
            issues,
            "executable.kind",
            "only mcp-stdio executable runtimes are supported".to_string(),
        );
        return None;
    }
    let command = validate_text(
        prop(record, "command"),
        "executable.command",
        1_024,
        TextPattern::None,
        issues,
    );
    let Some(Value::Array(raw_args)) = prop(record, "args") else {
        push_issue(
            issues,
            "executable.args",
            "executable.args must be an array with at most 64 entries".to_string(),
        );
        return None;
    };
    if raw_args.len() > 64 {
        push_issue(
            issues,
            "executable.args",
            "executable.args must be an array with at most 64 entries".to_string(),
        );
        return None;
    }
    let mut args = Vec::new();
    for (index, item) in raw_args.iter().enumerate() {
        let Some(s) = item.as_str() else {
            push_issue(
                issues,
                &format!("executable.args[{index}]"),
                "each argument must be a string under 4,096 characters".to_string(),
            );
            continue;
        };
        if utf16_len(s) > 4_096 {
            push_issue(
                issues,
                &format!("executable.args[{index}]"),
                "each argument must be a string under 4,096 characters".to_string(),
            );
            continue;
        }
        args.push(s.to_string());
    }
    let env_map = match prop(record, "env") {
        None => None,
        Some(Value::Object(m)) => Some(m),
        Some(_) => {
            push_issue(
                issues,
                "executable.env",
                "executable.env must map variable names to parent environment-variable names"
                    .to_string(),
            );
            return None;
        }
    };
    let mut env = Map::new();
    if let Some(m) = env_map {
        for (target, source_val) in m {
            let Some(source) = source_val.as_str() else {
                push_issue(
                    issues,
                    "executable.env",
                    "executable.env values must be environment-variable names, never secret values"
                        .to_string(),
                );
                continue;
            };
            if !is_env_name(target) || !is_env_name(source) {
                push_issue(
                    issues,
                    "executable.env",
                    "executable.env values must be environment-variable names, never secret values"
                        .to_string(),
                );
                continue;
            }
            env.insert(target.clone(), Value::String(source.to_string()));
        }
    }
    Some(json!({
        "kind": "mcp-stdio",
        "command": command,
        "args": args,
        "env": Value::Object(env),
    }))
}

/// Port of `validateNdExtensionManifest` (`src/shared/extension-package.ts:586`).
pub fn validate_nd_extension_manifest(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Value::Object(record) = value else {
        return Ok(json!({
            "ok": false,
            "issues": [{ "path": "", "message": "Manifest must be a JSON object" }]
        }));
    };
    if record.len() == 1 && record.get("$undefined") == Some(&Value::Bool(true)) {
        return Ok(json!({
            "ok": false,
            "issues": [{ "path": "", "message": "Manifest must be a JSON object" }]
        }));
    }

    let mut issues = Vec::new();
    if prop(&record, "protocol").and_then(Value::as_str) != Some(ND_EXTENSION_PROTOCOL) {
        push_issue(
            &mut issues,
            "protocol",
            format!("protocol must be \"{ND_EXTENSION_PROTOCOL}\""),
        );
    }
    let id = validate_text(
        prop(&record, "id"),
        "id",
        128,
        TextPattern::PackageId,
        &mut issues,
    );
    let name = validate_text(
        prop(&record, "name"),
        "name",
        128,
        TextPattern::None,
        &mut issues,
    );
    let description = validate_text(
        prop(&record, "description"),
        "description",
        2_000,
        TextPattern::None,
        &mut issues,
    );
    let version = validate_text(
        prop(&record, "version"),
        "version",
        64,
        TextPattern::Version,
        &mut issues,
    );

    if prop(&record, "apiVersion").and_then(Value::as_f64) != Some(ND_EXTENSION_API_VERSION as f64)
    {
        push_issue(
            &mut issues,
            "apiVersion",
            format!("apiVersion must be {ND_EXTENSION_API_VERSION}"),
        );
    }

    let contexts = validate_context_kinds(prop(&record, "contexts"), "contexts", &mut issues, true);
    let permissions = validate_permissions(prop(&record, "permissions"), &mut issues);
    let settings = validate_settings(prop(&record, "settings"), &mut issues);

    let contributions =
        validate_contributions(prop(&record, "contributions"), &contexts, &mut issues);
    validate_host_contexts(&contributions, &mut issues);

    let executable = validate_executable(prop(&record, "executable"), &contributions, &mut issues);
    let category = match prop(&record, "category") {
        Some(Value::String(s)) if !js_trim(s).is_empty() => Some(validate_text(
            Some(&Value::String(s.clone())),
            "category",
            64,
            TextPattern::None,
            &mut issues,
        )),
        _ => None,
    };

    if !issues.is_empty() {
        return Ok(json!({ "ok": false, "issues": issues }));
    }
    let mut manifest = Map::new();
    manifest.insert(
        "protocol".to_string(),
        Value::String(ND_EXTENSION_PROTOCOL.to_string()),
    );
    manifest.insert("id".to_string(), Value::String(id));
    manifest.insert("name".to_string(), Value::String(name));
    manifest.insert("description".to_string(), Value::String(description));
    manifest.insert("version".to_string(), Value::String(version));
    manifest.insert("apiVersion".to_string(), json!(ND_EXTENSION_API_VERSION));
    manifest.insert("contexts".to_string(), json!(contexts));
    manifest.insert("permissions".to_string(), json!(permissions));
    manifest.insert("settings".to_string(), json!(settings));
    manifest.insert("contributions".to_string(), contributions);
    if let Some(exe) = executable {
        manifest.insert("executable".to_string(), exe);
    }
    if let Some(cat) = category {
        manifest.insert("category".to_string(), Value::String(cat));
    }
    Ok(json!({ "ok": true, "manifest": Value::Object(manifest) }))
}

fn add_host_perm(
    host: &Value,
    seen: &mut HashSet<&'static str>,
    out: &mut Vec<Value>,
) -> Result<(), String> {
    let Some(host_str) = host.as_str() else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'permission')".to_string(),
        );
    };
    let Some(row) = find_host_row(host_str) else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'permission')".to_string(),
        );
    };
    if seen.insert(row.2) {
        out.push(Value::String(row.2.to_string()));
    }
    Ok(())
}

/// Port of `requiredPermissionsForManifest` (`src/shared/extension-package.ts:637`).
pub fn required_permissions_for_manifest(
    manifest: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    let Value::Object(m) = manifest else {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'contributions')"
                .to_string(),
        );
    };
    let Some(Value::Object(contribs)) = prop(&m, "contributions") else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'commands')".to_string(),
        );
    };
    let Some(Value::Array(commands)) = prop(contribs, "commands") else {
        return Err("TypeError: manifest.contributions.commands is not iterable".to_string());
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for cmd in commands {
        let Value::Object(cmd_map) = cmd else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'host')".to_string(),
            );
        };
        add_host_perm(
            prop(cmd_map, "host").unwrap_or(&Value::Null),
            &mut seen,
            &mut out,
        )?;
    }
    let Some(Value::Array(views)) = prop(contribs, "views") else {
        return Err("TypeError: manifest.contributions.views is not iterable".to_string());
    };
    for view in views {
        let Value::Object(view_map) = view else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'host')".to_string(),
            );
        };
        if let Some(h) = prop(view_map, "host")
            && !matches!(h, Value::Null | Value::Bool(false))
            && h != ""
        {
            add_host_perm(h, &mut seen, &mut out)?;
        }
        let Some(Value::Array(actions)) = prop(view_map, "actions") else {
            return Err("TypeError: view.actions is not iterable".to_string());
        };
        for act in actions {
            let Value::Object(act_map) = act else {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'host')".to_string(),
                );
            };
            add_host_perm(
                prop(act_map, "host").unwrap_or(&Value::Null),
                &mut seen,
                &mut out,
            )?;
        }
    }
    let Some(Value::Array(workflows)) = prop(contribs, "workflows") else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    };
    if !workflows.is_empty() && seen.insert("workflow.read") {
        out.push(Value::String("workflow.read".to_string()));
    }
    Ok(out)
}

/// Port of `manifestPermissionIssues` (`src/shared/extension-package.ts:648`).
pub fn manifest_permission_issues(
    manifest: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    let declared_vals = match &manifest {
        Value::Object(m) => match prop(m, "permissions") {
            None => Vec::new(),
            Some(Value::Array(arr)) => arr
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect(),
            Some(Value::String(s)) => s.chars().map(|c| c.to_string()).collect(),
            Some(_) => return Err("TypeError: manifest.permissions is not iterable".to_string()),
        },
        _ => {
            return Err(
                "TypeError: Cannot read properties of null/undefined (reading 'permissions')"
                    .to_string(),
            );
        }
    };
    let declared: HashSet<String> = declared_vals.into_iter().collect();
    let required = required_permissions_for_manifest(manifest)?;
    Ok(required
        .into_iter()
        .filter_map(|p| p.as_str().map(str::to_string))
        .filter(|p| !declared.contains(p))
        .map(|p| {
            json!({
                "path": "permissions",
                "message": format!("contributions require the \"{p}\" permission")
            })
        })
        .collect())
}

/// Port of `contributionSupportsContext` (`src/shared/extension-package.ts:655`).
pub fn contribution_supports_context(
    contexts: Vec<String>,
    context: serde_json::Value,
) -> Result<bool, String> {
    if is_nullish(Some(&context)) {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'kind')".to_string(),
        );
    }
    let Some(kind) = context
        .as_object()
        .and_then(|m| prop(m, "kind"))
        .and_then(Value::as_str)
    else {
        return Ok(false);
    };
    Ok(contexts.iter().any(|c| c == kind))
}

fn len_prop(v: Option<&Value>) -> Result<f64, String> {
    let Some(val) = v else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    };
    if is_nullish(Some(val)) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".to_string());
    }
    match val {
        Value::Array(a) => Ok(a.len() as f64),
        Value::String(s) => Ok(utf16_len(s) as f64),
        _ => Ok(0.0),
    }
}

/// Port of `totalContributions` (`src/shared/extension-package.ts:659`).
pub fn total_contributions(contributions: serde_json::Value) -> Result<f64, String> {
    let Value::Object(map) = &contributions else {
        if is_nullish(Some(&contributions)) {
            return Err(
                "TypeError: Cannot read properties of null/undefined (reading 'tools')".to_string(),
            );
        }
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    };
    let total = len_prop(prop(map, "tools"))?
        + len_prop(prop(map, "skills"))?
        + len_prop(prop(map, "commands"))?
        + len_prop(prop(map, "views"))?
        + len_prop(prop(map, "workflows"))?;
    Ok(total)
}

fn js_parse_number(s: &str) -> f64 {
    let trimmed = js_trim(s);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "inf" | "-inf" | "+inf" | "infinity" | "-infinity" | "nan" | "NaN" => f64::NAN,
        _ => trimmed.parse::<f64>().unwrap_or(f64::NAN),
    }
}

/// Port of `compareVersions` (`src/shared/extension-package.ts:1047`).
pub fn compare_versions(left: String, right: String) -> Result<f64, String> {
    let left_core = left.split('-').next().unwrap_or("");
    let right_core = right.split('-').next().unwrap_or("");
    let left_parts: Vec<f64> = left_core.split('.').map(js_parse_number).collect();
    let right_parts: Vec<f64> = right_core.split('.').map(js_parse_number).collect();
    for index in 0..SEMVER_PARTS {
        let l = left_parts.get(index).copied().unwrap_or(0.0);
        let r = right_parts.get(index).copied().unwrap_or(0.0);
        let diff = l - r;
        if diff != 0.0 {
            return Ok(diff);
        }
    }
    Ok(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_detects_categories() {
        assert_eq!(
            normalize_extension_category(Some("Gaming".into())),
            Ok(Some(json!("games")))
        );
        assert_eq!(
            detect_extension_category(json!({ "id": "nd.chess-3d" })),
            Ok(json!("games"))
        );
        assert_eq!(
            extension_category_label(json!("gateway-api")),
            Ok("Gateway & API".to_string())
        );
    }

    #[test]
    fn validates_manifest_and_permissions() {
        let manifest = json!({
            "protocol": "nd.extension/1",
            "id": "nd.demo",
            "name": "Demo",
            "description": "A demo package",
            "version": "1.2.3",
            "apiVersion": 1,
            "contexts": ["personal"],
            "permissions": ["notes.write"],
            "settings": [],
            "contributions": {
                "tools": [],
                "skills": [],
                "commands": [{
                    "id": "quick-note",
                    "title": "Quick note",
                    "contexts": ["personal"],
                    "host": "note.create"
                }],
                "views": [],
                "workflows": []
            }
        });
        let validated =
            validate_nd_extension_manifest(manifest.clone()).unwrap_or_else(|e| panic!("err: {e}"));
        assert_eq!(validated["ok"], json!(true));
        assert_eq!(
            required_permissions_for_manifest(manifest.clone()),
            Ok(vec![json!("notes.write")])
        );
        assert_eq!(manifest_permission_issues(manifest), Ok(Vec::new()));
    }

    #[test]
    fn compares_semver_versions() {
        assert_eq!(compare_versions("1.2.3".into(), "1.2.0".into()), Ok(3.0));
        assert_eq!(
            compare_versions("1.2.3-beta.1".into(), "1.2.3".into()),
            Ok(0.0)
        );
    }
}
