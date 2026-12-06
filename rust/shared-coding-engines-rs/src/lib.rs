//! JS bindings for `src/shared/coding-engines.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `chatGptWebEngineDescriptor`.
fn chat_gpt_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::chat_gpt_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "chatGptWebEngineDescriptor")]
pub fn chat_gpt_web_engine_descriptor() -> Result<String, JsError> {
    chat_gpt_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `geminiWebEngineDescriptor`.
fn gemini_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::gemini_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "geminiWebEngineDescriptor")]
pub fn gemini_web_engine_descriptor() -> Result<String, JsError> {
    gemini_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `aiStudioWebEngineDescriptor`.
fn ai_studio_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::ai_studio_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "aiStudioWebEngineDescriptor")]
pub fn ai_studio_web_engine_descriptor() -> Result<String, JsError> {
    ai_studio_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `deepSeekWebEngineDescriptor`.
fn deep_seek_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::deep_seek_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "deepSeekWebEngineDescriptor")]
pub fn deep_seek_web_engine_descriptor() -> Result<String, JsError> {
    deep_seek_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `grokWebEngineDescriptor`.
fn grok_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::grok_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "grokWebEngineDescriptor")]
pub fn grok_web_engine_descriptor() -> Result<String, JsError> {
    grok_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `qwenWebEngineDescriptor`.
fn qwen_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::qwen_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "qwenWebEngineDescriptor")]
pub fn qwen_web_engine_descriptor() -> Result<String, JsError> {
    qwen_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `zaiWebEngineDescriptor`.
fn zai_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::zai_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "zaiWebEngineDescriptor")]
pub fn zai_web_engine_descriptor() -> Result<String, JsError> {
    zai_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `mistralWebEngineDescriptor`.
fn mistral_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::mistral_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "mistralWebEngineDescriptor")]
pub fn mistral_web_engine_descriptor() -> Result<String, JsError> {
    mistral_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `perplexityWebEngineDescriptor`.
fn perplexity_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::perplexity_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "perplexityWebEngineDescriptor")]
pub fn perplexity_web_engine_descriptor() -> Result<String, JsError> {
    perplexity_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `poeWebEngineDescriptor`.
fn poe_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::poe_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "poeWebEngineDescriptor")]
pub fn poe_web_engine_descriptor() -> Result<String, JsError> {
    poe_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `arenaWebEngineDescriptor`.
fn arena_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::arena_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "arenaWebEngineDescriptor")]
pub fn arena_web_engine_descriptor() -> Result<String, JsError> {
    arena_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `metaWebEngineDescriptor`.
fn meta_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::meta_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "metaWebEngineDescriptor")]
pub fn meta_web_engine_descriptor() -> Result<String, JsError> {
    meta_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `duckWebEngineDescriptor`.
fn duck_web_engine_descriptor_inner() -> Result<String, String> {
    let out = port::duck_web_engine_descriptor()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "duckWebEngineDescriptor")]
pub fn duck_web_engine_descriptor() -> Result<String, JsError> {
    duck_web_engine_descriptor_inner().map_err(|e| JsError::new(&e))
}

/// `workerAssignableCodingEngines`.
fn worker_assignable_coding_engines_inner(engines: String) -> Result<String, String> {
    let engines = crate::js::from_json(&engines)?;
    let out = port::worker_assignable_coding_engines(engines)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "workerAssignableCodingEngines")]
pub fn worker_assignable_coding_engines(engines: String) -> Result<String, JsError> {
    worker_assignable_coding_engines_inner(engines).map_err(|e| JsError::new(&e))
}

/// `codingEngineInstallCommand`.
fn coding_engine_install_command_inner(
    help: String,
    platform: String,
) -> Result<Option<String>, String> {
    let help = crate::js::from_json(&help)?;
    let out = port::coding_engine_install_command(help, platform)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "codingEngineInstallCommand")]
pub fn coding_engine_install_command(
    help: String,
    platform: String,
) -> Result<Option<String>, JsError> {
    coding_engine_install_command_inner(help, platform).map_err(|e| JsError::new(&e))
}

