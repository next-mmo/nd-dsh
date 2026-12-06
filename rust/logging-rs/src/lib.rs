//! JS bindings for `src/main/logging/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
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

/// `redactLogText`.
#[napi(js_name = "redactLogText")]
pub fn redact_log_text(value: String) -> napi::Result<String> {
    run(move || {
        let out = port::redact_log_text(value)?;
        Ok(out)
    })
}

/// `logFilePathFor`.
#[napi(js_name = "logFilePathFor")]
pub fn log_file_path_for(user_data: String) -> napi::Result<String> {
    run(move || {
        let out = port::log_file_path_for(user_data)?;
        Ok(out)
    })
}
