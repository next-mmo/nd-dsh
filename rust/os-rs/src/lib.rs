//! JS bindings for `src/main/os/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `lightSwitchCandidates`.
#[napi(js_name = "lightSwitchCandidates")]
pub fn light_switch_candidates(env: String) -> napi::Result<Vec<String>> {
    run(move || {
        let env = crate::js::from_json(&env)?;
        let out = port::light_switch_candidates(env)?;
        Ok(out)
    })
}

/// `lightSwitchMessage`.
#[napi(js_name = "lightSwitchMessage")]
pub fn light_switch_message(outcome: String) -> napi::Result<String> {
    run(move || {
        let outcome = crate::js::from_json(&outcome)?;
        let out = port::light_switch_message(outcome)?;
        crate::js::to_json(&out)
    })
}

/// `parseLightSwitchStatus`.
#[napi(js_name = "parseLightSwitchStatus")]
pub fn parse_light_switch_status(stdout: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_light_switch_status(stdout)?;
        crate::js::to_json(&out)
    })
}

/// `linkIdForUrl`.
#[napi(js_name = "linkIdForUrl")]
pub fn link_id_for_url(url: String) -> napi::Result<String> {
    run(move || {
        let out = port::link_id_for_url(url)?;
        Ok(out)
    })
}

/// `collectionEntryId`.
#[napi(js_name = "collectionEntryId")]
pub fn collection_entry_id(kind: String, r#ref: String) -> napi::Result<String> {
    run(move || {
        let out = port::collection_entry_id(kind, r#ref)?;
        Ok(out)
    })
}

/// `validateCollectionFileRef`.
#[napi(js_name = "validateCollectionFileRef")]
pub fn validate_collection_file_ref(r#ref: String) -> napi::Result<String> {
    run(move || {
        let out = port::validate_collection_file_ref(r#ref)?;
        Ok(out)
    })
}

/// `cachePathForUrl`.
#[napi(js_name = "cachePathForUrl")]
pub fn cache_path_for_url(
    cache_dir: String,
    url: String,
    extension: String,
) -> napi::Result<String> {
    run(move || {
        let out = port::cache_path_for_url(cache_dir, url, extension)?;
        Ok(out)
    })
}

/// `findCachedImage`.
#[napi(js_name = "findCachedImage")]
pub async fn find_cached_image(cache_dir: String, url: String) -> napi::Result<String> {
    run_async(async move {
        let out = port::find_cached_image(cache_dir, url).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `bundledWallpaperLinksPath`.
#[napi(js_name = "bundledWallpaperLinksPath")]
pub fn bundled_wallpaper_links_path(paths: String) -> napi::Result<String> {
    run(move || {
        let paths = crate::js::from_json(&paths)?;
        let out = port::bundled_wallpaper_links_path(paths)?;
        Ok(out)
    })
}

/// `bundledLinkFromSeed`.
#[napi(js_name = "bundledLinkFromSeed")]
pub fn bundled_link_from_seed(seed: String) -> napi::Result<String> {
    run(move || {
        let seed = crate::js::from_json(&seed)?;
        let out = port::bundled_link_from_seed(seed)?;
        crate::js::to_json(&out)
    })
}

/// `bundledCollectionFromSeed`.
#[napi(js_name = "bundledCollectionFromSeed")]
pub fn bundled_collection_from_seed(seed: String) -> napi::Result<String> {
    run(move || {
        let seed = crate::js::from_json(&seed)?;
        let out = port::bundled_collection_from_seed(seed)?;
        crate::js::to_json(&out)
    })
}

/// `readWallpaperLinksBundle`.
#[napi(js_name = "readWallpaperLinksBundle")]
pub async fn read_wallpaper_links_bundle(file_path: String) -> napi::Result<String> {
    run_async(async move {
        let out = port::read_wallpaper_links_bundle(file_path).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `wallpaperCommands`.
#[napi(js_name = "wallpaperCommands")]
pub fn wallpaper_commands(
    platform: String,
    image_path: String,
    env: String,
) -> napi::Result<String> {
    run(move || {
        let platform = crate::js::from_json(&platform)?;
        let env = crate::js::from_json(&env)?;
        let out = port::wallpaper_commands(platform, image_path, env)?;
        crate::js::to_json(&out)
    })
}

/// `resolveDefaultWallpaperFolder`.
#[napi(js_name = "resolveDefaultWallpaperFolder")]
pub fn resolve_default_wallpaper_folder() -> napi::Result<String> {
    run(move || {
        let out = port::resolve_default_wallpaper_folder()?;
        Ok(out)
    })
}

/// `normalizeWallpaperPath`.
#[napi(js_name = "normalizeWallpaperPath")]
pub fn normalize_wallpaper_path(raw: Option<String>) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_wallpaper_path(raw)?;
        Ok(out)
    })
}

/// `resolveWallpaperFolder`.
#[napi(js_name = "resolveWallpaperFolder")]
pub async fn resolve_wallpaper_folder(folder_path: Option<String>) -> napi::Result<String> {
    run_async(async move {
        let out = port::resolve_wallpaper_folder(folder_path).await?;
        Ok(out)
    })
    .await
}

/// `listWallpapersInFolder`.
#[napi(js_name = "listWallpapersInFolder")]
pub async fn list_wallpapers_in_folder(folder_path: Option<String>) -> napi::Result<String> {
    run_async(async move {
        let out = port::list_wallpapers_in_folder(folder_path).await?;
        crate::js::to_json(&out)
    })
    .await
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE: std::cell::RefCell<Option<(napi::bindgen_prelude::Uint8Array, napi::bindgen_prelude::Uint8Array)>> =
        const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument and result buffers `index.cjs` writes to and reads from.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads `len` argument bytes, runs `f`, and writes its result; a negative return is the size
/// of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len as usize).min(input.len());
        let mut w = wire::Writer::default();
        match run(|| f(&mut wire::Reader::new(&input[..len]), &mut w)) {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => return Ok(f64::NAN),
            other => other?,
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        Ok(n as f64)
    })
}

/// `lightSwitchCandidates` over the binary wire.
#[napi(js_name = "lightSwitchCandidatesWire")]
pub fn light_switch_candidates_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let env: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::light_switch_candidates(env)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

static S_LIGHT_SWITCH_MESSAGE_0: wire::Schema = wire::Schema::Obj(&[
    ("exitCode", wire::Schema::OptJs(&wire::Schema::Num)),
    ("code", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_LIGHT_SWITCH_MESSAGE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("message", wire::Schema::Str16),
    ("actionable", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `lightSwitchMessage` over the binary wire.
#[napi(js_name = "lightSwitchMessageWire")]
pub fn light_switch_message_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let outcome: serde_json::Value = wire::read_value(r, &S_LIGHT_SWITCH_MESSAGE_0)?;
        let out = &port::light_switch_message(outcome)?;
        wire::write_value(w, out, &S_LIGHT_SWITCH_MESSAGE_OUT)?;
        Ok(())
    })
}

/// `parseLightSwitchStatus` over the binary wire.
#[napi(js_name = "parseLightSwitchStatusWire")]
pub fn parse_light_switch_status_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let stdout: String = r.string16()?;
        let out = &port::parse_light_switch_status(stdout)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_BUNDLED_WALLPAPER_LINKS_PATH_0: wire::Schema = wire::Schema::Obj(&[
    ("appPath", wire::Schema::Str16),
    ("resourcesPath", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `bundledWallpaperLinksPath` over the binary wire.
#[napi(js_name = "bundledWallpaperLinksPathWire")]
pub fn bundled_wallpaper_links_path_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let paths: serde_json::Value = wire::read_value(r, &S_BUNDLED_WALLPAPER_LINKS_PATH_0)?;
        let out = &port::bundled_wallpaper_links_path(paths)?;
        w.string16(out);
        Ok(())
    })
}

static S_BUNDLED_LINK_FROM_SEED_0: wire::Schema = wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("thumb", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_BUNDLED_LINK_FROM_SEED_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("source", wire::Schema::Str16),
    ("addedAt", wire::Schema::Num),
    ("cachedPath", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("cachedSize", wire::Schema::OptJs(&wire::Schema::Num)),
    ("cachedAt", wire::Schema::OptJs(&wire::Schema::Num)),
    ("active", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("thumbUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `bundledLinkFromSeed` over the binary wire.
#[napi(js_name = "bundledLinkFromSeedWire")]
pub fn bundled_link_from_seed_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let seed: serde_json::Value = wire::read_value(r, &S_BUNDLED_LINK_FROM_SEED_0)?;
        let out = &port::bundled_link_from_seed(seed)?;
        wire::write_value(w, out, &S_BUNDLED_LINK_FROM_SEED_OUT)?;
        Ok(())
    })
}

static S_BUNDLED_COLLECTION_FROM_SEED_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("name", wire::Schema::Str16),
    ("createdAt", wire::Schema::OptJs(&wire::Schema::Num)),
    (
        "entries",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::Str16),
            ("ref", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("thumb", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("sourceUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("curated", wire::Schema::OptJs(&wire::Schema::Bool)),
]);
static S_BUNDLED_COLLECTION_FROM_SEED_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("createdAt", wire::Schema::Num),
    (
        "entries",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("kind", wire::Schema::Str16),
            ("ref", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("addedAt", wire::Schema::Num),
            ("thumbUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("active", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
    ("source", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("sourceUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `bundledCollectionFromSeed` over the binary wire.
#[napi(js_name = "bundledCollectionFromSeedWire")]
pub fn bundled_collection_from_seed_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let seed: serde_json::Value = wire::read_value(r, &S_BUNDLED_COLLECTION_FROM_SEED_0)?;
        let out = &port::bundled_collection_from_seed(seed)?;
        wire::write_value(w, out, &S_BUNDLED_COLLECTION_FROM_SEED_OUT)?;
        Ok(())
    })
}

static S_WALLPAPER_COMMANDS_0: wire::Schema = wire::Schema::Dyn;
static S_WALLPAPER_COMMANDS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("file", wire::Schema::Str16),
    ("args", wire::Schema::List(&wire::Schema::Str16)),
    ("env", wire::Schema::Dyn),
    ("optional", wire::Schema::OptJs(&wire::Schema::Bool)),
]));

/// `wallpaperCommands` over the binary wire.
#[napi(js_name = "wallpaperCommandsWire")]
pub fn wallpaper_commands_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let platform: serde_json::Value = wire::read_value(r, &S_WALLPAPER_COMMANDS_0)?;
        let image_path: String = r.string16()?;
        let env: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::wallpaper_commands(platform, image_path, env)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_WALLPAPER_COMMANDS_OUT.inner())?;
        }
        Ok(())
    })
}