/// `buildCodingEngineCatalog`.
fn build_coding_engine_catalog_inner(availability: String) -> Result<String, String> {
    let availability = crate::js::from_json(&availability)?;
    let out = port::build_coding_engine_catalog(availability)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildCodingEngineCatalog")]
pub fn build_coding_engine_catalog(availability: String) -> Result<String, JsError> {
    build_coding_engine_catalog_inner(availability).map_err(|e| JsError::new(&e))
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

static S_CHAT_GPT_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `chatGptWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "chatGptWebEngineDescriptorWire")]
pub fn chat_gpt_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::chat_gpt_web_engine_descriptor()?;
        wire::write_value(w, out, &S_CHAT_GPT_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_GEMINI_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `geminiWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "geminiWebEngineDescriptorWire")]
pub fn gemini_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::gemini_web_engine_descriptor()?;
        wire::write_value(w, out, &S_GEMINI_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_AI_STUDIO_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `aiStudioWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "aiStudioWebEngineDescriptorWire")]
pub fn ai_studio_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::ai_studio_web_engine_descriptor()?;
        wire::write_value(w, out, &S_AI_STUDIO_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_DEEP_SEEK_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `deepSeekWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "deepSeekWebEngineDescriptorWire")]
pub fn deep_seek_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::deep_seek_web_engine_descriptor()?;
        wire::write_value(w, out, &S_DEEP_SEEK_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_GROK_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `grokWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "grokWebEngineDescriptorWire")]
pub fn grok_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::grok_web_engine_descriptor()?;
        wire::write_value(w, out, &S_GROK_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_QWEN_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `qwenWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "qwenWebEngineDescriptorWire")]
pub fn qwen_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::qwen_web_engine_descriptor()?;
        wire::write_value(w, out, &S_QWEN_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_ZAI_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `zaiWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "zaiWebEngineDescriptorWire")]
pub fn zai_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::zai_web_engine_descriptor()?;
        wire::write_value(w, out, &S_ZAI_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_MISTRAL_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `mistralWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "mistralWebEngineDescriptorWire")]
pub fn mistral_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::mistral_web_engine_descriptor()?;
        wire::write_value(w, out, &S_MISTRAL_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_PERPLEXITY_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `perplexityWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "perplexityWebEngineDescriptorWire")]
pub fn perplexity_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::perplexity_web_engine_descriptor()?;
        wire::write_value(w, out, &S_PERPLEXITY_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_POE_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `poeWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "poeWebEngineDescriptorWire")]
pub fn poe_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::poe_web_engine_descriptor()?;
        wire::write_value(w, out, &S_POE_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_ARENA_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `arenaWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "arenaWebEngineDescriptorWire")]
pub fn arena_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::arena_web_engine_descriptor()?;
        wire::write_value(w, out, &S_ARENA_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_META_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `metaWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "metaWebEngineDescriptorWire")]
pub fn meta_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::meta_web_engine_descriptor()?;
        wire::write_value(w, out, &S_META_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_DUCK_WEB_ENGINE_DESCRIPTOR_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]);

/// `duckWebEngineDescriptor` over the binary wire.
#[wasm_bindgen(js_name = "duckWebEngineDescriptorWire")]
pub fn duck_web_engine_descriptor_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::duck_web_engine_descriptor()?;
        wire::write_value(w, out, &S_DUCK_WEB_ENGINE_DESCRIPTOR_OUT)?;
        Ok(())
    })
}

static S_WORKER_ASSIGNABLE_CODING_ENGINES_0: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("integration", wire::Schema::Str16),
        ("available", wire::Schema::Bool),
        ("description", wire::Schema::Str16),
        (
            "unavailableReason",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "capabilities",
            wire::Schema::Obj(&[
                ("workspace", wire::Schema::Bool),
                ("filesystem", wire::Schema::Bool),
                ("shell", wire::Schema::Bool),
                ("browser", wire::Schema::Bool),
                ("skills", wire::Schema::Bool),
                ("mcp", wire::Schema::Bool),
                ("modelProviderRouting", wire::Schema::Bool),
                (
                    "nativeModelSelection",
                    wire::Schema::OptJs(&wire::Schema::Bool),
                ),
                ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
                ("humanApprovals", wire::Schema::Bool),
                ("streaming", wire::Schema::Bool),
                ("persistentSessions", wire::Schema::Bool),
            ]),
        ),
        (
            "workerInstructions",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "installHelp",
            wire::Schema::OptJs(&wire::Schema::Obj(&[
                ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
                ("command", wire::Schema::Dyn),
            ])),
        ),
    ]));
