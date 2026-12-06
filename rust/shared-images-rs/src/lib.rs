//! JS bindings for `src/shared/images.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `isImageDataUrl`.
fn is_image_data_url_inner(value: String) -> Result<bool, String> {
    let out = port::is_image_data_url(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isImageDataUrl")]
pub fn is_image_data_url(value: String) -> Result<bool, JsError> {
    is_image_data_url_inner(value).map_err(|e| JsError::new(&e))
}

/// `imageMediaType`.
fn image_media_type_inner(value: String) -> Result<Option<String>, String> {
    let out = port::image_media_type(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "imageMediaType")]
pub fn image_media_type(value: String) -> Result<Option<String>, JsError> {
    image_media_type_inner(value).map_err(|e| JsError::new(&e))
}
