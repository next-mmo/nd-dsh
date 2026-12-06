//! JS bindings for `src/shared/workflow-plugins.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `workflowSnapshotKeyId`.
fn workflow_snapshot_key_id_inner(key: String) -> Result<String, String> {
    let key = crate::js::from_json(&key)?;
    let out = port::workflow_snapshot_key_id(key)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "workflowSnapshotKeyId")]
pub fn workflow_snapshot_key_id(key: String) -> Result<String, JsError> {
    workflow_snapshot_key_id_inner(key).map_err(|e| JsError::new(&e))
}

/// `parseWorkflowPluginManifest`.
fn parse_workflow_plugin_manifest_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_workflow_plugin_manifest(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseWorkflowPluginManifest")]
pub fn parse_workflow_plugin_manifest(value: String) -> Result<String, JsError> {
    parse_workflow_plugin_manifest_inner(value).map_err(|e| JsError::new(&e))
}

/// `parseWorkflowEnvelope`.
fn parse_workflow_envelope_inner(value: String, expected: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let expected = crate::js::from_json(&expected)?;
    let out = port::parse_workflow_envelope(value, expected)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseWorkflowEnvelope")]
pub fn parse_workflow_envelope(value: String, expected: String) -> Result<String, JsError> {
    parse_workflow_envelope_inner(value, expected).map_err(|e| JsError::new(&e))
}

/// `parseWorkflowDetection`.
fn parse_workflow_detection_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_workflow_detection(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseWorkflowDetection")]
pub fn parse_workflow_detection(value: String) -> Result<String, JsError> {
    parse_workflow_detection_inner(value).map_err(|e| JsError::new(&e))
}

/// `parseWorkflowSnapshot`.
fn parse_workflow_snapshot_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_workflow_snapshot(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseWorkflowSnapshot")]
pub fn parse_workflow_snapshot(value: String) -> Result<String, JsError> {
    parse_workflow_snapshot_inner(value).map_err(|e| JsError::new(&e))
}

/// `parseDiagnostics`.
fn parse_diagnostics_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_diagnostics(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseDiagnostics")]
pub fn parse_diagnostics(value: String) -> Result<String, JsError> {
    parse_diagnostics_inner(value).map_err(|e| JsError::new(&e))
}

/// `safeSourcePath`.
fn safe_source_path_inner(value: String, root: Option<String>) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::safe_source_path(value, root)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "safeSourcePath")]
pub fn safe_source_path(value: String, root: Option<String>) -> Result<String, JsError> {
    safe_source_path_inner(value, root).map_err(|e| JsError::new(&e))
}

/// `projectRepositoryBoard`.
fn project_repository_board_inner(snapshot: String, key_prefix: String) -> Result<String, String> {
    let snapshot = crate::js::from_json(&snapshot)?;
    let key_prefix = crate::js::from_json(&key_prefix)?;
    let out = port::project_repository_board(snapshot, key_prefix)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "projectRepositoryBoard")]
pub fn project_repository_board(snapshot: String, key_prefix: String) -> Result<String, JsError> {
    project_repository_board_inner(snapshot, key_prefix).map_err(|e| JsError::new(&e))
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

static S_WORKFLOW_SNAPSHOT_KEY_ID_0: wire::Schema = wire::Schema::Obj(&[
    ("companyId", wire::Schema::Str16),
    ("projectId", wire::Schema::Str16),
    ("pluginId", wire::Schema::Str16),
]);

/// `workflowSnapshotKeyId` over the binary wire.
#[wasm_bindgen(js_name = "workflowSnapshotKeyIdWire")]
pub fn workflow_snapshot_key_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let key: serde_json::Value = wire::read_value(r, &S_WORKFLOW_SNAPSHOT_KEY_ID_0)?;
        let out = &port::workflow_snapshot_key_id(key)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_WORKFLOW_PLUGIN_MANIFEST_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WORKFLOW_PLUGIN_MANIFEST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Dyn),
    ("id", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("surface", wire::Schema::Str16),
    ("ndApiVersion", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    (
        "contributions",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("id", wire::Schema::Str16),
            ("protocolVersion", wire::Schema::OptJs(&wire::Schema::Num)),
            (
                "methods",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            ("hostCommand", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "requestedPermissions",
        wire::Schema::List(&wire::Schema::Dyn),
    ),
    (
        "transport",
        wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("invocation", wire::Schema::Str16),
            (
                "requirements",
                wire::Schema::Obj(&[
                    ("shell", wire::Schema::Bool),
                    ("fixedArgv", wire::Schema::Bool),
                    ("timeoutMs", wire::Schema::Num),
                    ("maxOutputBytes", wire::Schema::Num),
                    ("noInstall", wire::Schema::Bool),
                ]),
            ),
            (
                "methods",
                wire::Schema::Obj(&[
                    ("detect", wire::Schema::Str16),
                    ("readSnapshot", wire::Schema::Str16),
                    ("buildContext", wire::Schema::Str16),
                ]),
            ),
        ]),
    ),
    (
        "upstream",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("package", wire::Schema::Str16),
            (
                "supportedConfigSchemas",
                wire::Schema::List(&wire::Schema::Num),
            ),
            ("supportedModes", wire::Schema::List(&wire::Schema::Str16)),
            ("taskPrefixes", wire::Schema::List(&wire::Schema::Str16)),
        ])),
    ),
    (
        "limitations",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]);

