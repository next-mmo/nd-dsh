//! JS bindings for `src/shared/wallpaper-links.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `normalizeWallpaperCategory`.
fn normalize_wallpaper_category_inner(raw: String) -> Result<Option<String>, String> {
    let raw = crate::js::from_json(&raw)?;
    let out = port::normalize_wallpaper_category(raw)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "normalizeWallpaperCategory")]
pub fn normalize_wallpaper_category(raw: String) -> Result<Option<String>, JsError> {
    normalize_wallpaper_category_inner(raw).map_err(|e| JsError::new(&e))
}

/// `isPrivateHostname`.
fn is_private_hostname_inner(hostname: String) -> Result<bool, String> {
    let out = port::is_private_hostname(hostname)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isPrivateHostname")]
pub fn is_private_hostname(hostname: String) -> Result<bool, JsError> {
    is_private_hostname_inner(hostname).map_err(|e| JsError::new(&e))
}

/// `parseWallpaperLinksBundle`.
fn parse_wallpaper_links_bundle_inner(raw: String) -> Result<String, String> {
    let raw = crate::js::from_json(&raw)?;
    let out = port::parse_wallpaper_links_bundle(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseWallpaperLinksBundle")]
pub fn parse_wallpaper_links_bundle(raw: String) -> Result<String, JsError> {
    parse_wallpaper_links_bundle_inner(raw).map_err(|e| JsError::new(&e))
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

static S_NORMALIZE_WALLPAPER_CATEGORY_0: wire::Schema = wire::Schema::Dyn;

/// `normalizeWallpaperCategory` over the binary wire.
#[wasm_bindgen(js_name = "normalizeWallpaperCategoryWire")]
pub fn normalize_wallpaper_category_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: serde_json::Value = wire::read_value(r, &S_NORMALIZE_WALLPAPER_CATEGORY_0)?;
        let out = &port::normalize_wallpaper_category(raw)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_PARSE_WALLPAPER_LINKS_BUNDLE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WALLPAPER_LINKS_BUNDLE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("schema", wire::Schema::Dyn),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "links",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("url", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("thumb", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "collections",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::Str16),
            ("createdAt", wire::Schema::OptJs(&wire::Schema::Num)),
            ("entries", wire::Schema::List(&wire::Schema::Dyn)),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sourceUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("curated", wire::Schema::OptJs(&wire::Schema::Bool)),
        ]))),
    ),
]);

/// `parseWallpaperLinksBundle` over the binary wire.
#[wasm_bindgen(js_name = "parseWallpaperLinksBundleWire")]
pub fn parse_wallpaper_links_bundle_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: serde_json::Value = wire::read_value(r, &S_PARSE_WALLPAPER_LINKS_BUNDLE_0)?;
        let out = &port::parse_wallpaper_links_bundle(raw)?;
        wire::write_value(w, out, &S_PARSE_WALLPAPER_LINKS_BUNDLE_OUT)?;
        Ok(())
    })
}
