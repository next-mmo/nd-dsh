//! JS bindings for `src/shared/browser-chrome-popup.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `asBrowserChromePopupAnchor`.
fn as_browser_chrome_popup_anchor_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_browser_chrome_popup_anchor(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asBrowserChromePopupAnchor")]
pub fn as_browser_chrome_popup_anchor(value: String) -> Result<String, JsError> {
    as_browser_chrome_popup_anchor_inner(value).map_err(|e| JsError::new(&e))
}

/// `asBrowserChromePopupOpenRequest`.
fn as_browser_chrome_popup_open_request_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_browser_chrome_popup_open_request(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asBrowserChromePopupOpenRequest")]
pub fn as_browser_chrome_popup_open_request(value: String) -> Result<String, JsError> {
    as_browser_chrome_popup_open_request_inner(value).map_err(|e| JsError::new(&e))
}

/// `asBrowserChromePopupSize`.
fn as_browser_chrome_popup_size_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_browser_chrome_popup_size(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asBrowserChromePopupSize")]
pub fn as_browser_chrome_popup_size(value: String) -> Result<String, JsError> {
    as_browser_chrome_popup_size_inner(value).map_err(|e| JsError::new(&e))
}

/// `asBrowserChromePopupModel`.
fn as_browser_chrome_popup_model_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_browser_chrome_popup_model(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asBrowserChromePopupModel")]
pub fn as_browser_chrome_popup_model(value: String) -> Result<String, JsError> {
    as_browser_chrome_popup_model_inner(value).map_err(|e| JsError::new(&e))
}

/// `asBrowserChromePopupAction`.
fn as_browser_chrome_popup_action_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_browser_chrome_popup_action(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "asBrowserChromePopupAction")]
pub fn as_browser_chrome_popup_action(value: String) -> Result<String, JsError> {
    as_browser_chrome_popup_action_inner(value).map_err(|e| JsError::new(&e))
}

/// `browserChromePopupActionDismisses`.
fn browser_chrome_popup_action_dismisses_inner(action: String) -> Result<bool, String> {
    let action = crate::js::from_json(&action)?;
    let out = port::browser_chrome_popup_action_dismisses(action)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "browserChromePopupActionDismisses")]
pub fn browser_chrome_popup_action_dismisses(action: String) -> Result<bool, JsError> {
    browser_chrome_popup_action_dismisses_inner(action).map_err(|e| JsError::new(&e))
}

/// `browserChromePopupBounds`.
fn browser_chrome_popup_bounds_inner(
    anchor: String,
    card: String,
    content: String,
    gap: Option<f64>,
) -> Result<String, String> {
    let anchor = crate::js::from_json(&anchor)?;
    let card = crate::js::from_json(&card)?;
    let content = crate::js::from_json(&content)?;
    let out = port::browser_chrome_popup_bounds(anchor, card, content, gap)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "browserChromePopupBounds")]
pub fn browser_chrome_popup_bounds(
    anchor: String,
    card: String,
    content: String,
    gap: Option<f64>,
) -> Result<String, JsError> {
    browser_chrome_popup_bounds_inner(anchor, card, content, gap).map_err(|e| JsError::new(&e))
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

static S_AS_BROWSER_CHROME_POPUP_ANCHOR_0: wire::Schema = wire::Schema::Dyn;
static S_AS_BROWSER_CHROME_POPUP_ANCHOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("x", wire::Schema::Num),
    ("y", wire::Schema::Num),
    ("width", wire::Schema::Num),
    ("height", wire::Schema::Num),
]);

/// `asBrowserChromePopupAnchor` over the binary wire.
#[wasm_bindgen(js_name = "asBrowserChromePopupAnchorWire")]
pub fn as_browser_chrome_popup_anchor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_BROWSER_CHROME_POPUP_ANCHOR_0)?;
        let out = &port::as_browser_chrome_popup_anchor(value)?;
        wire::write_value(w, out, &S_AS_BROWSER_CHROME_POPUP_ANCHOR_OUT)?;
        Ok(())
    })
}

static S_AS_BROWSER_CHROME_POPUP_OPEN_REQUEST_0: wire::Schema = wire::Schema::Dyn;
static S_AS_BROWSER_CHROME_POPUP_OPEN_REQUEST_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "anchor",
        wire::Schema::Obj(&[
            ("x", wire::Schema::Num),
            ("y", wire::Schema::Num),
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
        ]),
    ),
    ("model", wire::Schema::Dyn),
]);

/// `asBrowserChromePopupOpenRequest` over the binary wire.
#[wasm_bindgen(js_name = "asBrowserChromePopupOpenRequestWire")]
pub fn as_browser_chrome_popup_open_request_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value =
            wire::read_value(r, &S_AS_BROWSER_CHROME_POPUP_OPEN_REQUEST_0)?;
        let out = &port::as_browser_chrome_popup_open_request(value)?;
        wire::write_value(w, out, &S_AS_BROWSER_CHROME_POPUP_OPEN_REQUEST_OUT)?;
        Ok(())
    })
}

