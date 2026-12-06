//! JS bindings for `src/shared/session-tree.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `buildSessionTree`.
fn build_session_tree_inner(sessions: String) -> Result<String, String> {
    let sessions = crate::js::from_json(&sessions)?;
    let out = port::build_session_tree(sessions)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildSessionTree")]
pub fn build_session_tree(sessions: String) -> Result<String, JsError> {
    build_session_tree_inner(sessions).map_err(|e| JsError::new(&e))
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

static S_BUILD_SESSION_TREE_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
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
static S_BUILD_SESSION_TREE_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "session",
        wire::Schema::Obj(&[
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
                    ("values", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "children",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("session", wire::Schema::Dyn),
            ("children", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
]));

/// `buildSessionTree` over the binary wire.
#[wasm_bindgen(js_name = "buildSessionTreeWire")]
pub fn build_session_tree_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let sessions: serde_json::Value = wire::read_value(r, &S_BUILD_SESSION_TREE_0)?;
        let out = &port::build_session_tree(sessions)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_SESSION_TREE_OUT.inner())?;
        }
        Ok(())
    })
}
