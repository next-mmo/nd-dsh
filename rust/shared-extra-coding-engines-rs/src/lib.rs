//! JS bindings for `src/shared/extra-coding-engines.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `buildExtraCodingEngineCatalog`.
fn build_extra_coding_engine_catalog_inner(availability: String) -> Result<String, String> {
    let availability = crate::js::from_json(&availability)?;
    let out = port::build_extra_coding_engine_catalog(availability)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildExtraCodingEngineCatalog")]
pub fn build_extra_coding_engine_catalog(availability: String) -> Result<String, JsError> {
    build_extra_coding_engine_catalog_inner(availability).map_err(|e| JsError::new(&e))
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

static S_BUILD_EXTRA_CODING_ENGINE_CATALOG_0: wire::Schema = wire::Schema::Obj(&[
    ("opencodeCliReady", wire::Schema::Bool),
    ("gooseCliReady", wire::Schema::Bool),
    ("jcodeCliReady", wire::Schema::Bool),
    ("hermesCliReady", wire::Schema::Bool),
    ("minimaxCliReady", wire::Schema::Bool),
]);
static S_BUILD_EXTRA_CODING_ENGINE_CATALOG_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("integration", wire::Schema::Str16),
        ("available", wire::Schema::Bool),
        ("description", wire::Schema::Str16),
        (
            "unavailableReason",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "capabilities",
            wire::Schema::Obj(&[
                ("workspace", wire::Schema::Bool),
                ("filesystem", wire::Schema::Bool),
                ("shell", wire::Schema::Bool),
                ("browser", wire::Schema::Bool),
                ("skills", wire::Schema::Bool),
                ("mcp", wire::Schema::Bool),
                ("modelProviderRouting", wire::Schema::Bool),
                (
                    "nativeModelSelection",
                    wire::Schema::OptJs(&wire::Schema::Bool),
                ),
                ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
                ("humanApprovals", wire::Schema::Bool),
                ("streaming", wire::Schema::Bool),
                ("persistentSessions", wire::Schema::Bool),
            ]),
        ),
        (
            "workerInstructions",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "installHelp",
            wire::Schema::OptJs(&wire::Schema::Obj(&[
                ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
                ("command", wire::Schema::Dyn),
            ])),
        ),
    ]));

/// `buildExtraCodingEngineCatalog` over the binary wire.
#[wasm_bindgen(js_name = "buildExtraCodingEngineCatalogWire")]
pub fn build_extra_coding_engine_catalog_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let availability: serde_json::Value =
            wire::read_value(r, &S_BUILD_EXTRA_CODING_ENGINE_CATALOG_0)?;
        let out = &port::build_extra_coding_engine_catalog(availability)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_EXTRA_CODING_ENGINE_CATALOG_OUT.inner())?;
        }
        Ok(())
    })
}
