//! JS bindings for `src/shared/superagent-prototype.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `toDshPosixPath`.
fn to_dsh_posix_path_inner(value: String) -> Result<String, String> {
    let out = port::to_dsh_posix_path(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "toDshPosixPath")]
pub fn to_dsh_posix_path(value: String) -> Result<String, JsError> {
    to_dsh_posix_path_inner(value).map_err(|e| JsError::new(&e))
}

/// `buildSuperagentProfilePatch`.
fn build_superagent_profile_patch_inner(options: String) -> Result<String, String> {
    let options = crate::js::from_json(&options)?;
    let out = port::build_superagent_profile_patch(options)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "buildSuperagentProfilePatch")]
pub fn build_superagent_profile_patch(options: String) -> Result<String, JsError> {
    build_superagent_profile_patch_inner(options).map_err(|e| JsError::new(&e))
}

/// `parseSuperagentPanelUrl`.
fn parse_superagent_panel_url_inner(output: String) -> Result<Option<String>, String> {
    let out = port::parse_superagent_panel_url(output)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "parseSuperagentPanelUrl")]
pub fn parse_superagent_panel_url(output: String) -> Result<Option<String>, JsError> {
    parse_superagent_panel_url_inner(output).map_err(|e| JsError::new(&e))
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

static S_BUILD_SUPERAGENT_PROFILE_PATCH_0: wire::Schema = wire::Schema::Obj(&[
    ("port", wire::Schema::Num),
    ("stateDir", wire::Schema::Str16),
]);

/// `buildSuperagentProfilePatch` over the binary wire.
#[wasm_bindgen(js_name = "buildSuperagentProfilePatchWire")]
pub fn build_superagent_profile_patch_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let options: serde_json::Value = wire::read_value(r, &S_BUILD_SUPERAGENT_PROFILE_PATCH_0)?;
        let out = &port::build_superagent_profile_patch(options)?;
        w.string16(out);
        Ok(())
    })
}
