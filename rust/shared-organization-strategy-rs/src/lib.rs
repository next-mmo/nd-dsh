//! JS bindings for `src/shared/organization-strategy.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `releaseReadinessFrom`.
fn release_readiness_from_inner(
    project_id: String,
    tasks: String,
    control: String,
) -> Result<String, String> {
    let tasks = crate::js::from_json(&tasks)?;
    let control = crate::js::from_json(&control)?;
    let out = port::release_readiness_from(project_id, tasks, control)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "releaseReadinessFrom")]
pub fn release_readiness_from(
    project_id: String,
    tasks: String,
    control: String,
) -> Result<String, JsError> {
    release_readiness_from_inner(project_id, tasks, control).map_err(|e| JsError::new(&e))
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

static S_RELEASE_READINESS_FROM_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("projectId", wire::Schema::Str16),
    ("status", wire::Schema::Str16),
]));
static S_RELEASE_READINESS_FROM_2: wire::Schema = wire::Schema::Dyn;
static S_RELEASE_READINESS_FROM_OUT: wire::Schema = wire::Schema::Obj(&[
    ("projectId", wire::Schema::Str16),
    ("state", wire::Schema::Str16),
    ("totalTasks", wire::Schema::Num),
    ("completedTasks", wire::Schema::Num),
    ("verifiedTasks", wire::Schema::Num),
    ("missingEvidenceTasks", wire::Schema::Num),
    ("staleEvidenceTasks", wire::Schema::Num),
    ("runningTasks", wire::Schema::Num),
    ("blockedTasks", wire::Schema::Num),
    ("blockers", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `releaseReadinessFrom` over the binary wire.
#[wasm_bindgen(js_name = "releaseReadinessFromWire")]
pub fn release_readiness_from_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let project_id: String = r.string16()?;
        let tasks: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_RELEASE_READINESS_FROM_1.inner()))?;
        let control: serde_json::Value = wire::read_value(r, &S_RELEASE_READINESS_FROM_2)?;
        let out = &port::release_readiness_from(project_id, tasks, control)?;
        wire::write_value(w, out, &S_RELEASE_READINESS_FROM_OUT)?;
        Ok(())
    })
}
