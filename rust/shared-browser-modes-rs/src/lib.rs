//! JS bindings for `src/shared/browser-modes.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isWebBrowserMode`.
fn is_web_browser_mode_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_web_browser_mode(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isWebBrowserMode")]
pub fn is_web_browser_mode(value: String) -> Result<bool, JsError> {
    is_web_browser_mode_inner(value).map_err(|e| JsError::new(&e))
}

/// `normalizeWebBrowserModeSettings`.
fn normalize_web_browser_mode_settings_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::normalize_web_browser_mode_settings(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizeWebBrowserModeSettings")]
pub fn normalize_web_browser_mode_settings(value: String) -> Result<String, JsError> {
    normalize_web_browser_mode_settings_inner(value).map_err(|e| JsError::new(&e))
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

static S_IS_WEB_BROWSER_MODE_0: wire::Schema = wire::Schema::Dyn;

/// `isWebBrowserMode` over the binary wire.
#[wasm_bindgen(js_name = "isWebBrowserModeWire")]
pub fn is_web_browser_mode_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_WEB_BROWSER_MODE_0)?;
        let out = &port::is_web_browser_mode(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_NORMALIZE_WEB_BROWSER_MODE_SETTINGS_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_WEB_BROWSER_MODE_SETTINGS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("mode", wire::Schema::Str16),
    ("agentFallback", wire::Schema::Bool),
    ("visualRecovery", wire::Schema::Bool),
]);

/// `normalizeWebBrowserModeSettings` over the binary wire.
#[wasm_bindgen(js_name = "normalizeWebBrowserModeSettingsWire")]
pub fn normalize_web_browser_mode_settings_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value =
            wire::read_value(r, &S_NORMALIZE_WEB_BROWSER_MODE_SETTINGS_0)?;
        let out = &port::normalize_web_browser_mode_settings(value)?;
        wire::write_value(w, out, &S_NORMALIZE_WEB_BROWSER_MODE_SETTINGS_OUT)?;
        Ok(())
    })
}
