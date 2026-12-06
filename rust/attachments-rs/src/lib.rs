//! JS bindings for `src/shared/attachments.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `isTextAttachment`.
fn is_text_attachment_inner(media_type: String, name: String) -> Result<bool, String> {
    let out = port::is_text_attachment(media_type, name)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isTextAttachment")]
pub fn is_text_attachment(media_type: String, name: String) -> Result<bool, JsError> {
    is_text_attachment_inner(media_type, name).map_err(|e| JsError::new(&e))
}

/// `fileExtension`.
fn file_extension_inner(name: String) -> Result<String, String> {
    let out = port::file_extension(name)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "fileExtension")]
pub fn file_extension(name: String) -> Result<String, JsError> {
    file_extension_inner(name).map_err(|e| JsError::new(&e))
}

/// `attachmentMediaType`.
fn attachment_media_type_inner(media_type: String, name: String) -> Result<String, String> {
    let out = port::attachment_media_type(media_type, name)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "attachmentMediaType")]
pub fn attachment_media_type(media_type: String, name: String) -> Result<String, JsError> {
    attachment_media_type_inner(media_type, name).map_err(|e| JsError::new(&e))
}

/// `formatAttachmentBytes`.
fn format_attachment_bytes_inner(bytes: f64) -> Result<String, String> {
    let out = port::format_attachment_bytes(bytes)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatAttachmentBytes")]
pub fn format_attachment_bytes(bytes: f64) -> Result<String, JsError> {
    format_attachment_bytes_inner(bytes).map_err(|e| JsError::new(&e))
}