/// `parseWorkflowPluginManifest` over the binary wire.
#[wasm_bindgen(js_name = "parseWorkflowPluginManifestWire")]
pub fn parse_workflow_plugin_manifest_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_WORKFLOW_PLUGIN_MANIFEST_0)?;
        let out = &port::parse_workflow_plugin_manifest(value)?;
        wire::write_value(w, out, &S_PARSE_WORKFLOW_PLUGIN_MANIFEST_OUT)?;
        Ok(())
    })
}

static S_PARSE_WORKFLOW_ENVELOPE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WORKFLOW_ENVELOPE_1: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Str16),
    ("pluginId", wire::Schema::Str16),
]);
static S_PARSE_WORKFLOW_ENVELOPE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Str16),
    (
        "plugin",
        wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("version", wire::Schema::Str16),
        ]),
    ),
    ("root", wire::Schema::Str16),
    (
        "diagnostics",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("severity", wire::Schema::Str16),
            ("code", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("sourcePath", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
]);

/// `parseWorkflowEnvelope` over the binary wire.
#[wasm_bindgen(js_name = "parseWorkflowEnvelopeWire")]
pub fn parse_workflow_envelope_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_WORKFLOW_ENVELOPE_0)?;
        let expected: serde_json::Value = wire::read_value(r, &S_PARSE_WORKFLOW_ENVELOPE_1)?;
        let out = &port::parse_workflow_envelope(value, expected)?;
        wire::write_value(w, out, &S_PARSE_WORKFLOW_ENVELOPE_OUT)?;
        Ok(())
    })
}

static S_PARSE_WORKFLOW_DETECTION_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WORKFLOW_DETECTION_OUT: wire::Schema = wire::Schema::Obj(&[
    ("supported", wire::Schema::Bool),
    (
        "config",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("schemaVersion", wire::Schema::Num),
            ("mode", wire::Schema::Str16),
            ("packageManager", wire::Schema::Str16),
        ])),
    ),
]);

/// `parseWorkflowDetection` over the binary wire.
#[wasm_bindgen(js_name = "parseWorkflowDetectionWire")]
pub fn parse_workflow_detection_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_WORKFLOW_DETECTION_0)?;
        let out = &port::parse_workflow_detection(value)?;
        wire::write_value(w, out, &S_PARSE_WORKFLOW_DETECTION_OUT)?;
        Ok(())
    })
}

