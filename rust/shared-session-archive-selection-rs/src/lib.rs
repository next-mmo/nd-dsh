//! JS bindings for `src/shared/session-archive-selection.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `archiveableVisibleSessionIds`.
fn archiveable_visible_session_ids_inner(
    sessions_val: String,
    engine_sessions_val: String,
    active_session_id: Option<String>,
) -> Result<String, String> {
    let sessions_val = crate::js::from_json(&sessions_val)?;
    let engine_sessions_val = crate::js::from_json(&engine_sessions_val)?;
    let out = port::archiveable_visible_session_ids(
        sessions_val,
        engine_sessions_val,
        active_session_id,
    )?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "archiveableVisibleSessionIds")]
pub fn archiveable_visible_session_ids(
    sessions_val: String,
    engine_sessions_val: String,
    active_session_id: Option<String>,
) -> Result<String, JsError> {
    archiveable_visible_session_ids_inner(sessions_val, engine_sessions_val, active_session_id)
        .map_err(|e| JsError::new(&e))
}

/// `cleanThreadTitle`.
fn clean_thread_title_inner(
    raw_title: Option<String>,
    fallback: Option<String>,
) -> Result<String, String> {
    let out = port::clean_thread_title(raw_title, fallback)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "cleanThreadTitle")]
pub fn clean_thread_title(
    raw_title: Option<String>,
    fallback: Option<String>,
) -> Result<String, JsError> {
    clean_thread_title_inner(raw_title, fallback).map_err(|e| JsError::new(&e))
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

static S_ARCHIVEABLE_VISIBLE_SESSION_IDS_0: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("sessionId", wire::Schema::Str16),
        ("updatedAt", wire::Schema::Num),
        ("running", wire::Schema::Bool),
        ("blank", wire::Schema::Bool),
        ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("agentPreset", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
        (
            "projections",
            wire::Schema::OptJs(&wire::Schema::Obj(&[
                ("asOfSeq", wire::Schema::Num),
                ("values", wire::Schema::Map16(&wire::Schema::Dyn)),
            ])),
        ),
    ]));
static S_ARCHIVEABLE_VISIBLE_SESSION_IDS_1: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("sessionId", wire::Schema::Str16),
        ("engineId", wire::Schema::Str16),
        ("title", wire::Schema::Str16),
        ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("createdAt", wire::Schema::Num),
        ("updatedAt", wire::Schema::Num),
        ("running", wire::Schema::Bool),
        ("hidden", wire::Schema::OptJs(&wire::Schema::Bool)),
        ("browserTabId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
    ]));
static S_ARCHIVEABLE_VISIBLE_SESSION_IDS_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Str16);

/// `archiveableVisibleSessionIds` over the binary wire.
#[wasm_bindgen(js_name = "archiveableVisibleSessionIdsWire")]
pub fn archiveable_visible_session_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let sessions_val: serde_json::Value =
            wire::read_value(r, &S_ARCHIVEABLE_VISIBLE_SESSION_IDS_0)?;
        let engine_sessions_val: serde_json::Value =
            wire::read_value(r, &S_ARCHIVEABLE_VISIBLE_SESSION_IDS_1)?;
        let active_session_id: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::archiveable_visible_session_ids(
            sessions_val,
            engine_sessions_val,
            active_session_id,
        )?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_ARCHIVEABLE_VISIBLE_SESSION_IDS_OUT.inner())?;
        }
        Ok(())
    })
}
