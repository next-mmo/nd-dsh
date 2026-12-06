//! JS bindings for `src/shared/nd-context.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isNdContextKind`.
fn is_nd_context_kind_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_nd_context_kind(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isNdContextKind")]
pub fn is_nd_context_kind(value: String) -> Result<bool, JsError> {
    is_nd_context_kind_inner(value).map_err(|e| JsError::new(&e))
}

/// `isNdContext`.
fn is_nd_context_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_nd_context(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isNdContext")]
pub fn is_nd_context(value: String) -> Result<bool, JsError> {
    is_nd_context_inner(value).map_err(|e| JsError::new(&e))
}

/// `asNdContext`.
fn as_nd_context_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_nd_context(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asNdContext")]
pub fn as_nd_context(value: String) -> Result<String, JsError> {
    as_nd_context_inner(value).map_err(|e| JsError::new(&e))
}

/// `contextKey`.
fn context_key_inner(context: String) -> Result<String, String> {
    let context = crate::js::from_json(&context)?;
    let out = port::context_key(context)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "contextKey")]
pub fn context_key(context: String) -> Result<String, JsError> {
    context_key_inner(context).map_err(|e| JsError::new(&e))
}

/// `sameContext`.
fn same_context_inner(left: String, right: String) -> Result<bool, String> {
    let left = crate::js::from_json(&left)?;
    let right = crate::js::from_json(&right)?;
    let out = port::same_context(left, right)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sameContext")]
pub fn same_context(left: String, right: String) -> Result<bool, JsError> {
    same_context_inner(left, right).map_err(|e| JsError::new(&e))
}

/// `contextKind`.
fn context_kind_inner(context: String) -> Result<String, String> {
    let context = crate::js::from_json(&context)?;
    let out = port::context_kind(context)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "contextKind")]
pub fn context_kind(context: String) -> Result<String, JsError> {
    context_kind_inner(context).map_err(|e| JsError::new(&e))
}

/// `describeContext`.
fn describe_context_inner(context: String) -> Result<String, String> {
    let context = crate::js::from_json(&context)?;
    let out = port::describe_context(context)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "describeContext")]
pub fn describe_context(context: String) -> Result<String, JsError> {
    describe_context_inner(context).map_err(|e| JsError::new(&e))
}

/// `contributionSupportsContext`.
fn contribution_supports_context_inner(
    supported: Vec<String>,
    context: String,
) -> Result<bool, String> {
    let context = crate::js::from_json(&context)?;
    let out = port::contribution_supports_context(supported, context)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "contributionSupportsContext")]
pub fn contribution_supports_context(
    supported: Vec<String>,
    context: String,
) -> Result<bool, JsError> {
    contribution_supports_context_inner(supported, context).map_err(|e| JsError::new(&e))
}

/// `personalContext`.
fn personal_context_inner() -> Result<String, String> {
    let out = port::personal_context()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "personalContext")]
pub fn personal_context() -> Result<String, JsError> {
    personal_context_inner().map_err(|e| JsError::new(&e))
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

static S_IS_ND_CONTEXT_KIND_0: wire::Schema = wire::Schema::Dyn;

/// `isNdContextKind` over the binary wire.
#[wasm_bindgen(js_name = "isNdContextKindWire")]
pub fn is_nd_context_kind_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_ND_CONTEXT_KIND_0)?;
        let out = &port::is_nd_context_kind(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_IS_ND_CONTEXT_0: wire::Schema = wire::Schema::Dyn;

/// `isNdContext` over the binary wire.
#[wasm_bindgen(js_name = "isNdContextWire")]
pub fn is_nd_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_ND_CONTEXT_0)?;
        let out = &port::is_nd_context(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_AS_ND_CONTEXT_0: wire::Schema = wire::Schema::Dyn;
static S_AS_ND_CONTEXT_OUT: wire::Schema = wire::Schema::Dyn;

/// `asNdContext` over the binary wire.
#[wasm_bindgen(js_name = "asNdContextWire")]
pub fn as_nd_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_ND_CONTEXT_0)?;
        let out = &port::as_nd_context(value)?;
        wire::write_value(w, out, &S_AS_ND_CONTEXT_OUT)?;
        Ok(())
    })
}

static S_CONTEXT_KEY_0: wire::Schema = wire::Schema::Dyn;
static S_CONTEXT_KEY_OUT: wire::Schema = wire::Schema::Str16;

/// `contextKey` over the binary wire.
#[wasm_bindgen(js_name = "contextKeyWire")]
pub fn context_key_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let context: serde_json::Value = wire::read_value(r, &S_CONTEXT_KEY_0)?;
        let out = &port::context_key(context)?;
        wire::write_value(w, out, &S_CONTEXT_KEY_OUT)?;
        Ok(())
    })
}

static S_SAME_CONTEXT_0: wire::Schema = wire::Schema::Dyn;
static S_SAME_CONTEXT_1: wire::Schema = wire::Schema::Dyn;

/// `sameContext` over the binary wire.
#[wasm_bindgen(js_name = "sameContextWire")]
pub fn same_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let left: serde_json::Value = wire::read_value(r, &S_SAME_CONTEXT_0)?;
        let right: serde_json::Value = wire::read_value(r, &S_SAME_CONTEXT_1)?;
        let out = &port::same_context(left, right)?;
        w.bool(*out);
        Ok(())
    })
}

static S_CONTEXT_KIND_0: wire::Schema = wire::Schema::Dyn;
static S_CONTEXT_KIND_OUT: wire::Schema = wire::Schema::Str16;

/// `contextKind` over the binary wire.
#[wasm_bindgen(js_name = "contextKindWire")]
pub fn context_kind_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let context: serde_json::Value = wire::read_value(r, &S_CONTEXT_KIND_0)?;
        let out = &port::context_kind(context)?;
        wire::write_value(w, out, &S_CONTEXT_KIND_OUT)?;
        Ok(())
    })
}

static S_DESCRIBE_CONTEXT_0: wire::Schema = wire::Schema::Dyn;
static S_DESCRIBE_CONTEXT_OUT: wire::Schema = wire::Schema::Str16;

/// `describeContext` over the binary wire.
#[wasm_bindgen(js_name = "describeContextWire")]
pub fn describe_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let context: serde_json::Value = wire::read_value(r, &S_DESCRIBE_CONTEXT_0)?;
        let out = &port::describe_context(context)?;
        wire::write_value(w, out, &S_DESCRIBE_CONTEXT_OUT)?;
        Ok(())
    })
}

static S_CONTRIBUTION_SUPPORTS_CONTEXT_1: wire::Schema = wire::Schema::Dyn;

/// `contributionSupportsContext` over the binary wire.
#[wasm_bindgen(js_name = "contributionSupportsContextWire")]
pub fn contribution_supports_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let supported: Vec<String> = r.list(|r| r.string16())?;
        let context: serde_json::Value = wire::read_value(r, &S_CONTRIBUTION_SUPPORTS_CONTEXT_1)?;
        let out = &port::contribution_supports_context(supported, context)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PERSONAL_CONTEXT_OUT: wire::Schema = wire::Schema::Obj(&[("kind", wire::Schema::Str16)]);

/// `personalContext` over the binary wire.
#[wasm_bindgen(js_name = "personalContextWire")]
pub fn personal_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::personal_context()?;
        wire::write_value(w, out, &S_PERSONAL_CONTEXT_OUT)?;
        Ok(())
    })
}
