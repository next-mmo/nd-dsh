//! JS bindings for `src/shared/git-ship-draft.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isValidBranchRef`.
fn is_valid_branch_ref_inner(branch: Option<String>) -> Result<bool, String> {
    let out = port::is_valid_branch_ref(branch)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isValidBranchRef")]
pub fn is_valid_branch_ref(branch: Option<String>) -> Result<bool, JsError> {
    is_valid_branch_ref_inner(branch).map_err(|e| JsError::new(&e))
}

/// `detectRemoteProvider`.
fn detect_remote_provider_inner(host: String) -> Result<String, String> {
    let out = port::detect_remote_provider(host)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "detectRemoteProvider")]
pub fn detect_remote_provider(host: String) -> Result<String, JsError> {
    detect_remote_provider_inner(host).map_err(|e| JsError::new(&e))
}

/// `parseGitRemoteUrl`.
fn parse_git_remote_url_inner(raw_url: Option<String>) -> Result<String, String> {
    let out = port::parse_git_remote_url(raw_url)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseGitRemoteUrl")]
pub fn parse_git_remote_url(raw_url: Option<String>) -> Result<String, JsError> {
    parse_git_remote_url_inner(raw_url).map_err(|e| JsError::new(&e))
}

/// `buildCompareUrl`.
fn build_compare_url_inner(options: String) -> Result<String, String> {
    let options = crate::js::from_json(&options)?;
    let out = port::build_compare_url(options)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildCompareUrl")]
pub fn build_compare_url(options: String) -> Result<String, JsError> {
    build_compare_url_inner(options).map_err(|e| JsError::new(&e))
}

/// `inferDefaultBaseBranch`.
fn infer_default_base_branch_inner(branches: String) -> Result<String, String> {
    let branches = crate::js::from_json(&branches)?;
    let out = port::infer_default_base_branch(branches)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "inferDefaultBaseBranch")]
pub fn infer_default_base_branch(branches: String) -> Result<String, JsError> {
    infer_default_base_branch_inner(branches).map_err(|e| JsError::new(&e))
}

/// `preferredRemoteName`.
fn preferred_remote_name_inner(remotes: Vec<String>) -> Result<String, String> {
    let out = port::preferred_remote_name(remotes)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "preferredRemoteName")]
pub fn preferred_remote_name(remotes: Vec<String>) -> Result<String, JsError> {
    preferred_remote_name_inner(remotes).map_err(|e| JsError::new(&e))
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

static S_PARSE_GIT_REMOTE_URL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("provider", wire::Schema::Str16),
    ("host", wire::Schema::Str16),
    ("repoPath", wire::Schema::Str16),
    ("webUrl", wire::Schema::Str16),
]));

/// `parseGitRemoteUrl` over the binary wire.
#[wasm_bindgen(js_name = "parseGitRemoteUrlWire")]
pub fn parse_git_remote_url_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw_url: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::parse_git_remote_url(raw_url)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_GIT_REMOTE_URL_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_BUILD_COMPARE_URL_0: wire::Schema = wire::Schema::Obj(&[
    ("remoteUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("headBranch", wire::Schema::Str16),
    ("baseBranch", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("body", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_BUILD_COMPARE_URL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `buildCompareUrl` over the binary wire.
#[wasm_bindgen(js_name = "buildCompareUrlWire")]
pub fn build_compare_url_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let options: serde_json::Value = wire::read_value(r, &S_BUILD_COMPARE_URL_0)?;
        let out = &port::build_compare_url(options)?;
        wire::write_value(w, out, &S_BUILD_COMPARE_URL_OUT)?;
        Ok(())
    })
}

static S_INFER_DEFAULT_BASE_BRANCH_0: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[("name", wire::Schema::Str16)]));

/// `inferDefaultBaseBranch` over the binary wire.
#[wasm_bindgen(js_name = "inferDefaultBaseBranchWire")]
pub fn infer_default_base_branch_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let branches: serde_json::Value = wire::read_value(r, &S_INFER_DEFAULT_BASE_BRANCH_0)?;
        let out = &port::infer_default_base_branch(branches)?;
        w.string16(out);
        Ok(())
    })
}

static S_PREFERRED_REMOTE_NAME_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `preferredRemoteName` over the binary wire.
#[wasm_bindgen(js_name = "preferredRemoteNameWire")]
pub fn preferred_remote_name_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let remotes: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::preferred_remote_name(remotes)?;
        wire::write_value(w, out, &S_PREFERRED_REMOTE_NAME_OUT)?;
        Ok(())
    })
}
