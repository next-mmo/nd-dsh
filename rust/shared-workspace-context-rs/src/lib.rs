//! JS bindings for `src/shared/workspace-context.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `workspaceContextForPersona`.
fn workspace_context_for_persona_inner(workspace: String) -> Result<String, String> {
    let workspace = crate::js::from_json(&workspace)?;
    let out = port::workspace_context_for_persona(workspace)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "workspaceContextForPersona")]
pub fn workspace_context_for_persona(workspace: String) -> Result<String, JsError> {
    workspace_context_for_persona_inner(workspace).map_err(|e| JsError::new(&e))
}

/// `appendWorkspaceContext`.
fn append_workspace_context_inner(
    prompt: String,
    workspace: String,
    working_directory: String,
) -> Result<String, String> {
    let workspace = crate::js::from_json(&workspace)?;
    let working_directory = crate::js::from_json(&working_directory)?;
    let out = port::append_workspace_context(prompt, workspace, working_directory)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "appendWorkspaceContext")]
pub fn append_workspace_context(
    prompt: String,
    workspace: String,
    working_directory: String,
) -> Result<String, JsError> {
    append_workspace_context_inner(prompt, workspace, working_directory)
        .map_err(|e| JsError::new(&e))
}

/// `stripWorkspaceContext`.
fn strip_workspace_context_inner(value: String) -> Result<String, String> {
    let out = port::strip_workspace_context(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stripWorkspaceContext")]
pub fn strip_workspace_context(value: String) -> Result<String, JsError> {
    strip_workspace_context_inner(value).map_err(|e| JsError::new(&e))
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

static S_WORKSPACE_CONTEXT_FOR_PERSONA_0: wire::Schema = wire::Schema::Obj(&[
    ("root", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("selectedByUser", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("binding", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyName", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyMission", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("projectName", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "projectObjective",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    ("projectStatus", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "projectWorkspacePath",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    ("warning", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `workspaceContextForPersona` over the binary wire.
#[wasm_bindgen(js_name = "workspaceContextForPersonaWire")]
pub fn workspace_context_for_persona_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let workspace: serde_json::Value = wire::read_value(r, &S_WORKSPACE_CONTEXT_FOR_PERSONA_0)?;
        let out = &port::workspace_context_for_persona(workspace)?;
        w.string16(out);
        Ok(())
    })
}

static S_APPEND_WORKSPACE_CONTEXT_1: wire::Schema = wire::Schema::Obj(&[
    ("root", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("selectedByUser", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("binding", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyName", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("companyMission", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("projectName", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "projectObjective",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    ("projectStatus", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "projectWorkspacePath",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    ("warning", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_APPEND_WORKSPACE_CONTEXT_2: wire::Schema = wire::Schema::Dyn;

/// `appendWorkspaceContext` over the binary wire.
#[wasm_bindgen(js_name = "appendWorkspaceContextWire")]
pub fn append_workspace_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let prompt: String = r.string16()?;
        let workspace: serde_json::Value = wire::read_value(r, &S_APPEND_WORKSPACE_CONTEXT_1)?;
        let working_directory: serde_json::Value =
            wire::read_value(r, &S_APPEND_WORKSPACE_CONTEXT_2)?;
        let out = &port::append_workspace_context(prompt, workspace, working_directory)?;
        w.string16(out);
        Ok(())
    })
}
