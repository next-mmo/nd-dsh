//! JS bindings for `src/shared/prompt-shield.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `promptShieldCategoryAction`.
fn prompt_shield_category_action_inner(settings: String, id: String) -> Result<String, String> {
    let settings = crate::js::from_json(&settings)?;
    let out = port::prompt_shield_category_action(settings, id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "promptShieldCategoryAction")]
pub fn prompt_shield_category_action(settings: String, id: String) -> Result<String, JsError> {
    prompt_shield_category_action_inner(settings, id).map_err(|e| JsError::new(&e))
}

/// `describePromptShieldCategories`.
fn describe_prompt_shield_categories_inner(settings: String) -> Result<String, String> {
    let settings = crate::js::from_json(&settings)?;
    let out = port::describe_prompt_shield_categories(settings)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "describePromptShieldCategories")]
pub fn describe_prompt_shield_categories(settings: String) -> Result<String, JsError> {
    describe_prompt_shield_categories_inner(settings).map_err(|e| JsError::new(&e))
}

/// `parsePromptShieldBlockedError`.
fn parse_prompt_shield_blocked_error_inner(message: String) -> Result<String, String> {
    let out = port::parse_prompt_shield_blocked_error(message)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parsePromptShieldBlockedError")]
pub fn parse_prompt_shield_blocked_error(message: String) -> Result<String, JsError> {
    parse_prompt_shield_blocked_error_inner(message).map_err(|e| JsError::new(&e))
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

static S_PROMPT_SHIELD_CATEGORY_ACTION_0: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("enabled", wire::Schema::Bool),
    ("normalize", wire::Schema::Bool),
    ("actions", wire::Schema::Dyn),
    (
        "custom",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("label", wire::Schema::Str16),
            ("pattern", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
        ])),
    ),
]);
static S_PROMPT_SHIELD_CATEGORY_ACTION_OUT: wire::Schema = wire::Schema::Str16;

/// `promptShieldCategoryAction` over the binary wire.
#[wasm_bindgen(js_name = "promptShieldCategoryActionWire")]
pub fn prompt_shield_category_action_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let settings: serde_json::Value = wire::read_value(r, &S_PROMPT_SHIELD_CATEGORY_ACTION_0)?;
        let id: String = r.string16()?;
        let out = &port::prompt_shield_category_action(settings, id)?;
        wire::write_value(w, out, &S_PROMPT_SHIELD_CATEGORY_ACTION_OUT)?;
        Ok(())
    })
}

static S_DESCRIBE_PROMPT_SHIELD_CATEGORIES_0: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("enabled", wire::Schema::Bool),
    ("normalize", wire::Schema::Bool),
    ("actions", wire::Schema::Dyn),
    (
        "custom",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("label", wire::Schema::Str16),
            ("pattern", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
        ])),
    ),
]);
static S_DESCRIBE_PROMPT_SHIELD_CATEGORIES_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("label", wire::Schema::Str16),
        ("description", wire::Schema::Str16),
        ("defaultAction", wire::Schema::Str16),
        ("action", wire::Schema::Str16),
        ("builtin", wire::Schema::Bool),
        ("pattern", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));

/// `describePromptShieldCategories` over the binary wire.
#[wasm_bindgen(js_name = "describePromptShieldCategoriesWire")]
pub fn describe_prompt_shield_categories_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let settings: serde_json::Value =
            wire::read_value(r, &S_DESCRIBE_PROMPT_SHIELD_CATEGORIES_0)?;
        let out = &port::describe_prompt_shield_categories(settings)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_DESCRIBE_PROMPT_SHIELD_CATEGORIES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_PARSE_PROMPT_SHIELD_BLOCKED_ERROR_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        (
            "findings",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("categoryId", wire::Schema::Str16),
                ("label", wire::Schema::Str16),
                ("action", wire::Schema::Str16),
                ("count", wire::Schema::Num),
            ])),
        ),
        ("preview", wire::Schema::Str16),
        ("previewTruncated", wire::Schema::Bool),
    ]));

/// `parsePromptShieldBlockedError` over the binary wire.
#[wasm_bindgen(js_name = "parsePromptShieldBlockedErrorWire")]
pub fn parse_prompt_shield_blocked_error_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let message: String = r.string16()?;
        let out = &port::parse_prompt_shield_blocked_error(message)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_PROMPT_SHIELD_BLOCKED_ERROR_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}
