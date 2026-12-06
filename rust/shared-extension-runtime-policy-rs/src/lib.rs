//! JS bindings for `src/shared/extension-runtime-policy.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `normalizeExtensionRuntimePolicy`.
fn normalize_extension_runtime_policy_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::normalize_extension_runtime_policy(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizeExtensionRuntimePolicy")]
pub fn normalize_extension_runtime_policy(value: String) -> Result<String, JsError> {
    normalize_extension_runtime_policy_inner(value).map_err(|e| JsError::new(&e))
}

/// `extensionRunsInBackground`.
fn extension_runs_in_background_inner(
    policy: String,
    extension_id: String,
) -> Result<bool, String> {
    let policy = crate::js::from_json(&policy)?;
    let out = port::extension_runs_in_background(policy, extension_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "extensionRunsInBackground")]
pub fn extension_runs_in_background(policy: String, extension_id: String) -> Result<bool, JsError> {
    extension_runs_in_background_inner(policy, extension_id).map_err(|e| JsError::new(&e))
}

/// `setBackgroundExtension`.
fn set_background_extension_inner(
    policy: String,
    extension_id: String,
    enabled: bool,
) -> Result<String, String> {
    let policy = crate::js::from_json(&policy)?;
    let out = port::set_background_extension(policy, extension_id, enabled)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "setBackgroundExtension")]
pub fn set_background_extension(
    policy: String,
    extension_id: String,
    enabled: bool,
) -> Result<String, JsError> {
    set_background_extension_inner(policy, extension_id, enabled).map_err(|e| JsError::new(&e))
}

/// `extensionOpensFullscreen`.
fn extension_opens_fullscreen_inner(policy: String, extension_id: String) -> Result<bool, String> {
    let policy = crate::js::from_json(&policy)?;
    let out = port::extension_opens_fullscreen(policy, extension_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "extensionOpensFullscreen")]
pub fn extension_opens_fullscreen(policy: String, extension_id: String) -> Result<bool, JsError> {
    extension_opens_fullscreen_inner(policy, extension_id).map_err(|e| JsError::new(&e))
}

/// `setExtensionFullscreen`.
fn set_extension_fullscreen_inner(
    policy: String,
    extension_id: String,
    enabled: bool,
) -> Result<String, String> {
    let policy = crate::js::from_json(&policy)?;
    let out = port::set_extension_fullscreen(policy, extension_id, enabled)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "setExtensionFullscreen")]
pub fn set_extension_fullscreen(
    policy: String,
    extension_id: String,
    enabled: bool,
) -> Result<String, JsError> {
    set_extension_fullscreen_inner(policy, extension_id, enabled).map_err(|e| JsError::new(&e))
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

static S_NORMALIZE_EXTENSION_RUNTIME_POLICY_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_EXTENSION_RUNTIME_POLICY_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);

/// `normalizeExtensionRuntimePolicy` over the binary wire.
#[wasm_bindgen(js_name = "normalizeExtensionRuntimePolicyWire")]
pub fn normalize_extension_runtime_policy_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value =
            wire::read_value(r, &S_NORMALIZE_EXTENSION_RUNTIME_POLICY_0)?;
        let out = &port::normalize_extension_runtime_policy(value)?;
        wire::write_value(w, out, &S_NORMALIZE_EXTENSION_RUNTIME_POLICY_OUT)?;
        Ok(())
    })
}

static S_EXTENSION_RUNS_IN_BACKGROUND_0: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);

/// `extensionRunsInBackground` over the binary wire.
#[wasm_bindgen(js_name = "extensionRunsInBackgroundWire")]
pub fn extension_runs_in_background_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let policy: serde_json::Value = wire::read_value(r, &S_EXTENSION_RUNS_IN_BACKGROUND_0)?;
        let extension_id: String = r.string16()?;
        let out = &port::extension_runs_in_background(policy, extension_id)?;
        w.bool(*out);
        Ok(())
    })
}

static S_SET_BACKGROUND_EXTENSION_0: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);
static S_SET_BACKGROUND_EXTENSION_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);

/// `setBackgroundExtension` over the binary wire.
#[wasm_bindgen(js_name = "setBackgroundExtensionWire")]
pub fn set_background_extension_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let policy: serde_json::Value = wire::read_value(r, &S_SET_BACKGROUND_EXTENSION_0)?;
        let extension_id: String = r.string16()?;
        let enabled: bool = r.bool()?;
        let out = &port::set_background_extension(policy, extension_id, enabled)?;
        wire::write_value(w, out, &S_SET_BACKGROUND_EXTENSION_OUT)?;
        Ok(())
    })
}

static S_EXTENSION_OPENS_FULLSCREEN_0: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);

/// `extensionOpensFullscreen` over the binary wire.
#[wasm_bindgen(js_name = "extensionOpensFullscreenWire")]
pub fn extension_opens_fullscreen_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let policy: serde_json::Value = wire::read_value(r, &S_EXTENSION_OPENS_FULLSCREEN_0)?;
        let extension_id: String = r.string16()?;
        let out = &port::extension_opens_fullscreen(policy, extension_id)?;
        w.bool(*out);
        Ok(())
    })
}

static S_SET_EXTENSION_FULLSCREEN_0: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);
static S_SET_EXTENSION_FULLSCREEN_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "backgroundExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "backgroundDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    (
        "fullscreenDisabledExtensionIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("maxBackgroundViews", wire::Schema::Num),
    ("idleTimeoutMinutes", wire::Schema::Num),
]);

/// `setExtensionFullscreen` over the binary wire.
#[wasm_bindgen(js_name = "setExtensionFullscreenWire")]
pub fn set_extension_fullscreen_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let policy: serde_json::Value = wire::read_value(r, &S_SET_EXTENSION_FULLSCREEN_0)?;
        let extension_id: String = r.string16()?;
        let enabled: bool = r.bool()?;
        let out = &port::set_extension_fullscreen(policy, extension_id, enabled)?;
        wire::write_value(w, out, &S_SET_EXTENSION_FULLSCREEN_OUT)?;
        Ok(())
    })
}
