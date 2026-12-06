//! JS bindings for `src/shared/diff-risk.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `parseGitNumstat`.
fn parse_git_numstat_inner(output: String) -> Result<String, String> {
    let out = port::parse_git_numstat(output)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseGitNumstat")]
pub fn parse_git_numstat(output: String) -> Result<String, JsError> {
    parse_git_numstat_inner(output).map_err(|e| JsError::new(&e))
}

/// `validateDiffRiskSelfReview`.
fn validate_diff_risk_self_review_inner(input: String) -> Result<String, String> {
    let input = crate::js::from_json(&input)?;
    let out = port::validate_diff_risk_self_review(input)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "validateDiffRiskSelfReview")]
pub fn validate_diff_risk_self_review(input: String) -> Result<String, JsError> {
    validate_diff_risk_self_review_inner(input).map_err(|e| JsError::new(&e))
}

/// `canAutoProceedWithRisk`.
fn can_auto_proceed_with_risk_inner(params: String) -> Result<bool, String> {
    let params = crate::js::from_json(&params)?;
    let out = port::can_auto_proceed_with_risk(params)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "canAutoProceedWithRisk")]
pub fn can_auto_proceed_with_risk(params: String) -> Result<bool, JsError> {
    can_auto_proceed_with_risk_inner(params).map_err(|e| JsError::new(&e))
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

static S_PARSE_GIT_NUMSTAT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("changedLines", wire::Schema::Num),
    ("binary", wire::Schema::Bool),
]);

/// `parseGitNumstat` over the binary wire.
#[wasm_bindgen(js_name = "parseGitNumstatWire")]
pub fn parse_git_numstat_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let output: String = r.string16()?;
        let out = &port::parse_git_numstat(output)?;
        wire::write_value(w, out, &S_PARSE_GIT_NUMSTAT_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_DIFF_RISK_SELF_REVIEW_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_DIFF_RISK_SELF_REVIEW_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("score", wire::Schema::Num),
        ("requiresHumanReview", wire::Schema::Bool),
        ("reason", wire::Schema::Str16),
        (
            "factors",
            wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
        ),
    ]));

/// `validateDiffRiskSelfReview` over the binary wire.
#[wasm_bindgen(js_name = "validateDiffRiskSelfReviewWire")]
pub fn validate_diff_risk_self_review_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_VALIDATE_DIFF_RISK_SELF_REVIEW_0)?;
        let out = &port::validate_diff_risk_self_review(input)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_VALIDATE_DIFF_RISK_SELF_REVIEW_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_CAN_AUTO_PROCEED_WITH_RISK_0: wire::Schema = wire::Schema::Obj(&[
    (
        "risk",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("score", wire::Schema::Num),
            ("floor", wire::Schema::Num),
            ("level", wire::Schema::Str16),
            ("agentScore", wire::Schema::OptJs(&wire::Schema::Num)),
            ("requiresHumanReview", wire::Schema::Bool),
            ("reason", wire::Schema::Str16),
            ("factors", wire::Schema::List(&wire::Schema::Str16)),
            ("safeguards", wire::Schema::List(&wire::Schema::Str16)),
            ("files", wire::Schema::List(&wire::Schema::Str16)),
            ("changedLines", wire::Schema::OptJs(&wire::Schema::Num)),
            ("binary", wire::Schema::Bool),
            ("fingerprint", wire::Schema::Str16),
            ("assessedAt", wire::Schema::Num),
        ])),
    ),
    ("currentFingerprint", wire::Schema::Str16),
    ("verificationPassed", wire::Schema::Bool),
    (
        "verificationFingerprint",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
]);

/// `canAutoProceedWithRisk` over the binary wire.
#[wasm_bindgen(js_name = "canAutoProceedWithRiskWire")]
pub fn can_auto_proceed_with_risk_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_CAN_AUTO_PROCEED_WITH_RISK_0)?;
        let out = &port::can_auto_proceed_with_risk(params)?;
        w.bool(*out);
        Ok(())
    })
}
