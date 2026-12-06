//! JS bindings for `src/shared/extension-package.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `normalizeExtensionCategory`.
fn normalize_extension_category_inner(raw: Option<String>) -> Result<String, String> {
    let out = port::normalize_extension_category(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "normalizeExtensionCategory")]
pub fn normalize_extension_category(raw: Option<String>) -> Result<String, JsError> {
    normalize_extension_category_inner(raw).map_err(|e| JsError::new(&e))
}

/// `detectExtensionCategory`.
fn detect_extension_category_inner(pkg: String) -> Result<String, String> {
    let pkg = crate::js::from_json(&pkg)?;
    let out = port::detect_extension_category(pkg)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "detectExtensionCategory")]
pub fn detect_extension_category(pkg: String) -> Result<String, JsError> {
    detect_extension_category_inner(pkg).map_err(|e| JsError::new(&e))
}

/// `extensionCategoryLabel`.
fn extension_category_label_inner(category: String) -> Result<String, String> {
    let category = crate::js::from_json(&category)?;
    let out = port::extension_category_label(category)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "extensionCategoryLabel")]
pub fn extension_category_label(category: String) -> Result<String, JsError> {
    extension_category_label_inner(category).map_err(|e| JsError::new(&e))
}

/// `ndHostMethod`.
fn nd_host_method_inner(id: String) -> Result<String, String> {
    let out = port::nd_host_method(id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "ndHostMethod")]
pub fn nd_host_method(id: String) -> Result<String, JsError> {
    nd_host_method_inner(id).map_err(|e| JsError::new(&e))
}

/// `isNdHostMethod`.
fn is_nd_host_method_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_nd_host_method(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isNdHostMethod")]
pub fn is_nd_host_method(value: String) -> Result<bool, JsError> {
    is_nd_host_method_inner(value).map_err(|e| JsError::new(&e))
}

/// `validateNdExtensionManifest`.
fn validate_nd_extension_manifest_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::validate_nd_extension_manifest(value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "validateNdExtensionManifest")]
pub fn validate_nd_extension_manifest(value: String) -> Result<String, JsError> {
    validate_nd_extension_manifest_inner(value).map_err(|e| JsError::new(&e))
}

/// `requiredPermissionsForManifest`.
fn required_permissions_for_manifest_inner(manifest: String) -> Result<String, String> {
    let manifest = crate::js::from_json(&manifest)?;
    let out = port::required_permissions_for_manifest(manifest)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "requiredPermissionsForManifest")]
pub fn required_permissions_for_manifest(manifest: String) -> Result<String, JsError> {
    required_permissions_for_manifest_inner(manifest).map_err(|e| JsError::new(&e))
}

/// `manifestPermissionIssues`.
fn manifest_permission_issues_inner(manifest: String) -> Result<String, String> {
    let manifest = crate::js::from_json(&manifest)?;
    let out = port::manifest_permission_issues(manifest)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "manifestPermissionIssues")]
pub fn manifest_permission_issues(manifest: String) -> Result<String, JsError> {
    manifest_permission_issues_inner(manifest).map_err(|e| JsError::new(&e))
}

/// `contributionSupportsContext`.
fn contribution_supports_context_inner(
    contexts: Vec<String>,
    context: String,
) -> Result<bool, String> {
    let context = crate::js::from_json(&context)?;
    let out = port::contribution_supports_context(contexts, context)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "contributionSupportsContext")]
pub fn contribution_supports_context(
    contexts: Vec<String>,
    context: String,
) -> Result<bool, JsError> {
    contribution_supports_context_inner(contexts, context).map_err(|e| JsError::new(&e))
}

/// `totalContributions`.
fn total_contributions_inner(contributions: String) -> Result<f64, String> {
    let contributions = crate::js::from_json(&contributions)?;
    let out = port::total_contributions(contributions)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "totalContributions")]
pub fn total_contributions(contributions: String) -> Result<f64, JsError> {
    total_contributions_inner(contributions).map_err(|e| JsError::new(&e))
}

/// `compareVersions`.
fn compare_versions_inner(left: String, right: String) -> Result<f64, String> {
    let out = port::compare_versions(left, right)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "compareVersions")]
