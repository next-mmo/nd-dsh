//! JS bindings for `src/shared/model-catalog.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `restrictDeepSeekCatalog`.
fn restrict_deep_seek_catalog_inner(catalog: String, providers: String) -> Result<String, String> {
    let catalog = crate::js::from_json(&catalog)?;
    let providers = crate::js::from_json(&providers)?;
    let out = port::restrict_deep_seek_catalog(catalog, providers)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "restrictDeepSeekCatalog")]
pub fn restrict_deep_seek_catalog(catalog: String, providers: String) -> Result<String, JsError> {
    restrict_deep_seek_catalog_inner(catalog, providers).map_err(|e| JsError::new(&e))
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

static S_RESTRICT_DEEP_SEEK_CATALOG_0: wire::Schema = wire::Schema::Obj(&[
    (
        "current",
        wire::Schema::Obj(&[
            ("provider", wire::Schema::Str16),
            ("model", wire::Schema::Str16),
            ("reasoningEffort", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("routable", wire::Schema::Bool),
    (
        "groups",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("models", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "failures",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
        ])),
    ),
]);
static S_RESTRICT_DEEP_SEEK_CATALOG_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("enabled", wire::Schema::Bool),
    ("baseUrl", wire::Schema::Str16),
    ("apiFormat", wire::Schema::Str16),
    ("apiKey", wire::Schema::Str16),
    ("hasApiKey", wire::Schema::OptJs(&wire::Schema::Bool)),
    (
        "models",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("context", wire::Schema::Str16),
            ("inputTypes", wire::Schema::Dyn),
            ("maxOutputTokens", wire::Schema::OptJs(&wire::Schema::Num)),
        ])),
    ),
    (
        "headers",
        wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Str16)),
    ),
    ("maxRetries", wire::Schema::OptJs(&wire::Schema::Num)),
]));
static S_RESTRICT_DEEP_SEEK_CATALOG_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "current",
        wire::Schema::Obj(&[
            ("provider", wire::Schema::Str16),
            ("model", wire::Schema::Str16),
            ("reasoningEffort", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("routable", wire::Schema::Bool),
    (
        "groups",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("models", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "failures",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
        ])),
    ),
]);

/// `restrictDeepSeekCatalog` over the binary wire.
#[wasm_bindgen(js_name = "restrictDeepSeekCatalogWire")]
pub fn restrict_deep_seek_catalog_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let catalog: serde_json::Value = wire::read_value(r, &S_RESTRICT_DEEP_SEEK_CATALOG_0)?;
        let providers: serde_json::Value = wire::read_value(r, &S_RESTRICT_DEEP_SEEK_CATALOG_1)?;
        let out = &port::restrict_deep_seek_catalog(catalog, providers)?;
        wire::write_value(w, out, &S_RESTRICT_DEEP_SEEK_CATALOG_OUT)?;
        Ok(())
    })
}
