//! JS bindings for `src/shared/extensions.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `cloneBuiltinExtensionDemos`.
fn clone_builtin_extension_demos_inner() -> Result<String, String> {
    let out = port::clone_builtin_extension_demos()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "cloneBuiltinExtensionDemos")]
pub fn clone_builtin_extension_demos() -> Result<String, JsError> {
    clone_builtin_extension_demos_inner().map_err(|e| JsError::new(&e))
}

/// `providerAllowed`.
fn provider_allowed_inner(extension: String, provider: String) -> Result<bool, String> {
    let extension = crate::js::from_json(&extension)?;
    let provider = crate::js::from_json(&provider)?;
    let out = port::provider_allowed(extension, provider)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "providerAllowed")]
pub fn provider_allowed(extension: String, provider: String) -> Result<bool, JsError> {
    provider_allowed_inner(extension, provider).map_err(|e| JsError::new(&e))
}

/// `hasExecutableToolRuntime`.
fn has_executable_tool_runtime_inner(extension: String) -> Result<bool, String> {
    let extension = crate::js::from_json(&extension)?;
    let out = port::has_executable_tool_runtime(extension)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "hasExecutableToolRuntime")]
pub fn has_executable_tool_runtime(extension: String) -> Result<bool, JsError> {
    has_executable_tool_runtime_inner(extension).map_err(|e| JsError::new(&e))
}

/// `resolveExtensionRoute`.
fn resolve_extension_route_inner(
    extension: String,
    engine: String,
    provider: String,
) -> Result<String, String> {
    let extension = crate::js::from_json(&extension)?;
    let engine = crate::js::from_json(&engine)?;
    let provider = crate::js::from_json(&provider)?;
    let out = port::resolve_extension_route(extension, engine, provider)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveExtensionRoute")]
pub fn resolve_extension_route(
    extension: String,
    engine: String,
    provider: String,
) -> Result<String, JsError> {
    resolve_extension_route_inner(extension, engine, provider).map_err(|e| JsError::new(&e))
}

/// `appendExtensionContext`.
fn append_extension_context_inner(prompt: String, bindings: String) -> Result<String, String> {
    let bindings = crate::js::from_json(&bindings)?;
    let out = port::append_extension_context(prompt, bindings)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "appendExtensionContext")]
pub fn append_extension_context(prompt: String, bindings: String) -> Result<String, JsError> {
    append_extension_context_inner(prompt, bindings).map_err(|e| JsError::new(&e))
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

static S_CLONE_BUILTIN_EXTENSION_DEMOS_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("description", wire::Schema::Str16),
        ("surface", wire::Schema::Str16),
        ("version", wire::Schema::Str16),
        ("enabled", wire::Schema::Bool),
        ("builtInDemo", wire::Schema::OptJs(&wire::Schema::Bool)),
        ("demoPrompt", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("instructions", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("runtime", wire::Schema::Dyn),
        (
            "engineRoutes",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("engineId", wire::Schema::Str16),
                ("adapter", wire::Schema::Dyn),
            ])),
        ),
        (
            "providerRoutes",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("providerId", wire::Schema::Str16),
                ("enabled", wire::Schema::Bool),
            ])),
        ),
    ]));

/// `cloneBuiltinExtensionDemos` over the binary wire.
#[wasm_bindgen(js_name = "cloneBuiltinExtensionDemosWire")]
pub fn clone_builtin_extension_demos_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::clone_builtin_extension_demos()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_CLONE_BUILTIN_EXTENSION_DEMOS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_PROVIDER_ALLOWED_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("surface", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("enabled", wire::Schema::Bool),
    ("builtInDemo", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("demoPrompt", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("instructions", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("runtime", wire::Schema::Dyn),
    (
        "engineRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("engineId", wire::Schema::Str16),
            ("adapter", wire::Schema::Str16),
        ])),
    ),
    (
        "providerRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("providerId", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
]);

/// `providerAllowed` over the binary wire.
#[wasm_bindgen(js_name = "providerAllowedWire")]
pub fn provider_allowed_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let extension: serde_json::Value = wire::read_value(r, &S_PROVIDER_ALLOWED_0)?;
        let provider: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::provider_allowed(extension, provider)?;
        w.bool(*out);
        Ok(())
    })
}

static S_HAS_EXECUTABLE_TOOL_RUNTIME_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("surface", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("enabled", wire::Schema::Bool),
    ("builtInDemo", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("demoPrompt", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("instructions", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("runtime", wire::Schema::Dyn),
    (
        "engineRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("engineId", wire::Schema::Str16),
            ("adapter", wire::Schema::Str16),
        ])),
    ),
    (
        "providerRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("providerId", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
]);

/// `hasExecutableToolRuntime` over the binary wire.
#[wasm_bindgen(js_name = "hasExecutableToolRuntimeWire")]
pub fn has_executable_tool_runtime_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let extension: serde_json::Value = wire::read_value(r, &S_HAS_EXECUTABLE_TOOL_RUNTIME_0)?;
        let out = &port::has_executable_tool_runtime(extension)?;
        w.bool(*out);
        Ok(())
    })
}

static S_RESOLVE_EXTENSION_ROUTE_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("surface", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("enabled", wire::Schema::Bool),
    ("builtInDemo", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("demoPrompt", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("instructions", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("runtime", wire::Schema::Dyn),
    (
        "engineRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("engineId", wire::Schema::Str16),
            ("adapter", wire::Schema::Str16),
        ])),
    ),
    (
        "providerRoutes",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("providerId", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
]);
static S_RESOLVE_EXTENSION_ROUTE_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_EXTENSION_ROUTE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("extensionId", wire::Schema::Str16),
    ("engineId", wire::Schema::Str16),
    ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("adapter", wire::Schema::Dyn),
    ("supported", wire::Schema::Bool),
    ("reason", wire::Schema::Str16),
]);

/// `resolveExtensionRoute` over the binary wire.
#[wasm_bindgen(js_name = "resolveExtensionRouteWire")]
pub fn resolve_extension_route_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let extension: serde_json::Value = wire::read_value(r, &S_RESOLVE_EXTENSION_ROUTE_0)?;
        let engine: serde_json::Value = wire::read_value(r, &S_RESOLVE_EXTENSION_ROUTE_1)?;
        let provider: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::resolve_extension_route(extension, engine, provider)?;
        wire::write_value(w, out, &S_RESOLVE_EXTENSION_ROUTE_OUT)?;
        Ok(())
    })
}

static S_APPEND_EXTENSION_CONTEXT_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "extension",
        wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("surface", wire::Schema::Str16),
            ("version", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
            ("builtInDemo", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("demoPrompt", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("instructions", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("runtime", wire::Schema::Dyn),
            ("engineRoutes", wire::Schema::List(&wire::Schema::Dyn)),
            ("providerRoutes", wire::Schema::List(&wire::Schema::Dyn)),
        ]),
    ),
    (
        "route",
        wire::Schema::Obj(&[
            ("extensionId", wire::Schema::Str16),
            ("engineId", wire::Schema::Str16),
            ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("adapter", wire::Schema::Dyn),
            ("supported", wire::Schema::Bool),
            ("reason", wire::Schema::Str16),
        ]),
    ),
]));

/// `appendExtensionContext` over the binary wire.
#[wasm_bindgen(js_name = "appendExtensionContextWire")]
pub fn append_extension_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let prompt: String = r.string16()?;
        let bindings: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_APPEND_EXTENSION_CONTEXT_1.inner()))?;
        let out = &port::append_extension_context(prompt, bindings)?;
        w.string16(out);
        Ok(())
    })
}
