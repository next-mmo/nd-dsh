//! JS bindings for `src/main/browser/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `isYouTubePage`.
#[napi(js_name = "isYouTubePage")]
pub fn is_you_tube_page(url: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_you_tube_page(url)?;
        Ok(out)
    })
}

/// `parseSemanticSnapshot`.
#[napi(js_name = "parseSemanticSnapshot")]
pub fn parse_semantic_snapshot(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::parse_semantic_snapshot(value)?;
        crate::js::to_json(&out)
    })
}

/// `findComposerElement`.
#[napi(js_name = "findComposerElement")]
pub fn find_composer_element(snapshot: String) -> napi::Result<String> {
    run(move || {
        let snapshot = crate::js::from_json(&snapshot)?;
        let out = port::find_composer_element(snapshot)?;
        crate::js::to_json(&out)
    })
}

/// `findSendButtonElement`.
#[napi(js_name = "findSendButtonElement")]
pub fn find_send_button_element(snapshot: String) -> napi::Result<String> {
    run(move || {
        let snapshot = crate::js::from_json(&snapshot)?;
        let out = port::find_send_button_element(snapshot)?;
        crate::js::to_json(&out)
    })
}

/// `findCloseAttachmentElements`.
#[napi(js_name = "findCloseAttachmentElements")]
pub fn find_close_attachment_elements(snapshot: String) -> napi::Result<String> {
    run(move || {
        let snapshot = crate::js::from_json(&snapshot)?;
        let out = port::find_close_attachment_elements(snapshot)?;
        crate::js::to_json(&out)
    })
}

/// `findNewChatElement`.
#[napi(js_name = "findNewChatElement")]
pub fn find_new_chat_element(snapshot: String) -> napi::Result<String> {
    run(move || {
        let snapshot = crate::js::from_json(&snapshot)?;
        let out = port::find_new_chat_element(snapshot)?;
        crate::js::to_json(&out)
    })
}

/// `analyzeBrowserExtensionManifest`.
#[napi(js_name = "analyzeBrowserExtensionManifest")]
pub fn analyze_browser_extension_manifest(manifest: String) -> napi::Result<String> {
    run(move || {
        let manifest = crate::js::from_json(&manifest)?;
        let out = port::analyze_browser_extension_manifest(manifest)?;
        crate::js::to_json(&out)
    })
}

/// `seedForProfile`.
#[napi(js_name = "seedForProfile")]
pub fn seed_for_profile(profile_id: String) -> napi::Result<f64> {
    run(move || {
        let out = port::seed_for_profile(profile_id)?;
        Ok(out)
    })
}

/// `registrableSite`.
#[napi(js_name = "registrableSite")]
pub fn registrable_site(
    value: Option<String>,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::registrable_site(value)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `requestOrigin`.
#[napi(js_name = "requestOrigin")]
pub fn request_origin(
    value: Option<String>,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::request_origin(value)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `isThirdPartyRequest`.
#[napi(js_name = "isThirdPartyRequest")]
pub fn is_third_party_request(
    initiator_url: Option<String>,
    target_url: String,
) -> napi::Result<bool> {
    run(move || {
        let out = port::is_third_party_request(initiator_url, target_url)?;
        Ok(out)
    })
}

/// `isTrackerUrl`.
#[napi(js_name = "isTrackerUrl")]
pub fn is_tracker_url(value: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_tracker_url(value)?;
        Ok(out)
    })
}

/// `shouldBlockTrackerRequest`.
#[napi(js_name = "shouldBlockTrackerRequest")]
pub fn should_block_tracker_request(input: String) -> napi::Result<bool> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::should_block_tracker_request(input)?;
        Ok(out)
    })
}

/// `privacyRequestHeaders`.
#[napi(js_name = "privacyRequestHeaders")]
pub fn privacy_request_headers(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::privacy_request_headers(input)?;
        crate::js::to_json(&out)
    })
}

/// `sanitizeBrowserUserAgent`.
#[napi(js_name = "sanitizeBrowserUserAgent")]
pub fn sanitize_browser_user_agent(user_agent: String) -> napi::Result<String> {
    run(move || {
        let out = port::sanitize_browser_user_agent(user_agent)?;
        Ok(out)
    })
}

/// `normalizeBrowserUrl`.
#[napi(js_name = "normalizeBrowserUrl")]
pub fn normalize_browser_url(input: String) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_browser_url(input)?;
        Ok(out)
    })
}

/// `isAllowedBrowserUrl`.
#[napi(js_name = "isAllowedBrowserUrl")]
pub fn is_allowed_browser_url(value: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_allowed_browser_url(value)?;
        Ok(out)
    })
}