pub fn compare_versions(left: String, right: String) -> Result<f64, JsError> {
    compare_versions_inner(left, right).map_err(|e| JsError::new(&e))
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

/// `normalizeExtensionCategory` over the binary wire.
#[wasm_bindgen(js_name = "normalizeExtensionCategoryWire")]
pub fn normalize_extension_category_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::normalize_extension_category(raw)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_DETECT_EXTENSION_CATEGORY_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_DETECT_EXTENSION_CATEGORY_OUT: wire::Schema = wire::Schema::Dyn;

/// `detectExtensionCategory` over the binary wire.
#[wasm_bindgen(js_name = "detectExtensionCategoryWire")]
pub fn detect_extension_category_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let pkg: serde_json::Value = wire::read_value(r, &S_DETECT_EXTENSION_CATEGORY_0)?;
        let out = &port::detect_extension_category(pkg)?;
        wire::write_value(w, out, &S_DETECT_EXTENSION_CATEGORY_OUT)?;
        Ok(())
    })
}

static S_EXTENSION_CATEGORY_LABEL_0: wire::Schema = wire::Schema::Dyn;

/// `extensionCategoryLabel` over the binary wire.
#[wasm_bindgen(js_name = "extensionCategoryLabelWire")]
pub fn extension_category_label_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let category: serde_json::Value = wire::read_value(r, &S_EXTENSION_CATEGORY_LABEL_0)?;
        let out = &port::extension_category_label(category)?;
        w.string16(out);
        Ok(())
    })
}

static S_ND_HOST_METHOD_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("permission", wire::Schema::Dyn),
    ("contexts", wire::Schema::List(&wire::Schema::Str16)),
    ("sensitive", wire::Schema::Bool),
]));

/// `ndHostMethod` over the binary wire.
#[wasm_bindgen(js_name = "ndHostMethodWire")]
pub fn nd_host_method_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let id: String = r.string16()?;
        let out = &port::nd_host_method(id)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_ND_HOST_METHOD_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_IS_ND_HOST_METHOD_0: wire::Schema = wire::Schema::Dyn;

