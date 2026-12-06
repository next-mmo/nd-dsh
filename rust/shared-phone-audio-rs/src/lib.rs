//! JS bindings for `src/shared/phone-audio.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `preferLowLatencyOpusSdp`.
fn prefer_low_latency_opus_sdp_inner(sdp: String) -> Result<String, String> {
    let out = port::prefer_low_latency_opus_sdp(sdp)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "preferLowLatencyOpusSdp")]
pub fn prefer_low_latency_opus_sdp(sdp: String) -> Result<String, JsError> {
    prefer_low_latency_opus_sdp_inner(sdp).map_err(|e| JsError::new(&e))
}
