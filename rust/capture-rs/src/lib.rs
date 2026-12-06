//! JS bindings for `src/main/capture/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `externalCdpPort`.
#[napi(js_name = "externalCdpPort")]
pub fn external_cdp_port() -> napi::Result<f64> {
    run(move || {
        let out = port::external_cdp_port()?;
        Ok(out)
    })
}

/// `formatExternalElementContext`.
#[napi(js_name = "formatExternalElementContext")]
pub fn format_external_element_context(pick: String, screenshot: String) -> napi::Result<String> {
    run(move || {
        let pick = crate::js::from_json(&pick)?;
        let screenshot = crate::js::from_json(&screenshot)?;
        let out = port::format_external_element_context(pick, screenshot)?;
        Ok(out)
    })
}

/// `summarizeElement`.
#[napi(js_name = "summarizeElement")]
pub fn summarize_element(pick: String) -> napi::Result<String> {
    run(move || {
        let pick = crate::js::from_json(&pick)?;
        let out = port::summarize_element(pick)?;
        crate::js::to_json(&out)
    })
}

/// `describePick`.
#[napi(js_name = "describePick")]
pub fn describe_pick(pick: String) -> napi::Result<String> {
    run(move || {
        let pick = crate::js::from_json(&pick)?;
        let out = port::describe_pick(pick)?;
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

static S_FORMAT_EXTERNAL_ELEMENT_CONTEXT_0: wire::Schema = wire::Schema::Obj(&[
    (
        "element",
        wire::Schema::Obj(&[
            (
                "classes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "attributes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("html", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("pageTitle", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("selector", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "styles",
                wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Str16)),
            ),
            ("source", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("targetTitle", wire::Schema::Str16),
]);
static S_FORMAT_EXTERNAL_ELEMENT_CONTEXT_1: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("data", wire::Schema::Str16),
        ("mediaType", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
    ]));

/// `formatExternalElementContext` over the binary wire.
#[napi(js_name = "formatExternalElementContextWire")]
pub fn format_external_element_context_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let pick: serde_json::Value = wire::read_value(r, &S_FORMAT_EXTERNAL_ELEMENT_CONTEXT_0)?;
        let screenshot: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_FORMAT_EXTERNAL_ELEMENT_CONTEXT_1.inner()))?;
        let out = &port::format_external_element_context(pick, screenshot)?;
        w.string16(out);
        Ok(())
    })
}

static S_SUMMARIZE_ELEMENT_0: wire::Schema = wire::Schema::Obj(&[
    (
        "element",
        wire::Schema::Obj(&[
            (
                "classes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "attributes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("html", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("pageTitle", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("selector", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "styles",
                wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Str16)),
            ),
            ("source", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("targetTitle", wire::Schema::Str16),
]);
static S_SUMMARIZE_ELEMENT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("tag", wire::Schema::Str16),
    ("id", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("ariaLabel", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "box",
        wire::Schema::Obj(&[
            ("x", wire::Schema::Num),
            ("y", wire::Schema::Num),
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
        ]),
    ),
]);

/// `summarizeElement` over the binary wire.
#[napi(js_name = "summarizeElementWire")]
pub fn summarize_element_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let pick: serde_json::Value = wire::read_value(r, &S_SUMMARIZE_ELEMENT_0)?;
        let out = &port::summarize_element(pick)?;
        wire::write_value(w, out, &S_SUMMARIZE_ELEMENT_OUT)?;
        Ok(())
    })
}

static S_DESCRIBE_PICK_0: wire::Schema = wire::Schema::Obj(&[
    (
        "element",
        wire::Schema::Obj(&[
            (
                "classes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "attributes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("html", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("pageTitle", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("selector", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "styles",
                wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Str16)),
            ),
            ("source", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("targetTitle", wire::Schema::Str16),
]);
static S_DESCRIBE_PICK_OUT: wire::Schema = wire::Schema::Obj(&[
    ("shortName", wire::Schema::Str16),
    ("hover", wire::Schema::Str16),
]);

/// `describePick` over the binary wire.
#[napi(js_name = "describePickWire")]
pub fn describe_pick_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let pick: serde_json::Value = wire::read_value(r, &S_DESCRIBE_PICK_0)?;
        let out = &port::describe_pick(pick)?;
        wire::write_value(w, out, &S_DESCRIBE_PICK_OUT)?;
        Ok(())
    })
}