/// `isNdHostMethod` over the binary wire.
#[wasm_bindgen(js_name = "isNdHostMethodWire")]
pub fn is_nd_host_method_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_ND_HOST_METHOD_0)?;
        let out = &port::is_nd_host_method(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_VALIDATE_ND_EXTENSION_MANIFEST_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_ND_EXTENSION_MANIFEST_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateNdExtensionManifest` over the binary wire.
#[wasm_bindgen(js_name = "validateNdExtensionManifestWire")]
pub fn validate_nd_extension_manifest_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_VALIDATE_ND_EXTENSION_MANIFEST_0)?;
        let out = &port::validate_nd_extension_manifest(value)?;
        wire::write_value(w, out, &S_VALIDATE_ND_EXTENSION_MANIFEST_OUT)?;
        Ok(())
    })
}

static S_REQUIRED_PERMISSIONS_FOR_MANIFEST_0: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Dyn),
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("apiVersion", wire::Schema::Num),
    ("contexts", wire::Schema::List(&wire::Schema::Str16)),
    ("permissions", wire::Schema::List(&wire::Schema::Dyn)),
    (
        "settings",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("type", wire::Schema::Str16),
            ("default", wire::Schema::Dyn),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "contributions",
        wire::Schema::Obj(&[
            (
                "tools",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("toolName", wire::Schema::Dyn),
                ])),
            ),
            (
                "skills",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("instructions", wire::Schema::Dyn),
                ])),
            ),
            (
                "commands",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("keywords", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("openViewId", wire::Schema::Dyn),
                    ("startsAgent", wire::Schema::Dyn),
                ])),
            ),
            (
                "views",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("kind", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("itemTitleKey", wire::Schema::Dyn),
                    ("itemBodyKey", wire::Schema::Dyn),
                    ("entry", wire::Schema::Dyn),
                    ("refreshIntervalMs", wire::Schema::Dyn),
                    ("actions", wire::Schema::Dyn),
                ])),
            ),
            (
                "workflows",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("pluginId", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "executable",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("command", wire::Schema::Str16),
            ("args", wire::Schema::List(&wire::Schema::Str16)),
            ("env", wire::Schema::Map16(&wire::Schema::Str16)),
        ])),
    ),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_REQUIRED_PERMISSIONS_FOR_MANIFEST_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Dyn);

/// `requiredPermissionsForManifest` over the binary wire.
#[wasm_bindgen(js_name = "requiredPermissionsForManifestWire")]
pub fn required_permissions_for_manifest_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let manifest: serde_json::Value =
            wire::read_value(r, &S_REQUIRED_PERMISSIONS_FOR_MANIFEST_0)?;
        let out = &port::required_permissions_for_manifest(manifest)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_REQUIRED_PERMISSIONS_FOR_MANIFEST_OUT.inner())?;
        }
        Ok(())
    })
}

static S_MANIFEST_PERMISSION_ISSUES_0: wire::Schema = wire::Schema::Obj(&[
    ("protocol", wire::Schema::Dyn),
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("apiVersion", wire::Schema::Num),
    ("contexts", wire::Schema::List(&wire::Schema::Str16)),
    ("permissions", wire::Schema::List(&wire::Schema::Dyn)),
    (
        "settings",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("key", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("type", wire::Schema::Str16),
            ("default", wire::Schema::Dyn),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "contributions",
        wire::Schema::Obj(&[
            (
                "tools",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("toolName", wire::Schema::Dyn),
                ])),
            ),
            (
                "skills",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("instructions", wire::Schema::Dyn),
                ])),
            ),
            (
                "commands",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("keywords", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("openViewId", wire::Schema::Dyn),
                    ("startsAgent", wire::Schema::Dyn),
                ])),
            ),
            (
                "views",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("kind", wire::Schema::Dyn),
                    ("host", wire::Schema::Dyn),
                    ("itemTitleKey", wire::Schema::Dyn),
                    ("itemBodyKey", wire::Schema::Dyn),
                    ("entry", wire::Schema::Dyn),
                    ("refreshIntervalMs", wire::Schema::Dyn),
                    ("actions", wire::Schema::Dyn),
                ])),
            ),
            (
                "workflows",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("contexts", wire::Schema::Dyn),
                    ("pluginId", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "executable",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("command", wire::Schema::Str16),
            ("args", wire::Schema::List(&wire::Schema::Str16)),
            ("env", wire::Schema::Map16(&wire::Schema::Str16)),
        ])),
    ),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_MANIFEST_PERMISSION_ISSUES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("path", wire::Schema::Str16),
    ("message", wire::Schema::Str16),
]));

/// `manifestPermissionIssues` over the binary wire.
#[wasm_bindgen(js_name = "manifestPermissionIssuesWire")]
pub fn manifest_permission_issues_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let manifest: serde_json::Value = wire::read_value(r, &S_MANIFEST_PERMISSION_ISSUES_0)?;
        let out = &port::manifest_permission_issues(manifest)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_MANIFEST_PERMISSION_ISSUES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_CONTRIBUTION_SUPPORTS_CONTEXT_1: wire::Schema = wire::Schema::Dyn;

/// `contributionSupportsContext` over the binary wire.
#[wasm_bindgen(js_name = "contributionSupportsContextWire")]
pub fn contribution_supports_context_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let contexts: Vec<String> = r.list(|r| r.string16())?;
        let context: serde_json::Value = wire::read_value(r, &S_CONTRIBUTION_SUPPORTS_CONTEXT_1)?;
        let out = &port::contribution_supports_context(contexts, context)?;
        w.bool(*out);
        Ok(())
    })
}

static S_TOTAL_CONTRIBUTIONS_0: wire::Schema = wire::Schema::Obj(&[
    (
        "tools",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("contexts", wire::Schema::List(&wire::Schema::Dyn)),
            ("toolName", wire::Schema::Str16),
        ])),
    ),
    (
        "skills",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("contexts", wire::Schema::List(&wire::Schema::Dyn)),
            ("instructions", wire::Schema::Str16),
        ])),
    ),
    (
        "commands",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "keywords",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("contexts", wire::Schema::List(&wire::Schema::Dyn)),
            ("host", wire::Schema::Dyn),
            ("openViewId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("startsAgent", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
    (
        "views",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("contexts", wire::Schema::List(&wire::Schema::Dyn)),
            ("kind", wire::Schema::Str16),
            ("host", wire::Schema::Dyn),
            ("itemTitleKey", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("itemBodyKey", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("entry", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("refreshIntervalMs", wire::Schema::OptJs(&wire::Schema::Num)),
            ("actions", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "workflows",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("contexts", wire::Schema::List(&wire::Schema::Dyn)),
            ("pluginId", wire::Schema::Str16),
        ])),
    ),
]);

/// `totalContributions` over the binary wire.
#[wasm_bindgen(js_name = "totalContributionsWire")]
pub fn total_contributions_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let contributions: serde_json::Value = wire::read_value(r, &S_TOTAL_CONTRIBUTIONS_0)?;
        let out = &port::total_contributions(contributions)?;
        w.f64(*out);
        Ok(())
    })
}
