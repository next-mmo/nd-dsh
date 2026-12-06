//! JS bindings for `src/main/prompt-shield/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `normalizePromptText`.
#[napi(js_name = "normalizePromptText")]
pub fn normalize_prompt_text(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_prompt_text(text)?;
        Ok(out)
    })
}

/// `redactionPlaceholder`.
#[napi(js_name = "redactionPlaceholder")]
pub fn redaction_placeholder(category_id: String, label: Option<String>) -> napi::Result<String> {
    run(move || {
        let out = port::redaction_placeholder(category_id, label)?;
        Ok(out)
    })
}

/// `applyPromptShield`.
#[napi(js_name = "applyPromptShield")]
pub fn apply_prompt_shield(
    text: String,
    settings: String,
    override_action: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let settings = crate::js::from_json(&settings)?;
        let out = port::apply_prompt_shield(text, settings, override_action)?;
        crate::js::to_json(&out)
    })
}

/// `applyPromptShieldToPayload`.
#[napi(js_name = "applyPromptShieldToPayload")]
pub fn apply_prompt_shield_to_payload(
    payload: String,
    settings: String,
    override_action: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let payload = crate::js::from_json(&payload)?;
        let settings = crate::js::from_json(&settings)?;
        let out = port::apply_prompt_shield_to_payload(payload, settings, override_action)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE: std::cell::RefCell<Option<(napi::bindgen_prelude::Uint8Array, napi::bindgen_prelude::Uint8Array)>> =
        const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument and result buffers `index.cjs` writes to and reads from.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads `len` argument bytes, runs `f`, and writes its result; a negative return is the size
/// of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len as usize).min(input.len());
        let mut w = wire::Writer::default();
        match run(|| f(&mut wire::Reader::new(&input[..len]), &mut w)) {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => return Ok(f64::NAN),
            other => other?,
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        Ok(n as f64)
    })
}

static S_APPLY_PROMPT_SHIELD_1: wire::Schema = wire::Schema::Obj(&[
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
static S_APPLY_PROMPT_SHIELD_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    (
        "findings",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("categoryId", wire::Schema::Str16),
            ("label", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
            ("count", wire::Schema::Num),
        ])),
    ),
    ("blocked", wire::Schema::Bool),
    ("masked", wire::Schema::Num),
]);

/// `applyPromptShield` over the binary wire.
#[napi(js_name = "applyPromptShieldWire")]
pub fn apply_prompt_shield_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let settings: Value = wire::read_value(r, &S_APPLY_PROMPT_SHIELD_1)?;
        let override_action: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::apply_prompt_shield(text, settings, override_action)?;
        wire::write_value(w, out, &S_APPLY_PROMPT_SHIELD_OUT)?;
        Ok(())
    })
}

static S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_0: wire::Schema = wire::Schema::Dyn;
static S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_1: wire::Schema = wire::Schema::Obj(&[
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
static S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_OUT: wire::Schema = wire::Schema::Obj(&[
    ("payload", wire::Schema::Dyn),
    (
        "findings",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("categoryId", wire::Schema::Str16),
            ("label", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
            ("count", wire::Schema::Num),
        ])),
    ),
    ("blocked", wire::Schema::Bool),
    ("masked", wire::Schema::Num),
]);

/// `applyPromptShieldToPayload` over the binary wire.
#[napi(js_name = "applyPromptShieldToPayloadWire")]
pub fn apply_prompt_shield_to_payload_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let payload: Value = wire::read_value(r, &S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_0)?;
        let settings: Value = wire::read_value(r, &S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_1)?;
        let override_action: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::apply_prompt_shield_to_payload(payload, settings, override_action)?;
        wire::write_value(w, out, &S_APPLY_PROMPT_SHIELD_TO_PAYLOAD_OUT)?;
        Ok(())
    })
}
