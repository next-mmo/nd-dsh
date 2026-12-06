//! JS bindings for `src/shared/session-project-scope.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isSessionInProjectScope`.
fn is_session_in_project_scope_inner(
    session_id: String,
    active_project_id: Option<String>,
    session_projects: String,
) -> Result<bool, String> {
    let session_projects = crate::js::from_json(&session_projects)?;
    let out = port::is_session_in_project_scope(session_id, active_project_id, session_projects)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isSessionInProjectScope")]
pub fn is_session_in_project_scope(
    session_id: String,
    active_project_id: Option<String>,
    session_projects: String,
) -> Result<bool, JsError> {
    is_session_in_project_scope_inner(session_id, active_project_id, session_projects)
        .map_err(|e| JsError::new(&e))
}

/// `filterSessionsInProjectScope`.
fn filter_sessions_in_project_scope_inner(
    items_val: String,
    active_project_id: Option<String>,
    session_projects: String,
) -> Result<String, String> {
    let items_val = crate::js::from_json(&items_val)?;
    let session_projects = crate::js::from_json(&session_projects)?;
    let out =
        port::filter_sessions_in_project_scope(items_val, active_project_id, session_projects)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "filterSessionsInProjectScope")]
pub fn filter_sessions_in_project_scope(
    items_val: String,
    active_project_id: Option<String>,
    session_projects: String,
) -> Result<String, JsError> {
    filter_sessions_in_project_scope_inner(items_val, active_project_id, session_projects)
        .map_err(|e| JsError::new(&e))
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

static S_IS_SESSION_IN_PROJECT_SCOPE_2: wire::Schema = wire::Schema::Dyn;

/// `isSessionInProjectScope` over the binary wire.
#[wasm_bindgen(js_name = "isSessionInProjectScopeWire")]
pub fn is_session_in_project_scope_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let session_id: String = r.string16()?;
        let active_project_id: Option<String> = r.opt_js(|r| r.string16())?;
        let session_projects: serde_json::Value =
            wire::read_value(r, &S_IS_SESSION_IN_PROJECT_SCOPE_2)?;
        let out =
            &port::is_session_in_project_scope(session_id, active_project_id, session_projects)?;
        w.bool(*out);
        Ok(())
    })
}

static S_FILTER_SESSIONS_IN_PROJECT_SCOPE_0: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("sessionId", wire::Schema::Str16),
        ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));
static S_FILTER_SESSIONS_IN_PROJECT_SCOPE_2: wire::Schema = wire::Schema::Dyn;
static S_FILTER_SESSIONS_IN_PROJECT_SCOPE_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("sessionId", wire::Schema::Str16),
        ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));

/// `filterSessionsInProjectScope` over the binary wire.
#[wasm_bindgen(js_name = "filterSessionsInProjectScopeWire")]
pub fn filter_sessions_in_project_scope_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let items_val: serde_json::Value =
            wire::read_value(r, &S_FILTER_SESSIONS_IN_PROJECT_SCOPE_0)?;
        let active_project_id: Option<String> = r.opt_js(|r| r.string16())?;
        let session_projects: serde_json::Value =
            wire::read_value(r, &S_FILTER_SESSIONS_IN_PROJECT_SCOPE_2)?;
        let out = &port::filter_sessions_in_project_scope(
            items_val,
            active_project_id,
            session_projects,
        )?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_FILTER_SESSIONS_IN_PROJECT_SCOPE_OUT.inner())?;
        }
        Ok(())
    })
}
