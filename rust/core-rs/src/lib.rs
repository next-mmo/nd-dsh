//! JS bindings for `src/main/core/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `backgroundProcessEnvironment`.
#[napi(js_name = "backgroundProcessEnvironment")]
pub fn background_process_environment(
    environment: String,
    preload_path: String,
    platform: String,
) -> napi::Result<String> {
    run(move || {
        let environment = crate::js::from_json(&environment)?;
        let platform = crate::js::from_json(&platform)?;
        let out = port::background_process_environment(environment, preload_path, platform)?;
        crate::js::to_json(&out)
    })
}

/// `validateOsThemeSetParams`.
#[napi(js_name = "validateOsThemeSetParams")]
pub fn validate_os_theme_set_params(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::validate_os_theme_set_params(value)?;
        crate::js::to_json(&out)
    })
}

/// `resolveCoreDeadlineMs`.
#[napi(js_name = "resolveCoreDeadlineMs")]
pub fn resolve_core_deadline_ms(
    timeout_ms: f64,
    explicit: Option<f64>,
) -> napi::Result<napi::bindgen_prelude::Either<f64, ()>> {
    run(move || {
        let out = port::resolve_core_deadline_ms(timeout_ms, explicit)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `buildCoreRequestFrame`.
#[napi(js_name = "buildCoreRequestFrame")]
pub fn build_core_request_frame(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::build_core_request_frame(input)?;
        crate::js::to_json(&out)
    })
}

/// `validateSystemVolumeUpdate`.
#[napi(js_name = "validateSystemVolumeUpdate")]
pub fn validate_system_volume_update(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::validate_system_volume_update(value)?;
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

static S_BACKGROUND_PROCESS_ENVIRONMENT_0: wire::Schema = wire::Schema::Dyn;
static S_BACKGROUND_PROCESS_ENVIRONMENT_2: wire::Schema = wire::Schema::Dyn;
static S_BACKGROUND_PROCESS_ENVIRONMENT_OUT: wire::Schema = wire::Schema::Dyn;

/// `backgroundProcessEnvironment` over the binary wire.
#[napi(js_name = "backgroundProcessEnvironmentWire")]
pub fn background_process_environment_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let environment: serde_json::Value =
            wire::read_value(r, &S_BACKGROUND_PROCESS_ENVIRONMENT_0)?;
        let preload_path: String = r.string16()?;
        let platform: serde_json::Value = wire::read_value(r, &S_BACKGROUND_PROCESS_ENVIRONMENT_2)?;
        let out = &port::background_process_environment(environment, preload_path, platform)?;
        wire::write_value(w, out, &S_BACKGROUND_PROCESS_ENVIRONMENT_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_OS_THEME_SET_PARAMS_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_OS_THEME_SET_PARAMS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("theme", wire::Schema::Str16),
    ("apps", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("system", wire::Schema::OptJs(&wire::Schema::Bool)),
]);

/// `validateOsThemeSetParams` over the binary wire.
#[napi(js_name = "validateOsThemeSetParamsWire")]
pub fn validate_os_theme_set_params_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_VALIDATE_OS_THEME_SET_PARAMS_0)?;
        let out = &port::validate_os_theme_set_params(value)?;
        wire::write_value(w, out, &S_VALIDATE_OS_THEME_SET_PARAMS_OUT)?;
        Ok(())
    })
}

static S_BUILD_CORE_REQUEST_FRAME_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("method", wire::Schema::Str16),
    ("params", wire::Schema::Dyn),
    ("deadlineMs", wire::Schema::OptJs(&wire::Schema::Num)),
]);
static S_BUILD_CORE_REQUEST_FRAME_OUT: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("kind", wire::Schema::Str16),
    ("id", wire::Schema::Str16),
    ("method", wire::Schema::Str16),
    ("deadlineMs", wire::Schema::OptJs(&wire::Schema::Num)),
    ("params", wire::Schema::Dyn),
]);

/// `buildCoreRequestFrame` over the binary wire.
#[napi(js_name = "buildCoreRequestFrameWire")]
pub fn build_core_request_frame_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_BUILD_CORE_REQUEST_FRAME_0)?;
        let out = &port::build_core_request_frame(input)?;
        wire::write_value(w, out, &S_BUILD_CORE_REQUEST_FRAME_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_SYSTEM_VOLUME_UPDATE_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_SYSTEM_VOLUME_UPDATE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("level", wire::Schema::OptJs(&wire::Schema::Num)),
    ("muted", wire::Schema::OptJs(&wire::Schema::Bool)),
]);

/// `validateSystemVolumeUpdate` over the binary wire.
#[napi(js_name = "validateSystemVolumeUpdateWire")]
pub fn validate_system_volume_update_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_VALIDATE_SYSTEM_VOLUME_UPDATE_0)?;
        let out = &port::validate_system_volume_update(value)?;
        wire::write_value(w, out, &S_VALIDATE_SYSTEM_VOLUME_UPDATE_OUT)?;
        Ok(())
    })
}
