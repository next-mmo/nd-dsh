//! JS bindings for `src/shared/skill-catalog.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `parseSkillCatalog`.
fn parse_skill_catalog_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_skill_catalog(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseSkillCatalog")]
pub fn parse_skill_catalog(value: String) -> Result<String, JsError> {
    parse_skill_catalog_inner(value).map_err(|e| JsError::new(&e))
}

/// `skillSelectionScope`.
fn skill_selection_scope_inner(selection: String, owner: String) -> Result<Option<String>, String> {
    let selection = crate::js::from_json(&selection)?;
    let out = port::skill_selection_scope(selection, owner)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "skillSelectionScope")]
pub fn skill_selection_scope(selection: String, owner: String) -> Result<Option<String>, JsError> {
    skill_selection_scope_inner(selection, owner).map_err(|e| JsError::new(&e))
}

/// `openSkillPicker`.
fn open_skill_picker_inner(prompt: String) -> Result<String, String> {
    let out = port::open_skill_picker(prompt)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "openSkillPicker")]
pub fn open_skill_picker(prompt: String) -> Result<String, JsError> {
    open_skill_picker_inner(prompt).map_err(|e| JsError::new(&e))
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

static S_PARSE_SKILL_CATALOG_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_SKILL_CATALOG_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("whenToUse", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("displayName", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("source", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("selectionId", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `parseSkillCatalog` over the binary wire.
#[wasm_bindgen(js_name = "parseSkillCatalogWire")]
pub fn parse_skill_catalog_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_SKILL_CATALOG_0)?;
        let out = &port::parse_skill_catalog(value)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_SKILL_CATALOG_OUT.inner())?;
        }
        Ok(())
    })
}

static S_SKILL_SELECTION_SCOPE_0: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("owner", wire::Schema::Str16),
    ("scope", wire::Schema::Str16),
]));

/// `skillSelectionScope` over the binary wire.
#[wasm_bindgen(js_name = "skillSelectionScopeWire")]
pub fn skill_selection_scope_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let selection: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_SKILL_SELECTION_SCOPE_0.inner()))?;
        let owner: String = r.string16()?;
        let out = &port::skill_selection_scope(selection, owner)?;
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

static S_OPEN_SKILL_PICKER_OUT: wire::Schema =
    wire::Schema::Obj(&[("value", wire::Schema::Str16), ("caret", wire::Schema::Num)]);

/// `openSkillPicker` over the binary wire.
#[wasm_bindgen(js_name = "openSkillPickerWire")]
pub fn open_skill_picker_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let prompt: String = r.string16()?;
        let out = &port::open_skill_picker(prompt)?;
        wire::write_value(w, out, &S_OPEN_SKILL_PICKER_OUT)?;
        Ok(())
    })
}
