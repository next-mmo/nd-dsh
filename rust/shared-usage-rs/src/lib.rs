//! JS bindings for `src/shared/usage.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `billedInputTokens`.
fn billed_input_tokens_inner(totals: String) -> Result<f64, String> {
    let totals = crate::js::from_json(&totals)?;
    let out = port::billed_input_tokens(totals)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "billedInputTokens")]
pub fn billed_input_tokens(totals: String) -> Result<f64, JsError> {
    billed_input_tokens_inner(totals).map_err(|e| JsError::new(&e))
}

/// `cacheHitRate`.
fn cache_hit_rate_inner(totals: String) -> Result<Option<f64>, String> {
    let totals = crate::js::from_json(&totals)?;
    let out = port::cache_hit_rate(totals)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "cacheHitRate")]
pub fn cache_hit_rate(totals: String) -> Result<Option<f64>, JsError> {
    cache_hit_rate_inner(totals).map_err(|e| JsError::new(&e))
}

/// `addUsageTotals`.
fn add_usage_totals_inner(target: String, source: String) -> Result<String, String> {
    let target = crate::js::from_json(&target)?;
    let source = crate::js::from_json(&source)?;
    let out = port::add_usage_totals(target, source)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "addUsageTotals")]
pub fn add_usage_totals(target: String, source: String) -> Result<String, JsError> {
    add_usage_totals_inner(target, source).map_err(|e| JsError::new(&e))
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

static S_BILLED_INPUT_TOKENS_0: wire::Schema = wire::Schema::Obj(&[
    ("steps", wire::Schema::Num),
    ("uncachedInputTokens", wire::Schema::Num),
    ("cacheReadTokens", wire::Schema::Num),
    ("cacheWriteTokens", wire::Schema::Num),
    ("outputTokens", wire::Schema::Num),
]);

/// `billedInputTokens` over the binary wire.
#[wasm_bindgen(js_name = "billedInputTokensWire")]
pub fn billed_input_tokens_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let totals: serde_json::Value = wire::read_value(r, &S_BILLED_INPUT_TOKENS_0)?;
        let out = &port::billed_input_tokens(totals)?;
        w.f64(*out);
        Ok(())
    })
}

static S_CACHE_HIT_RATE_0: wire::Schema = wire::Schema::Obj(&[
    ("steps", wire::Schema::Num),
    ("uncachedInputTokens", wire::Schema::Num),
    ("cacheReadTokens", wire::Schema::Num),
    ("cacheWriteTokens", wire::Schema::Num),
    ("outputTokens", wire::Schema::Num),
]);

/// `cacheHitRate` over the binary wire.
#[wasm_bindgen(js_name = "cacheHitRateWire")]
pub fn cache_hit_rate_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let totals: serde_json::Value = wire::read_value(r, &S_CACHE_HIT_RATE_0)?;
        let out = &port::cache_hit_rate(totals)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_ADD_USAGE_TOTALS_0: wire::Schema = wire::Schema::Obj(&[
    ("steps", wire::Schema::Num),
    ("uncachedInputTokens", wire::Schema::Num),
    ("cacheReadTokens", wire::Schema::Num),
    ("cacheWriteTokens", wire::Schema::Num),
    ("outputTokens", wire::Schema::Num),
]);
static S_ADD_USAGE_TOTALS_1: wire::Schema = wire::Schema::Obj(&[
    ("steps", wire::Schema::Num),
    ("uncachedInputTokens", wire::Schema::Num),
    ("cacheReadTokens", wire::Schema::Num),
    ("cacheWriteTokens", wire::Schema::Num),
    ("outputTokens", wire::Schema::Num),
]);
static S_ADD_USAGE_TOTALS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("steps", wire::Schema::Num),
    ("uncachedInputTokens", wire::Schema::Num),
    ("cacheReadTokens", wire::Schema::Num),
    ("cacheWriteTokens", wire::Schema::Num),
    ("outputTokens", wire::Schema::Num),
]);

/// `addUsageTotals` over the binary wire.
#[wasm_bindgen(js_name = "addUsageTotalsWire")]
pub fn add_usage_totals_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let target: serde_json::Value = wire::read_value(r, &S_ADD_USAGE_TOTALS_0)?;
        let source: serde_json::Value = wire::read_value(r, &S_ADD_USAGE_TOTALS_1)?;
        let out = &port::add_usage_totals(target, source)?;
        wire::write_value(w, out, &S_ADD_USAGE_TOTALS_OUT)?;
        Ok(())
    })
}
