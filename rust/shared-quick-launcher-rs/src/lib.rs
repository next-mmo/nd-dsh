//! JS bindings for `src/shared/quick-launcher.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isQuickLauncherShortcutMode`.
fn is_quick_launcher_shortcut_mode_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_quick_launcher_shortcut_mode(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isQuickLauncherShortcutMode")]
pub fn is_quick_launcher_shortcut_mode(value: String) -> Result<bool, JsError> {
    is_quick_launcher_shortcut_mode_inner(value).map_err(|e| JsError::new(&e))
}

/// `resolveShortcutBehavior`.
fn resolve_shortcut_behavior_inner(mode: String) -> Result<String, String> {
    let out = port::resolve_shortcut_behavior(mode)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveShortcutBehavior")]
pub fn resolve_shortcut_behavior(mode: String) -> Result<String, JsError> {
    resolve_shortcut_behavior_inner(mode).map_err(|e| JsError::new(&e))
}

/// `isLauncherHandoffTarget`.
fn is_launcher_handoff_target_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_launcher_handoff_target(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isLauncherHandoffTarget")]
pub fn is_launcher_handoff_target(value: String) -> Result<bool, JsError> {
    is_launcher_handoff_target_inner(value).map_err(|e| JsError::new(&e))
}

/// `launcherBrowserTabPayload`.
fn launcher_browser_tab_payload_inner(tab_id: String) -> Result<String, String> {
    let out = port::launcher_browser_tab_payload(tab_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "launcherBrowserTabPayload")]
pub fn launcher_browser_tab_payload(tab_id: String) -> Result<String, JsError> {
    launcher_browser_tab_payload_inner(tab_id).map_err(|e| JsError::new(&e))
}

/// `launcherBrowserTabId`.
fn launcher_browser_tab_id_inner(text: Option<String>) -> Result<String, String> {
    let out = port::launcher_browser_tab_id(text)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "launcherBrowserTabId")]
pub fn launcher_browser_tab_id(text: Option<String>) -> Result<String, JsError> {
    launcher_browser_tab_id_inner(text).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

static S_IS_QUICK_LAUNCHER_SHORTCUT_MODE_0: wire::Schema = wire::Schema::Dyn;

/// `isQuickLauncherShortcutMode` over the binary wire.
#[wasm_bindgen(js_name = "isQuickLauncherShortcutModeWire")]
pub fn is_quick_launcher_shortcut_mode_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_QUICK_LAUNCHER_SHORTCUT_MODE_0)?;
        let out = &port::is_quick_launcher_shortcut_mode(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_RESOLVE_SHORTCUT_BEHAVIOR_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveShortcutBehavior` over the binary wire.
#[wasm_bindgen(js_name = "resolveShortcutBehaviorWire")]
pub fn resolve_shortcut_behavior_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let mode: String = r.string16()?;
        let out = &port::resolve_shortcut_behavior(mode)?;
        wire::write_value(w, out, &S_RESOLVE_SHORTCUT_BEHAVIOR_OUT)?;
        Ok(())
    })
}

static S_IS_LAUNCHER_HANDOFF_TARGET_0: wire::Schema = wire::Schema::Dyn;

/// `isLauncherHandoffTarget` over the binary wire.
#[wasm_bindgen(js_name = "isLauncherHandoffTargetWire")]
pub fn is_launcher_handoff_target_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_LAUNCHER_HANDOFF_TARGET_0)?;
        let out = &port::is_launcher_handoff_target(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_LAUNCHER_BROWSER_TAB_ID_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `launcherBrowserTabId` over the binary wire.
#[wasm_bindgen(js_name = "launcherBrowserTabIdWire")]
pub fn launcher_browser_tab_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::launcher_browser_tab_id(text)?;
        wire::write_value(w, out, &S_LAUNCHER_BROWSER_TAB_ID_OUT)?;
        Ok(())
    })
}
