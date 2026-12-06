//! JS bindings for `src/main/browser-platform/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `classifyBrowserAction`.
#[napi(js_name = "classifyBrowserAction")]
pub fn classify_browser_action(operation: String, detail: Option<String>) -> napi::Result<String> {
    run(move || {
        let out = port::classify_browser_action(operation, detail)?;
        Ok(out)
    })
}

/// `companionTargetId`.
#[napi(js_name = "companionTargetId")]
pub fn companion_target_id(connection_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::companion_target_id(connection_id)?;
        Ok(out)
    })
}

/// `companionProfileId`.
#[napi(js_name = "companionProfileId")]
pub fn companion_profile_id(connection_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::companion_profile_id(connection_id)?;
        Ok(out)
    })
}
