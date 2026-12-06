//! JS bindings for `src/main/rest-api/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `parseSrt`.
#[napi(js_name = "parseSrt")]
pub fn parse_srt(raw: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_srt(raw)?;
        crate::js::to_json(&out)
    })
}

/// `formatSrt`.
#[napi(js_name = "formatSrt")]
pub fn format_srt(blocks: String) -> napi::Result<String> {
    run(move || {
        let blocks = crate::js::from_json(&blocks)?;
        let out = port::format_srt(blocks)?;
        Ok(out)
    })
}

/// `chunkSrtBlocks`.
#[napi(js_name = "chunkSrtBlocks")]
pub fn chunk_srt_blocks(blocks: String, batch_size: String) -> napi::Result<String> {
    run(move || {
        let blocks = crate::js::from_json(&blocks)?;
        let batch_size = crate::js::from_json(&batch_size)?;
        let out = port::chunk_srt_blocks(blocks, batch_size)?;
        crate::js::to_json(&out)
    })
}

/// `cleanSrtResponse`.
#[napi(js_name = "cleanSrtResponse")]
pub fn clean_srt_response(response: String) -> napi::Result<String> {
    run(move || {
        let out = port::clean_srt_response(response)?;
        Ok(out)
    })
}

/// `mergeTranslatedChunk`.
#[napi(js_name = "mergeTranslatedChunk")]
pub fn merge_translated_chunk(
    original_chunk: String,
    raw_translation: String,
) -> napi::Result<String> {
    run(move || {
        let original_chunk = crate::js::from_json(&original_chunk)?;
        let out = port::merge_translated_chunk(original_chunk, raw_translation)?;
        crate::js::to_json(&out)
    })
}

/// `buildDubbingPrompt`.
#[napi(js_name = "buildDubbingPrompt")]
pub fn build_dubbing_prompt(
    srt_chunk_text: String,
    target_language: String,
    custom_instructions: String,
) -> napi::Result<String> {
    run(move || {
        let target_language = crate::js::from_json(&target_language)?;
        let custom_instructions = crate::js::from_json(&custom_instructions)?;
        let out = port::build_dubbing_prompt(srt_chunk_text, target_language, custom_instructions)?;
        Ok(out)
    })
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

static S_PARSE_SRT_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("index", wire::Schema::Num),
    ("timecode", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `parseSrt` over the binary wire.
#[napi(js_name = "parseSrtWire")]
pub fn parse_srt_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let raw: String = r.string16()?;
        let out = &port::parse_srt(raw)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_SRT_OUT.inner())?;
        }
        Ok(())
    })
}

static S_FORMAT_SRT_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("index", wire::Schema::Num),
    ("timecode", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `formatSrt` over the binary wire.
#[napi(js_name = "formatSrtWire")]
pub fn format_srt_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let blocks: serde_json::Value = wire::read_value(r, &S_FORMAT_SRT_0)?;
        let out = &port::format_srt(blocks)?;
        w.string16(out);
        Ok(())
    })
}

static S_CHUNK_SRT_BLOCKS_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("index", wire::Schema::Num),
    ("timecode", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
]));
static S_CHUNK_SRT_BLOCKS_1: wire::Schema = wire::Schema::OptJs(&wire::Schema::Num);
static S_CHUNK_SRT_BLOCKS_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::List(&wire::Schema::Obj(&[
        ("index", wire::Schema::Num),
        ("timecode", wire::Schema::Str16),
        ("text", wire::Schema::Str16),
        ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
    ])));

/// `chunkSrtBlocks` over the binary wire.
#[napi(js_name = "chunkSrtBlocksWire")]
pub fn chunk_srt_blocks_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let blocks: serde_json::Value = wire::read_value(r, &S_CHUNK_SRT_BLOCKS_0)?;
        let batch_size: serde_json::Value = wire::read_value(r, &S_CHUNK_SRT_BLOCKS_1)?;
        let out = &port::chunk_srt_blocks(blocks, batch_size)?;
        wire::write_value(w, out, &S_CHUNK_SRT_BLOCKS_OUT)?;
        Ok(())
    })
}

static S_MERGE_TRANSLATED_CHUNK_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("index", wire::Schema::Num),
    ("timecode", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
]));
static S_MERGE_TRANSLATED_CHUNK_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("index", wire::Schema::Num),
    ("timecode", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("speakerTag", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `mergeTranslatedChunk` over the binary wire.
#[napi(js_name = "mergeTranslatedChunkWire")]
pub fn merge_translated_chunk_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let original_chunk: serde_json::Value = wire::read_value(r, &S_MERGE_TRANSLATED_CHUNK_0)?;
        let raw_translation: String = r.string16()?;
        let out = &port::merge_translated_chunk(original_chunk, raw_translation)?;
        wire::write_value(w, out, &S_MERGE_TRANSLATED_CHUNK_OUT)?;
        Ok(())
    })
}

static S_BUILD_DUBBING_PROMPT_1: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);
static S_BUILD_DUBBING_PROMPT_2: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `buildDubbingPrompt` over the binary wire.
#[napi(js_name = "buildDubbingPromptWire")]
pub fn build_dubbing_prompt_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let srt_chunk_text: String = r.string16()?;
        let target_language: serde_json::Value = wire::read_value(r, &S_BUILD_DUBBING_PROMPT_1)?;
        let custom_instructions: serde_json::Value =
            wire::read_value(r, &S_BUILD_DUBBING_PROMPT_2)?;
        let out =
            &port::build_dubbing_prompt(srt_chunk_text, target_language, custom_instructions)?;
        w.string16(out);
        Ok(())
    })
}