static S_PARSE_WORKFLOW_SNAPSHOT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WORKFLOW_SNAPSHOT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("scannedAt", wire::Schema::Str16),
    (
        "git",
        wire::Schema::Obj(&[
            ("available", wire::Schema::Bool),
            ("branch", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("head", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("dirty", wire::Schema::Bool),
        ]),
    ),
    ("stale", wire::Schema::Bool),
    ("lastError", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "tasks",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sourcePath", wire::Schema::Str16),
            ("contentHash", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("lifecycle", wire::Schema::Str16),
            ("displayStatus", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("archived", wire::Schema::Bool),
            ("legacyArchive", wire::Schema::Bool),
            ("prdRefs", wire::Schema::List(&wire::Schema::Str16)),
            ("outcome", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("scope", wire::Schema::List(&wire::Schema::Str16)),
            ("criteria", wire::Schema::List(&wire::Schema::Dyn)),
            ("evidence", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("evidencePresent", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanAcceptance", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "humanAcceptanceRecorded",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("diagnostics", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "prds",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sourcePath", wire::Schema::Str16),
            ("contentHash", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("status", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("inIndex", wire::Schema::Bool),
            ("indexStatus", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("summary", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "diagnostics",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("severity", wire::Schema::Str16),
            ("code", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("sourcePath", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
]);

/// `parseWorkflowSnapshot` over the binary wire.
#[wasm_bindgen(js_name = "parseWorkflowSnapshotWire")]
pub fn parse_workflow_snapshot_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_WORKFLOW_SNAPSHOT_0)?;
        let out = &port::parse_workflow_snapshot(value)?;
        wire::write_value(w, out, &S_PARSE_WORKFLOW_SNAPSHOT_OUT)?;
        Ok(())
    })
}

static S_PARSE_DIAGNOSTICS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DIAGNOSTICS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("severity", wire::Schema::Str16),
    ("code", wire::Schema::Str16),
    ("message", wire::Schema::Str16),
    ("sourcePath", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `parseDiagnostics` over the binary wire.
#[wasm_bindgen(js_name = "parseDiagnosticsWire")]
pub fn parse_diagnostics_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_DIAGNOSTICS_0)?;
        let out = &port::parse_diagnostics(value)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_DIAGNOSTICS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_SAFE_SOURCE_PATH_0: wire::Schema = wire::Schema::Dyn;

/// `safeSourcePath` over the binary wire.
#[wasm_bindgen(js_name = "safeSourcePathWire")]
pub fn safe_source_path_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_SAFE_SOURCE_PATH_0)?;
        let root: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::safe_source_path(value, root)?;
        w.string16(out);
        Ok(())
    })
}

static S_PROJECT_REPOSITORY_BOARD_0: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("scannedAt", wire::Schema::Str16),
    (
        "git",
        wire::Schema::Obj(&[
            ("available", wire::Schema::Bool),
            ("branch", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("head", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("dirty", wire::Schema::Bool),
        ]),
    ),
    ("stale", wire::Schema::Bool),
    ("lastError", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "tasks",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sourcePath", wire::Schema::Str16),
            ("contentHash", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("lifecycle", wire::Schema::Dyn),
            ("displayStatus", wire::Schema::Dyn),
            ("archived", wire::Schema::Bool),
            ("legacyArchive", wire::Schema::Bool),
            ("prdRefs", wire::Schema::List(&wire::Schema::Dyn)),
            ("outcome", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("scope", wire::Schema::List(&wire::Schema::Dyn)),
            ("criteria", wire::Schema::Dyn),
            ("evidence", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("evidencePresent", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("humanAcceptance", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "humanAcceptanceRecorded",
                wire::Schema::OptJs(&wire::Schema::Bool),
            ),
            ("diagnostics", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "prds",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sourcePath", wire::Schema::Str16),
            ("contentHash", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("status", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("inIndex", wire::Schema::Bool),
            ("indexStatus", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("summary", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "diagnostics",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("severity", wire::Schema::Str16),
            ("code", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("sourcePath", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
]));
static S_PROJECT_REPOSITORY_BOARD_1: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);
static S_PROJECT_REPOSITORY_BOARD_OUT: wire::Schema =
    wire::Schema::Map16(&wire::Schema::List(&wire::Schema::Obj(&[
        ("key", wire::Schema::Str16),
        ("sourcePath", wire::Schema::Str16),
        ("title", wire::Schema::Str16),
        ("lifecycle", wire::Schema::Str16),
        ("column", wire::Schema::Str16),
        ("needsAttention", wire::Schema::Bool),
        ("legacyArchive", wire::Schema::Bool),
        ("sourceReported", wire::Schema::Bool),
        ("criteriaTotal", wire::Schema::Num),
        ("criteriaChecked", wire::Schema::Num),
        ("hasEvidence", wire::Schema::Bool),
        ("humanAcceptance", wire::Schema::Bool),
        ("prdRefs", wire::Schema::List(&wire::Schema::Str16)),
        ("warnings", wire::Schema::List(&wire::Schema::Str16)),
    ])));

/// `projectRepositoryBoard` over the binary wire.
#[wasm_bindgen(js_name = "projectRepositoryBoardWire")]
pub fn project_repository_board_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value = wire::read_value(r, &S_PROJECT_REPOSITORY_BOARD_0)?;
        let key_prefix: serde_json::Value = wire::read_value(r, &S_PROJECT_REPOSITORY_BOARD_1)?;
        let out = &port::project_repository_board(snapshot, key_prefix)?;
        wire::write_value(w, out, &S_PROJECT_REPOSITORY_BOARD_OUT)?;
        Ok(())
    })
}
