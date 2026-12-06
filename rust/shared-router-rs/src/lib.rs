//! JS bindings for `src/shared/router.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `isRouterWebProviderKind`.
fn is_router_web_provider_kind_inner(kind: String) -> Result<bool, String> {
    let out = port::is_router_web_provider_kind(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isRouterWebProviderKind")]
pub fn is_router_web_provider_kind(kind: String) -> Result<bool, JsError> {
    is_router_web_provider_kind_inner(kind).map_err(|e| JsError::new(&e))
}

/// `isRouterCliProviderKind`.
fn is_router_cli_provider_kind_inner(kind: String) -> Result<bool, String> {
    let out = port::is_router_cli_provider_kind(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isRouterCliProviderKind")]
pub fn is_router_cli_provider_kind(kind: String) -> Result<bool, JsError> {
    is_router_cli_provider_kind_inner(kind).map_err(|e| JsError::new(&e))
}

/// `isRouterTtsProviderKind`.
fn is_router_tts_provider_kind_inner(kind: String) -> Result<bool, String> {
    let out = port::is_router_tts_provider_kind(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isRouterTtsProviderKind")]
pub fn is_router_tts_provider_kind(kind: String) -> Result<bool, JsError> {
    is_router_tts_provider_kind_inner(kind).map_err(|e| JsError::new(&e))
}

/// `isRouterFreeApiKind`.
fn is_router_free_api_kind_inner(kind: String) -> Result<bool, String> {
    let out = port::is_router_free_api_kind(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isRouterFreeApiKind")]
pub fn is_router_free_api_kind(kind: String) -> Result<bool, JsError> {
    is_router_free_api_kind_inner(kind).map_err(|e| JsError::new(&e))
}

/// `providerCategory`.
fn provider_category_inner(kind: String) -> Result<String, String> {
    let out = port::provider_category(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "providerCategory")]
pub fn provider_category(kind: String) -> Result<String, JsError> {
    provider_category_inner(kind).map_err(|e| JsError::new(&e))
}

/// `providerAuthMode`.
fn provider_auth_mode_inner(kind: String) -> Result<String, String> {
    let out = port::provider_auth_mode(kind)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "providerAuthMode")]
pub fn provider_auth_mode(kind: String) -> Result<String, JsError> {
    provider_auth_mode_inner(kind).map_err(|e| JsError::new(&e))
}
