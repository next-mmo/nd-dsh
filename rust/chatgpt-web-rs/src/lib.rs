//! JS bindings for `src/main/engines/chatgpt-web/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `parseChatGptProjectInput`.
#[napi(js_name = "parseChatGptProjectInput")]
pub fn parse_chat_gpt_project_input(input: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_chat_gpt_project_input(input)?;
        crate::js::to_json(&out)
    })
}

/// `parseChatGptConversationUrl`.
#[napi(js_name = "parseChatGptConversationUrl")]
pub fn parse_chat_gpt_conversation_url(url: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_chat_gpt_conversation_url(url)?;
        crate::js::to_json(&out)
    })
}

/// `matchProjectByNameOrPrefix`.
#[napi(js_name = "matchProjectByNameOrPrefix")]
pub fn match_project_by_name_or_prefix(
    project_name: String,
    items: String,
) -> napi::Result<String> {
    run(move || {
        let items = crate::js::from_json(&items)?;
        let out = port::match_project_by_name_or_prefix(project_name, items)?;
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

static S_PARSE_CHAT_GPT_PROJECT_INPUT_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("projectRef", wire::Schema::Str16),
        ("projectId", wire::Schema::Str16),
        ("slug", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("projectUrl", wire::Schema::Str16),
    ]));

/// `parseChatGptProjectInput` over the binary wire.
#[napi(js_name = "parseChatGptProjectInputWire")]
pub fn parse_chat_gpt_project_input_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: String = r.string16()?;
        let out = &port::parse_chat_gpt_project_input(input)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_CHAT_GPT_PROJECT_INPUT_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_PARSE_CHAT_GPT_CONVERSATION_URL_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("projectRef", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("chatId", wire::Schema::Str16),
    ]));

/// `parseChatGptConversationUrl` over the binary wire.
#[napi(js_name = "parseChatGptConversationUrlWire")]
pub fn parse_chat_gpt_conversation_url_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let url: String = r.string16()?;
        let out = &port::parse_chat_gpt_conversation_url(url)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_CHAT_GPT_CONVERSATION_URL_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_MATCH_PROJECT_BY_NAME_OR_PREFIX_1: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("name", wire::Schema::Str16),
        ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));
static S_MATCH_PROJECT_BY_NAME_OR_PREFIX_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("projectRef", wire::Schema::Str16),
        ("projectId", wire::Schema::Str16),
        ("slug", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("projectUrl", wire::Schema::Str16),
    ]));

/// `matchProjectByNameOrPrefix` over the binary wire.
#[napi(js_name = "matchProjectByNameOrPrefixWire")]
pub fn match_project_by_name_or_prefix_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let project_name: String = r.string16()?;
        let items: Value = wire::read_value(r, &S_MATCH_PROJECT_BY_NAME_OR_PREFIX_1)?;
        let out = &port::match_project_by_name_or_prefix(project_name, items)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_MATCH_PROJECT_BY_NAME_OR_PREFIX_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}
