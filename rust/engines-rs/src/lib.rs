//! JS bindings for `src/main/engines/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `inlineTextAttachments`.
#[napi(js_name = "inlineTextAttachments")]
pub fn inline_text_attachments(files: String) -> napi::Result<String> {
    run(move || {
        let files = crate::js::from_json(&files)?;
        let out = port::inline_text_attachments(files)?;
        crate::js::to_json(&out)
    })
}

/// `isWritableTurnPermissionMode`.
#[napi(js_name = "isWritableTurnPermissionMode")]
pub fn is_writable_turn_permission_mode(permission_mode: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::is_writable_turn_permission_mode(permission_mode)?;
        Ok(out)
    })
}

/// `buildTurnCheckpointLabel`.
#[napi(js_name = "buildTurnCheckpointLabel")]
pub fn build_turn_checkpoint_label(prompt: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_turn_checkpoint_label(prompt)?;
        Ok(out)
    })
}

/// `extractLatestAssistantText`.
#[napi(js_name = "extractLatestAssistantText")]
pub fn extract_latest_assistant_text(
    events: String,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let events = crate::js::from_json(&events)?;
        let out = port::extract_latest_assistant_text(events)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `planWebTransports`.
#[napi(js_name = "planWebTransports")]
pub fn plan_web_transports(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::plan_web_transports(input)?;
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

static S_INLINE_TEXT_ATTACHMENTS_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("data", wire::Schema::Str16),
    ("mediaType", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("relativePath", wire::Schema::OptJs(&wire::Schema::Str16)),
]));
static S_INLINE_TEXT_ATTACHMENTS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("suffix", wire::Schema::Str16),
    (
        "unsupported",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("data", wire::Schema::Str16),
            ("mediaType", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("relativePath", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("truncated", wire::Schema::Bool),
]);

/// `inlineTextAttachments` over the binary wire.
#[napi(js_name = "inlineTextAttachmentsWire")]
pub fn inline_text_attachments_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let files: Vec<Value> =
            r.list(|r| wire::read_value(r, S_INLINE_TEXT_ATTACHMENTS_0.inner()))?;
        let out = &port::inline_text_attachments(files)?;
        wire::write_value(w, out, &S_INLINE_TEXT_ATTACHMENTS_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_LATEST_ASSISTANT_TEXT_0: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);

/// `extractLatestAssistantText` over the binary wire.
#[napi(js_name = "extractLatestAssistantTextWire")]
pub fn extract_latest_assistant_text_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let events: Value = wire::read_value(r, &S_EXTRACT_LATEST_ASSISTANT_TEXT_0)?;
        let out = &port::extract_latest_assistant_text(events)?;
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

static S_PLAN_WEB_TRANSPORTS_0: wire::Schema = wire::Schema::Obj(&[
    (
        "settings",
        wire::Schema::Obj(&[
            ("mode", wire::Schema::Str16),
            ("agentFallback", wire::Schema::Bool),
            ("visualRecovery", wire::Schema::Bool),
        ]),
    ),
    ("hasImages", wire::Schema::Bool),
    (
        "available",
        wire::Schema::Obj(&[
            ("extension", wire::Schema::Bool),
            ("cdp", wire::Schema::Bool),
            ("browserAgent", wire::Schema::Bool),
        ]),
    ),
]);
static S_PLAN_WEB_TRANSPORTS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("transports", wire::Schema::List(&wire::Schema::Dyn)),
    (
        "skipped",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("transport", wire::Schema::Dyn),
            ("reason", wire::Schema::Str16),
        ])),
    ),
]);

/// `planWebTransports` over the binary wire.
#[napi(js_name = "planWebTransportsWire")]
pub fn plan_web_transports_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: Value = wire::read_value(r, &S_PLAN_WEB_TRANSPORTS_0)?;
        let out = &port::plan_web_transports(input)?;
        wire::write_value(w, out, &S_PLAN_WEB_TRANSPORTS_OUT)?;
        Ok(())
    })
}
