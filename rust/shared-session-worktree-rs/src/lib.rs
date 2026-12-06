//! JS bindings for `src/shared/session-worktree.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `sanitizeWorktreeSlug`.
fn sanitize_worktree_slug_inner(input: String, max_length: Option<f64>) -> Result<String, String> {
    let out = port::sanitize_worktree_slug(input, max_length)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sanitizeWorktreeSlug")]
pub fn sanitize_worktree_slug(input: String, max_length: Option<f64>) -> Result<String, JsError> {
    sanitize_worktree_slug_inner(input, max_length).map_err(|e| JsError::new(&e))
}

/// `formatSessionWorktreeBranch`.
fn format_session_worktree_branch_inner(slug: String) -> Result<String, String> {
    let out = port::format_session_worktree_branch(slug)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatSessionWorktreeBranch")]
pub fn format_session_worktree_branch(slug: String) -> Result<String, JsError> {
    format_session_worktree_branch_inner(slug).map_err(|e| JsError::new(&e))
}

/// `shortWorktreeBranchLabel`.
fn short_worktree_branch_label_inner(branch: String) -> Result<String, String> {
    let out = port::short_worktree_branch_label(branch)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "shortWorktreeBranchLabel")]
pub fn short_worktree_branch_label(branch: String) -> Result<String, JsError> {
    short_worktree_branch_label_inner(branch).map_err(|e| JsError::new(&e))
}

/// `parseAheadBehind`.
fn parse_ahead_behind_inner(stdout: String) -> Result<String, String> {
    let out = port::parse_ahead_behind(stdout)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseAheadBehind")]
pub fn parse_ahead_behind(stdout: String) -> Result<String, JsError> {
    parse_ahead_behind_inner(stdout).map_err(|e| JsError::new(&e))
}

/// `parsePorcelainCounts`.
fn parse_porcelain_counts_inner(stdout: String) -> Result<String, String> {
    let out = port::parse_porcelain_counts(stdout)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parsePorcelainCounts")]
pub fn parse_porcelain_counts(stdout: String) -> Result<String, JsError> {
    parse_porcelain_counts_inner(stdout).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

static S_PARSE_AHEAD_BEHIND_OUT: wire::Schema =
    wire::Schema::Obj(&[("behind", wire::Schema::Num), ("ahead", wire::Schema::Num)]);

/// `parseAheadBehind` over the binary wire.
#[wasm_bindgen(js_name = "parseAheadBehindWire")]
pub fn parse_ahead_behind_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_ahead_behind(stdout)?;
        wire::write_value(w, out, &S_PARSE_AHEAD_BEHIND_OUT)?;
        Ok(())
    })
}

static S_PARSE_PORCELAIN_COUNTS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("dirtyCount", wire::Schema::Num),
    ("stagedCount", wire::Schema::Num),
    ("unstagedCount", wire::Schema::Num),
    ("untrackedCount", wire::Schema::Num),
]);

/// `parsePorcelainCounts` over the binary wire.
#[wasm_bindgen(js_name = "parsePorcelainCountsWire")]
pub fn parse_porcelain_counts_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_porcelain_counts(stdout)?;
        wire::write_value(w, out, &S_PARSE_PORCELAIN_COUNTS_OUT)?;
        Ok(())
    })
}
