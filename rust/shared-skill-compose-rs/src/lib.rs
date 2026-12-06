//! JS bindings for `src/shared/skill-compose.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `prependSkillDraft`.
fn prepend_skill_draft_inner(current: String, request: String) -> Result<String, String> {
    let out = port::prepend_skill_draft(current, request)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "prependSkillDraft")]
pub fn prepend_skill_draft(current: String, request: String) -> Result<String, JsError> {
    prepend_skill_draft_inner(current, request).map_err(|e| JsError::new(&e))
}
