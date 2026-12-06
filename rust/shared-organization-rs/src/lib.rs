//! JS bindings for `src/shared/organization.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `resolveMemberCapabilities`.
fn resolve_member_capabilities_inner(
    member: String,
    project_id: Option<String>,
) -> Result<String, String> {
    let member = crate::js::from_json(&member)?;
    let out = port::resolve_member_capabilities(member, project_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveMemberCapabilities")]
pub fn resolve_member_capabilities(
    member: String,
    project_id: Option<String>,
) -> Result<String, JsError> {
    resolve_member_capabilities_inner(member, project_id).map_err(|e| JsError::new(&e))
}

/// `hasMemberCapability`.
fn has_member_capability_inner(
    member: String,
    capability: String,
    project_id: Option<String>,
) -> Result<bool, String> {
    let member = crate::js::from_json(&member)?;
    let out = port::has_member_capability(member, capability, project_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "hasMemberCapability")]
pub fn has_member_capability(
    member: String,
    capability: String,
    project_id: Option<String>,
) -> Result<bool, JsError> {
    has_member_capability_inner(member, capability, project_id).map_err(|e| JsError::new(&e))
}

/// `isPersonalProject`.
fn is_personal_project_inner(project_id: Option<String>) -> Result<bool, String> {
    let out = port::is_personal_project(project_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isPersonalProject")]
pub fn is_personal_project(project_id: Option<String>) -> Result<bool, JsError> {
    is_personal_project_inner(project_id).map_err(|e| JsError::new(&e))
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

static S_RESOLVE_MEMBER_CAPABILITIES_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("companyId", wire::Schema::Str16),
    ("displayName", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("status", wire::Schema::Str16),
    ("accessRole", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "capabilities",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "projectGrants",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("projectId", wire::Schema::Str16),
            ("role", wire::Schema::Str16),
        ]))),
    ),
    ("createdAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
]);
static S_RESOLVE_MEMBER_CAPABILITIES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Str16);

/// `resolveMemberCapabilities` over the binary wire.
#[wasm_bindgen(js_name = "resolveMemberCapabilitiesWire")]
pub fn resolve_member_capabilities_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let member: serde_json::Value = wire::read_value(r, &S_RESOLVE_MEMBER_CAPABILITIES_0)?;
        let project_id: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::resolve_member_capabilities(member, project_id)?;
        wire::write_value(w, out, &S_RESOLVE_MEMBER_CAPABILITIES_OUT)?;
        Ok(())
    })
}

static S_HAS_MEMBER_CAPABILITY_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("companyId", wire::Schema::Str16),
    ("displayName", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("status", wire::Schema::Str16),
    ("accessRole", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "capabilities",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "projectGrants",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("projectId", wire::Schema::Str16),
            ("role", wire::Schema::Str16),
        ]))),
    ),
    ("createdAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
]);

/// `hasMemberCapability` over the binary wire.
#[wasm_bindgen(js_name = "hasMemberCapabilityWire")]
pub fn has_member_capability_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let member: serde_json::Value = wire::read_value(r, &S_HAS_MEMBER_CAPABILITY_0)?;
        let capability: String = r.string16()?;
        let project_id: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::has_member_capability(member, capability, project_id)?;
        w.bool(*out);
        Ok(())
    })
}