/// `isNavigationAbortedError`.
#[napi(js_name = "isNavigationAbortedError")]
pub fn is_navigation_aborted_error(error: String) -> napi::Result<bool> {
    run(move || {
        let error = crate::js::from_json(&error)?;
        let out = port::is_navigation_aborted_error(error)?;
        Ok(out)
    })
}

/// `guardExpression`.
#[napi(js_name = "guardExpression")]
pub fn guard_expression(expression: String, allowed_origins: Vec<String>) -> napi::Result<String> {
    run(move || {
        let out = port::guard_expression(expression, allowed_origins)?;
        Ok(out)
    })
}

/// `translatePageReadScript`.
#[napi(js_name = "translatePageReadScript")]
pub fn translate_page_read_script(provider: String) -> napi::Result<String> {
    run(move || {
        let provider = crate::js::from_json(&provider)?;
        let out = port::translate_page_read_script(provider)?;
        Ok(out)
    })
}

/// `assertLoopbackSocketUrl`.
#[napi(js_name = "assertLoopbackSocketUrl")]
pub fn assert_loopback_socket_url(value: String, port: f64) -> napi::Result<String> {
    run(move || {
        let out = port::assert_loopback_socket_url(value, port)?;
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

static S_PARSE_SEMANTIC_SNAPSHOT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_SEMANTIC_SNAPSHOT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("revision", wire::Schema::Num),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "viewport",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
            ("scrollX", wire::Schema::Num),
            ("scrollY", wire::Schema::Num),
        ])),
    ),
    (
        "elements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("ref", wire::Schema::Str16),
            ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
]);

/// `parseSemanticSnapshot` over the binary wire.
#[napi(js_name = "parseSemanticSnapshotWire")]
pub fn parse_semantic_snapshot_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_SEMANTIC_SNAPSHOT_0)?;
        let out = &port::parse_semantic_snapshot(value)?;
        wire::write_value(w, out, &S_PARSE_SEMANTIC_SNAPSHOT_OUT)?;
        Ok(())
    })
}

static S_FIND_COMPOSER_ELEMENT_0: wire::Schema = wire::Schema::Obj(&[
    ("revision", wire::Schema::Num),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "viewport",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
            ("scrollX", wire::Schema::Num),
            ("scrollY", wire::Schema::Num),
        ])),
    ),
    (
        "elements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("ref", wire::Schema::Str16),
            ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
]);
static S_FIND_COMPOSER_ELEMENT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("ref", wire::Schema::Str16),
    ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
]));

/// `findComposerElement` over the binary wire.
#[napi(js_name = "findComposerElementWire")]
pub fn find_composer_element_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value = wire::read_value(r, &S_FIND_COMPOSER_ELEMENT_0)?;
        let out = &port::find_composer_element(snapshot)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_FIND_COMPOSER_ELEMENT_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_FIND_SEND_BUTTON_ELEMENT_0: wire::Schema = wire::Schema::Obj(&[
    ("revision", wire::Schema::Num),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "viewport",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
            ("scrollX", wire::Schema::Num),
            ("scrollY", wire::Schema::Num),
        ])),
    ),
    (
        "elements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("ref", wire::Schema::Str16),
            ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
]);
static S_FIND_SEND_BUTTON_ELEMENT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("ref", wire::Schema::Str16),
    ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
]));

/// `findSendButtonElement` over the binary wire.
#[napi(js_name = "findSendButtonElementWire")]
pub fn find_send_button_element_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value = wire::read_value(r, &S_FIND_SEND_BUTTON_ELEMENT_0)?;
        let out = &port::find_send_button_element(snapshot)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_FIND_SEND_BUTTON_ELEMENT_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_FIND_CLOSE_ATTACHMENT_ELEMENTS_0: wire::Schema = wire::Schema::Obj(&[
    ("revision", wire::Schema::Num),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "viewport",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
            ("scrollX", wire::Schema::Num),
            ("scrollY", wire::Schema::Num),
        ])),
    ),
    (
        "elements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("ref", wire::Schema::Str16),
            ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
]);
static S_FIND_CLOSE_ATTACHMENT_ELEMENTS_OUT: wire::Schema =
    wire::Schema::List(&wire::Schema::Obj(&[
        ("ref", wire::Schema::Str16),
        ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
        ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
        ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
    ]));

