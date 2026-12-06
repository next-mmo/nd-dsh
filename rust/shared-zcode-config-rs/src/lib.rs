//! JS bindings for `src/shared/zcode-config.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `parseModelReference`.
fn parse_model_reference_inner(value: Option<String>) -> Result<String, String> {
    let out = port::parse_model_reference(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseModelReference")]
pub fn parse_model_reference(value: Option<String>) -> Result<String, JsError> {
    parse_model_reference_inner(value).map_err(|e| JsError::new(&e))
}

/// `formatModelReference`.
fn format_model_reference_inner(provider_id: String, model_id: String) -> Result<String, String> {
    let out = port::format_model_reference(provider_id, model_id)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatModelReference")]
pub fn format_model_reference(provider_id: String, model_id: String) -> Result<String, JsError> {
    format_model_reference_inner(provider_id, model_id).map_err(|e| JsError::new(&e))
}

/// `validateZcodeCliConfigUpdate`.
fn validate_zcode_cli_config_update_inner(update: String) -> Result<Vec<String>, String> {
    let update = crate::js::from_json(&update)?;
    let out = port::validate_zcode_cli_config_update(update)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "validateZcodeCliConfigUpdate")]
pub fn validate_zcode_cli_config_update(update: String) -> Result<Vec<String>, JsError> {
    validate_zcode_cli_config_update_inner(update).map_err(|e| JsError::new(&e))
}

/// `maskApiKey`.
fn mask_api_key_inner(api_key: String) -> Result<String, String> {
    let out = port::mask_api_key(api_key)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "maskApiKey")]
pub fn mask_api_key(api_key: String) -> Result<String, JsError> {
    mask_api_key_inner(api_key).map_err(|e| JsError::new(&e))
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

static S_PARSE_MODEL_REFERENCE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("provider", wire::Schema::Str16),
    ("model", wire::Schema::Str16),
]));

/// `parseModelReference` over the binary wire.
#[wasm_bindgen(js_name = "parseModelReferenceWire")]
pub fn parse_model_reference_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::parse_model_reference(value)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_MODEL_REFERENCE_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_VALIDATE_ZCODE_CLI_CONFIG_UPDATE_0: wire::Schema = wire::Schema::Obj(&[
    (
        "providers",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("kind", wire::Schema::Dyn),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("baseURL", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("apiKey", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("clearApiKey", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("models", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    ("mainModel", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("liteModel", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `validateZcodeCliConfigUpdate` over the binary wire.
#[wasm_bindgen(js_name = "validateZcodeCliConfigUpdateWire")]
pub fn validate_zcode_cli_config_update_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let update: serde_json::Value = wire::read_value(r, &S_VALIDATE_ZCODE_CLI_CONFIG_UPDATE_0)?;
        let out = &port::validate_zcode_cli_config_update(update)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

static S_MASK_API_KEY_OUT: wire::Schema = wire::Schema::Str16;

/// `maskApiKey` over the binary wire.
#[wasm_bindgen(js_name = "maskApiKeyWire")]
pub fn mask_api_key_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let api_key: String = r.string16()?;
        let out = &port::mask_api_key(api_key)?;
        wire::write_value(w, out, &S_MASK_API_KEY_OUT)?;
        Ok(())
    })
}
