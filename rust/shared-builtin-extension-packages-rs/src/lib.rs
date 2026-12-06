//! JS bindings for `src/shared/builtin-extension-packages.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `defaultActivationContexts`.
fn default_activation_contexts_inner(manifest: String) -> Result<Vec<String>, String> {
    let manifest = crate::js::from_json(&manifest)?;
    let out = port::default_activation_contexts(manifest)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "defaultActivationContexts")]
pub fn default_activation_contexts(manifest: String) -> Result<Vec<String>, JsError> {
    default_activation_contexts_inner(manifest).map_err(|e| JsError::new(&e))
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

static S_DEFAULT_ACTIVATION_CONTEXTS_0: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Dyn),
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("apiVersion", wire::Schema::Num),
    ("contexts", wire::Schema::List(&wire::Schema::Str16)),
    ("permissions", wire::Schema::List(&wire::Schema::Dyn)),
    (
        "settings",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("type", wire::Schema::Str16),
            ("default", wire::Schema::Dyn),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "contributions",
        wire::Schema::Obj(&[
            (
                "tools",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("toolName", wire::Schema::Dyn),
                ])),
            ),
            (
                "skills",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("instructions", wire::Schema::Dyn),
                ])),
            ),
            (
                "commands",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("keywords", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("openViewId", wire::Schema::Dyn),
                    ("startsAgent", wire::Schema::Dyn),
                ])),
            ),
            (
                "views",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("kind", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("itemTitleKey", wire::Schema::Dyn),
                    ("itemBodyKey", wire::Schema::Dyn),
                    ("entry", wire::Schema::Dyn),
                    ("refreshIntervalMs", wire::Schema::Dyn),
                    ("actions", wire::Schema::Dyn),
                ])),
            ),
            (
                "workflows",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("pluginId", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "executable",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("command", wire::Schema::Str16),
            ("args", wire::Schema::List(&wire::Schema::Str16)),
            ("env", wire::Schema::Map16(&wire::Schema::Str16)),
        ])),
    ),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `defaultActivationContexts` over the binary wire.
#[wasm_bindgen(js_name = "defaultActivationContextsWire")]
pub fn default_activation_contexts_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let manifest: serde_json::Value = wire::read_value(r, &S_DEFAULT_ACTIVATION_CONTEXTS_0)?;
        let out = &port::default_activation_contexts(manifest)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}
