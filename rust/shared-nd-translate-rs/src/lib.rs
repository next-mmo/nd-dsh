//! JS bindings for `src/shared/nd-translate.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `isBrowserTranslateProvider`.
fn is_browser_translate_provider_inner(provider: String) -> Result<bool, String> {
    let out = port::is_browser_translate_provider(provider)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isBrowserTranslateProvider")]
pub fn is_browser_translate_provider(provider: String) -> Result<bool, JsError> {
    is_browser_translate_provider_inner(provider).map_err(|e| JsError::new(&e))
}

/// `isLlmProvider`.
fn is_llm_provider_inner(provider: String) -> Result<bool, String> {
    let out = port::is_llm_provider(provider)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isLlmProvider")]
pub fn is_llm_provider(provider: String) -> Result<bool, JsError> {
    is_llm_provider_inner(provider).map_err(|e| JsError::new(&e))
}

/// `llmProviderId`.
fn llm_provider_id_inner(provider: String) -> Result<Vec<u16>, String> {
    let out = port::llm_provider_id(provider)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "llmProviderId")]
pub fn llm_provider_id(provider: String) -> Result<Vec<u16>, JsError> {
    llm_provider_id_inner(provider).map_err(|e| JsError::new(&e))
}
