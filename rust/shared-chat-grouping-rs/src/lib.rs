//! JS bindings for `src/shared/chat-grouping.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `groupEntries`.
fn group_entries_inner(entries_val: String) -> Result<String, String> {
    let entries_val = crate::js::from_json(&entries_val)?;
    let out = port::group_entries(entries_val)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "groupEntries")]
pub fn group_entries(entries_val: String) -> Result<String, JsError> {
    group_entries_inner(entries_val).map_err(|e| JsError::new(&e))
}

/// `toolPreview`.
fn tool_preview_inner(t: String) -> Result<Option<String>, String> {
    let t = crate::js::from_json(&t)?;
    let out = port::tool_preview(t)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "toolPreview")]
pub fn tool_preview(t: String) -> Result<Option<String>, JsError> {
    tool_preview_inner(t).map_err(|e| JsError::new(&e))
}

/// `parseFileChanges`.
fn parse_file_changes_inner(args: String) -> Result<String, String> {
    let args = crate::js::from_json(&args)?;
    let out = port::parse_file_changes(args)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseFileChanges")]
pub fn parse_file_changes(args: String) -> Result<String, JsError> {
    parse_file_changes_inner(args).map_err(|e| JsError::new(&e))
}

/// `sumFileChanges`.
fn sum_file_changes_inner(changes_val: String) -> Result<String, String> {
    let changes_val = crate::js::from_json(&changes_val)?;
    let out = port::sum_file_changes(changes_val)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "sumFileChanges")]
pub fn sum_file_changes(changes_val: String) -> Result<String, JsError> {
    sum_file_changes_inner(changes_val).map_err(|e| JsError::new(&e))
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

static S_GROUP_ENTRIES_0: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_GROUP_ENTRIES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);

/// `groupEntries` over the binary wire.
#[wasm_bindgen(js_name = "groupEntriesWire")]
pub fn group_entries_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let entries_val: serde_json::Value = wire::read_value(r, &S_GROUP_ENTRIES_0)?;
        let out = &port::group_entries(entries_val)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_GROUP_ENTRIES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_TOOL_PREVIEW_0: wire::Schema = wire::Schema::Dyn;

/// `toolPreview` over the binary wire.
#[wasm_bindgen(js_name = "toolPreviewWire")]
pub fn tool_preview_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let t: serde_json::Value = wire::read_value(r, &S_TOOL_PREVIEW_0)?;
        let out = &port::tool_preview(t)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_PARSE_FILE_CHANGES_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_FILE_CHANGES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("path", wire::Schema::Str16),
    ("action", wire::Schema::Str16),
    ("added", wire::Schema::Num),
    ("removed", wire::Schema::Num),
]));

/// `parseFileChanges` over the binary wire.
#[wasm_bindgen(js_name = "parseFileChangesWire")]
pub fn parse_file_changes_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let args: serde_json::Value = wire::read_value(r, &S_PARSE_FILE_CHANGES_0)?;
        let out = &port::parse_file_changes(args)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_FILE_CHANGES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_SUM_FILE_CHANGES_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("path", wire::Schema::Str16),
    ("action", wire::Schema::Str16),
    ("added", wire::Schema::Num),
    ("removed", wire::Schema::Num),
]));
static S_SUM_FILE_CHANGES_OUT: wire::Schema = wire::Schema::Obj(&[
    ("added", wire::Schema::Num),
    ("removed", wire::Schema::Num),
    ("files", wire::Schema::Num),
]);

/// `sumFileChanges` over the binary wire.
#[wasm_bindgen(js_name = "sumFileChangesWire")]
pub fn sum_file_changes_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let changes_val: serde_json::Value = wire::read_value(r, &S_SUM_FILE_CHANGES_0)?;
        let out = &port::sum_file_changes(changes_val)?;
        wire::write_value(w, out, &S_SUM_FILE_CHANGES_OUT)?;
        Ok(())
    })
}