static S_AS_BROWSER_CHROME_POPUP_SIZE_0: wire::Schema = wire::Schema::Dyn;
static S_AS_BROWSER_CHROME_POPUP_SIZE_OUT: wire::Schema =
    wire::Schema::Obj(&[("width", wire::Schema::Num), ("height", wire::Schema::Num)]);

/// `asBrowserChromePopupSize` over the binary wire.
#[wasm_bindgen(js_name = "asBrowserChromePopupSizeWire")]
pub fn as_browser_chrome_popup_size_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_BROWSER_CHROME_POPUP_SIZE_0)?;
        let out = &port::as_browser_chrome_popup_size(value)?;
        wire::write_value(w, out, &S_AS_BROWSER_CHROME_POPUP_SIZE_OUT)?;
        Ok(())
    })
}

static S_AS_BROWSER_CHROME_POPUP_MODEL_0: wire::Schema = wire::Schema::Dyn;
static S_AS_BROWSER_CHROME_POPUP_MODEL_OUT: wire::Schema = wire::Schema::Dyn;

/// `asBrowserChromePopupModel` over the binary wire.
#[wasm_bindgen(js_name = "asBrowserChromePopupModelWire")]
pub fn as_browser_chrome_popup_model_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_BROWSER_CHROME_POPUP_MODEL_0)?;
        let out = &port::as_browser_chrome_popup_model(value)?;
        wire::write_value(w, out, &S_AS_BROWSER_CHROME_POPUP_MODEL_OUT)?;
        Ok(())
    })
}

static S_AS_BROWSER_CHROME_POPUP_ACTION_0: wire::Schema = wire::Schema::Dyn;
static S_AS_BROWSER_CHROME_POPUP_ACTION_OUT: wire::Schema = wire::Schema::Dyn;

/// `asBrowserChromePopupAction` over the binary wire.
#[wasm_bindgen(js_name = "asBrowserChromePopupActionWire")]
pub fn as_browser_chrome_popup_action_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_BROWSER_CHROME_POPUP_ACTION_0)?;
        let out = &port::as_browser_chrome_popup_action(value)?;
        wire::write_value(w, out, &S_AS_BROWSER_CHROME_POPUP_ACTION_OUT)?;
        Ok(())
    })
}

static S_BROWSER_CHROME_POPUP_ACTION_DISMISSES_0: wire::Schema = wire::Schema::Dyn;

/// `browserChromePopupActionDismisses` over the binary wire.
#[wasm_bindgen(js_name = "browserChromePopupActionDismissesWire")]
pub fn browser_chrome_popup_action_dismisses_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let action: serde_json::Value =
            wire::read_value(r, &S_BROWSER_CHROME_POPUP_ACTION_DISMISSES_0)?;
        let out = &port::browser_chrome_popup_action_dismisses(action)?;
        w.bool(*out);
        Ok(())
    })
}

static S_BROWSER_CHROME_POPUP_BOUNDS_0: wire::Schema = wire::Schema::Obj(&[
    ("x", wire::Schema::Num),
    ("y", wire::Schema::Num),
    ("width", wire::Schema::Num),
    ("height", wire::Schema::Num),
]);
static S_BROWSER_CHROME_POPUP_BOUNDS_1: wire::Schema =
    wire::Schema::Obj(&[("width", wire::Schema::Num), ("height", wire::Schema::Num)]);
static S_BROWSER_CHROME_POPUP_BOUNDS_2: wire::Schema =
    wire::Schema::Obj(&[("width", wire::Schema::Num), ("height", wire::Schema::Num)]);
static S_BROWSER_CHROME_POPUP_BOUNDS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("x", wire::Schema::Num),
    ("y", wire::Schema::Num),
    ("width", wire::Schema::Num),
    ("height", wire::Schema::Num),
]);

/// `browserChromePopupBounds` over the binary wire.
#[wasm_bindgen(js_name = "browserChromePopupBoundsWire")]
pub fn browser_chrome_popup_bounds_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let anchor: serde_json::Value = wire::read_value(r, &S_BROWSER_CHROME_POPUP_BOUNDS_0)?;
        let card: serde_json::Value = wire::read_value(r, &S_BROWSER_CHROME_POPUP_BOUNDS_1)?;
        let content: serde_json::Value = wire::read_value(r, &S_BROWSER_CHROME_POPUP_BOUNDS_2)?;
        let gap: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::browser_chrome_popup_bounds(anchor, card, content, gap)?;
        wire::write_value(w, out, &S_BROWSER_CHROME_POPUP_BOUNDS_OUT)?;
        Ok(())
    })
}
