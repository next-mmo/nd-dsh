//! JS bindings for `src/main/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `providerPingUrl`.
#[napi(js_name = "providerPingUrl")]
pub fn provider_ping_url(base_url: String) -> napi::Result<String> {
    run(move || {
        let out = port::provider_ping_url(base_url)?;
        Ok(out)
    })
}

/// `classifyPingStatus`.
#[napi(js_name = "classifyPingStatus")]
pub fn classify_ping_status(status: f64) -> napi::Result<String> {
    run(move || {
        let out = port::classify_ping_status(status)?;
        Ok(out)
    })
}

/// `providerCompletionUrl`.
#[napi(js_name = "providerCompletionUrl")]
pub fn provider_completion_url(base_url: String) -> napi::Result<String> {
    run(move || {
        let out = port::provider_completion_url(base_url)?;
        Ok(out)
    })
}

/// `classifyCompletionStatus`.
#[napi(js_name = "classifyCompletionStatus")]
pub fn classify_completion_status(status: f64, body_has_error: bool) -> napi::Result<String> {
    run(move || {
        let out = port::classify_completion_status(status, body_has_error)?;
        Ok(out)
    })
}

/// `providerCredentialEnvName`.
#[napi(js_name = "providerCredentialEnvName")]
pub fn provider_credential_env_name(provider_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::provider_credential_env_name(provider_id)?;
        Ok(out)
    })
}

/// `protocolFromApiFormat`.
#[napi(js_name = "protocolFromApiFormat")]
pub fn protocol_from_api_format(
    value: String,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::protocol_from_api_format(value)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `parseContextWindow`.
#[napi(js_name = "parseContextWindow")]
pub fn parse_context_window(value: String) -> napi::Result<napi::bindgen_prelude::Either<f64, ()>> {
    run(move || {
        let out = port::parse_context_window(value)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `isOpenCodeEndpoint`.
#[napi(js_name = "isOpenCodeEndpoint")]
pub fn is_open_code_endpoint(base_url: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::is_open_code_endpoint(base_url)?;
        Ok(out)
    })
}

/// `isDynamicSessionHeader`.
#[napi(js_name = "isDynamicSessionHeader")]
pub fn is_dynamic_session_header(value: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::is_dynamic_session_header(value)?;
        Ok(out)
    })
}

/// `buildProviderRuntime`.
#[napi(js_name = "buildProviderRuntime")]
pub fn build_provider_runtime(providers: String) -> napi::Result<String> {
    run(move || {
        let providers = crate::js::from_json(&providers)?;
        let out = port::build_provider_runtime(providers)?;
        crate::js::to_json(&out)
    })
}

/// `asRunFiles`.
#[napi(js_name = "asRunFiles")]
pub fn as_run_files(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_run_files(value)?;
        crate::js::to_json(&out)
    })
}

/// `assertRunAttachmentBudget`.
#[napi(js_name = "assertRunAttachmentBudget")]
pub fn assert_run_attachment_budget(images: String, files: String) -> napi::Result<String> {
    run(move || {
        let images = crate::js::from_json(&images)?;
        let files = crate::js::from_json(&files)?;
        let out = port::assert_run_attachment_budget(images, files)?;
        crate::js::to_json(&out)
    })
}

/// `asRunImages`.
#[napi(js_name = "asRunImages")]
pub fn as_run_images(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_run_images(value)?;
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

static S_BUILD_PROVIDER_RUNTIME_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("enabled", wire::Schema::Bool),
    ("baseUrl", wire::Schema::Str16),
    ("apiFormat", wire::Schema::Str16),
    ("apiKey", wire::Schema::Str16),
    ("hasApiKey", wire::Schema::OptJs(&wire::Schema::Bool)),
    (
        "models",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("context", wire::Schema::Str16),
            ("inputTypes", wire::Schema::Dyn),
            ("maxOutputTokens", wire::Schema::OptJs(&wire::Schema::Num)),
        ])),
    ),
    (
        "headers",
        wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Str16)),
    ),
    ("maxRetries", wire::Schema::OptJs(&wire::Schema::Num)),
]));
static S_BUILD_PROVIDER_RUNTIME_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "profiles",
        wire::Schema::Map16(&wire::Schema::Obj(&[
            ("displayName", wire::Schema::Str16),
            ("apiKeyEnv", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("api", wire::Schema::Dyn),
            ("baseURL", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "models",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            ("headers", wire::Schema::Dyn),
            ("retryPolicy", wire::Schema::Dyn),
        ])),
    ),
    ("environment", wire::Schema::Map16(&wire::Schema::Str16)),
    ("defaultProvider", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("defaultModel", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `buildProviderRuntime` over the binary wire.
#[napi(js_name = "buildProviderRuntimeWire")]
pub fn build_provider_runtime_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let providers: Value = wire::read_value(r, &S_BUILD_PROVIDER_RUNTIME_0)?;
        let out = &port::build_provider_runtime(providers)?;
        wire::write_value(w, out, &S_BUILD_PROVIDER_RUNTIME_OUT)?;
        Ok(())
    })
}

static S_AS_RUN_FILES_0: wire::Schema = wire::Schema::Dyn;
static S_AS_RUN_FILES_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
        ("data", wire::Schema::Str16),
        ("mediaType", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("relativePath", wire::Schema::OptJs(&wire::Schema::Str16)),
    ])));

/// `asRunFiles` over the binary wire.
#[napi(js_name = "asRunFilesWire")]
pub fn as_run_files_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_RUN_FILES_0)?;
        let out = &port::as_run_files(value)?;
        wire::write_value(w, out, &S_AS_RUN_FILES_OUT)?;
        Ok(())
    })
}

static S_ASSERT_RUN_ATTACHMENT_BUDGET_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
        ("data", wire::Schema::Str16),
        ("mediaType", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
    ])));
static S_ASSERT_RUN_ATTACHMENT_BUDGET_1: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
        ("data", wire::Schema::Str16),
        ("mediaType", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("relativePath", wire::Schema::OptJs(&wire::Schema::Str16)),
    ])));
static S_ASSERT_RUN_ATTACHMENT_BUDGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `assertRunAttachmentBudget` over the binary wire.
#[napi(js_name = "assertRunAttachmentBudgetWire")]
pub fn assert_run_attachment_budget_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let images: Value = wire::read_value(r, &S_ASSERT_RUN_ATTACHMENT_BUDGET_0)?;
        let files: Value = wire::read_value(r, &S_ASSERT_RUN_ATTACHMENT_BUDGET_1)?;
        let out = &port::assert_run_attachment_budget(images, files)?;
        wire::write_value(w, out, &S_ASSERT_RUN_ATTACHMENT_BUDGET_OUT)?;
        Ok(())
    })
}

static S_AS_RUN_IMAGES_0: wire::Schema = wire::Schema::Dyn;
static S_AS_RUN_IMAGES_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
        ("data", wire::Schema::Str16),
        ("mediaType", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
    ])));

/// `asRunImages` over the binary wire.
#[napi(js_name = "asRunImagesWire")]
pub fn as_run_images_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_RUN_IMAGES_0)?;
        let out = &port::as_run_images(value)?;
        wire::write_value(w, out, &S_AS_RUN_IMAGES_OUT)?;
        Ok(())
    })
}