static S_WORKER_ASSIGNABLE_CODING_ENGINES_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("integration", wire::Schema::Str16),
        ("available", wire::Schema::Bool),
        ("description", wire::Schema::Str16),
        (
            "unavailableReason",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "capabilities",
            wire::Schema::Obj(&[
                ("workspace", wire::Schema::Bool),
                ("filesystem", wire::Schema::Bool),
                ("shell", wire::Schema::Bool),
                ("browser", wire::Schema::Bool),
                ("skills", wire::Schema::Bool),
                ("mcp", wire::Schema::Bool),
                ("modelProviderRouting", wire::Schema::Bool),
                (
                    "nativeModelSelection",
                    wire::Schema::OptJs(&wire::Schema::Bool),
                ),
                ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
                ("humanApprovals", wire::Schema::Bool),
                ("streaming", wire::Schema::Bool),
                ("persistentSessions", wire::Schema::Bool),
            ]),
        ),
        (
            "workerInstructions",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        (
            "installHelp",
            wire::Schema::OptJs(&wire::Schema::Obj(&[
                ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
                ("command", wire::Schema::Dyn),
            ])),
        ),
    ]));

/// `workerAssignableCodingEngines` over the binary wire.
#[wasm_bindgen(js_name = "workerAssignableCodingEnginesWire")]
pub fn worker_assignable_coding_engines_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let engines: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_WORKER_ASSIGNABLE_CODING_ENGINES_0.inner()))?;
        let out = &port::worker_assignable_coding_engines(engines)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_WORKER_ASSIGNABLE_CODING_ENGINES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_CODING_ENGINE_INSTALL_COMMAND_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("command", wire::Schema::Dyn),
    ]));

/// `codingEngineInstallCommand` over the binary wire.
#[wasm_bindgen(js_name = "codingEngineInstallCommandWire")]
pub fn coding_engine_install_command_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let help: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_CODING_ENGINE_INSTALL_COMMAND_0.inner()))?;
        let platform: String = r.string16()?;
        let out = &port::coding_engine_install_command(help, platform)?;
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

static S_BUILD_CODING_ENGINE_CATALOG_0: wire::Schema = wire::Schema::Obj(&[
    ("harnessReady", wire::Schema::Bool),
    ("nativeReady", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("codexReady", wire::Schema::Bool),
    ("codexCliReady", wire::Schema::Bool),
    ("antigravityReady", wire::Schema::Bool),
    ("zcodeCliReady", wire::Schema::Bool),
    ("piCodingReady", wire::Schema::Bool),
    ("cursorCliReady", wire::Schema::Bool),
    ("claudeCodeCliReady", wire::Schema::Bool),
]);
static S_BUILD_CODING_ENGINE_CATALOG_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("integration", wire::Schema::Str16),
    ("available", wire::Schema::Bool),
    ("description", wire::Schema::Str16),
    (
        "unavailableReason",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "capabilities",
        wire::Schema::Obj(&[
            ("workspace", wire::Schema::Bool),
            ("filesystem", wire::Schema::Bool),
            ("shell", wire::Schema::Bool),
            ("browser", wire::Schema::Bool),
            ("skills", wire::Schema::Bool),
            ("mcp", wire::Schema::Bool),
            ("modelProviderRouting", wire::Schema::Bool),
            (
                "nativeModelSelection",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("readOnlyReview", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanApprovals", wire::Schema::Bool),
            ("streaming", wire::Schema::Bool),
            ("persistentSessions", wire::Schema::Bool),
        ]),
    ),
    (
        "workerInstructions",
        wire::Schema::OptJs(&wire::Schema::Str16),
    ),
    (
        "installHelp",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("command", wire::Schema::Dyn),
        ])),
    ),
]));

/// `buildCodingEngineCatalog` over the binary wire.
#[wasm_bindgen(js_name = "buildCodingEngineCatalogWire")]
pub fn build_coding_engine_catalog_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let availability: serde_json::Value =
            wire::read_value(r, &S_BUILD_CODING_ENGINE_CATALOG_0)?;
        let out = &port::build_coding_engine_catalog(availability)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_CODING_ENGINE_CATALOG_OUT.inner())?;
        }
        Ok(())
    })
}