/// `findCloseAttachmentElements` over the binary wire.
#[napi(js_name = "findCloseAttachmentElementsWire")]
pub fn find_close_attachment_elements_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value = wire::read_value(r, &S_FIND_CLOSE_ATTACHMENT_ELEMENTS_0)?;
        let out = &port::find_close_attachment_elements(snapshot)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_FIND_CLOSE_ATTACHMENT_ELEMENTS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_FIND_NEW_CHAT_ELEMENT_0: wire::Schema = wire::Schema::Obj(&[
    ("revision", wire::Schema::Num),
    ("url", wire::Schema::Str16),
    ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "viewport",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("width", wire::Schema::Num),
            ("height", wire::Schema::Num),
            ("scrollX", wire::Schema::Num),
            ("scrollY", wire::Schema::Num),
        ])),
    ),
    (
        "elements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("ref", wire::Schema::Str16),
            ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
            ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
        ])),
    ),
]);
static S_FIND_NEW_CHAT_ELEMENT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("ref", wire::Schema::Str16),
    ("tag", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("role", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("text", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("type", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("disabled", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("href", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("sensitive", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("editable", wire::Schema::OptJs(&wire::Schema::Bool)),
]));

/// `findNewChatElement` over the binary wire.
#[napi(js_name = "findNewChatElementWire")]
pub fn find_new_chat_element_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value = wire::read_value(r, &S_FIND_NEW_CHAT_ELEMENT_0)?;
        let out = &port::find_new_chat_element(snapshot)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_FIND_NEW_CHAT_ELEMENT_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_ANALYZE_BROWSER_EXTENSION_MANIFEST_0: wire::Schema =
    wire::Schema::Map16(&wire::Schema::Dyn);
static S_ANALYZE_BROWSER_EXTENSION_MANIFEST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("status", wire::Schema::Dyn),
    ("notes", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `analyzeBrowserExtensionManifest` over the binary wire.
#[napi(js_name = "analyzeBrowserExtensionManifestWire")]
pub fn analyze_browser_extension_manifest_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let manifest: serde_json::Value =
            wire::read_value(r, &S_ANALYZE_BROWSER_EXTENSION_MANIFEST_0)?;
        let out = &port::analyze_browser_extension_manifest(manifest)?;
        wire::write_value(w, out, &S_ANALYZE_BROWSER_EXTENSION_MANIFEST_OUT)?;
        Ok(())
    })
}

static S_SHOULD_BLOCK_TRACKER_REQUEST_0: wire::Schema = wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("initiatorUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("resourceType", wire::Schema::Str16),
]);

/// `shouldBlockTrackerRequest` over the binary wire.
#[napi(js_name = "shouldBlockTrackerRequestWire")]
pub fn should_block_tracker_request_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_SHOULD_BLOCK_TRACKER_REQUEST_0)?;
        let out = &port::should_block_tracker_request(input)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PRIVACY_REQUEST_HEADERS_0: wire::Schema = wire::Schema::Obj(&[
    ("requestHeaders", wire::Schema::Map16(&wire::Schema::Str16)),
    ("initiatorUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("targetUrl", wire::Schema::Str16),
]);
static S_PRIVACY_REQUEST_HEADERS_OUT: wire::Schema = wire::Schema::Map16(&wire::Schema::Str16);

/// `privacyRequestHeaders` over the binary wire.
#[napi(js_name = "privacyRequestHeadersWire")]
pub fn privacy_request_headers_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_PRIVACY_REQUEST_HEADERS_0)?;
        let out = &port::privacy_request_headers(input)?;
        wire::write_value(w, out, &S_PRIVACY_REQUEST_HEADERS_OUT)?;
        Ok(())
    })
}

static S_IS_NAVIGATION_ABORTED_ERROR_0: wire::Schema = wire::Schema::Dyn;

/// `isNavigationAbortedError` over the binary wire.
#[napi(js_name = "isNavigationAbortedErrorWire")]
pub fn is_navigation_aborted_error_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let error: serde_json::Value = wire::read_value(r, &S_IS_NAVIGATION_ABORTED_ERROR_0)?;
        let out = &port::is_navigation_aborted_error(error)?;
        w.bool(*out);
        Ok(())
    })
}

static S_TRANSLATE_PAGE_READ_SCRIPT_0: wire::Schema = wire::Schema::Dyn;

/// `translatePageReadScript` over the binary wire.
#[napi(js_name = "translatePageReadScriptWire")]
pub fn translate_page_read_script_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let provider: serde_json::Value = wire::read_value(r, &S_TRANSLATE_PAGE_READ_SCRIPT_0)?;
        let out = &port::translate_page_read_script(provider)?;
        w.string16(out);
        Ok(())
    })
}
