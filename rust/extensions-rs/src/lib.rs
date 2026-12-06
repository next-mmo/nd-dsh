//! JS bindings for `src/main/extensions/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `extractQuotedBody`.
#[napi(js_name = "extractQuotedBody")]
pub fn extract_quoted_body(
    events: String,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let events = crate::js::from_json(&events)?;
        let out = port::extract_quoted_body(events)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `mimeToText`.
#[napi(js_name = "mimeToText")]
pub fn mime_to_text(raw: String) -> napi::Result<String> {
    run(move || {
        let out = port::mime_to_text(raw)?;
        Ok(out)
    })
}

/// `parseHeaders`.
#[napi(js_name = "parseHeaders")]
pub fn parse_headers(block: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_headers(block)?;
        crate::js::to_json(&out)
    })
}

/// `decodeHeader`.
#[napi(js_name = "decodeHeader")]
pub fn decode_header(value: String) -> napi::Result<String> {
    run(move || {
        let out = port::decode_header(value)?;
        Ok(out)
    })
}

/// `htmlToText`.
#[napi(js_name = "htmlToText")]
pub fn html_to_text(value: String) -> napi::Result<String> {
    run(move || {
        let out = port::html_to_text(value)?;
        Ok(out)
    })
}

/// `normalizeTotpSecret`.
#[napi(js_name = "normalizeTotpSecret")]
pub fn normalize_totp_secret(input: String) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_totp_secret(input)?;
        Ok(out)
    })
}

/// `asAccountStatus`.
#[napi(js_name = "asAccountStatus")]
pub fn as_account_status(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_account_status(value)?;
        crate::js::to_json(&out)
    })
}

/// `asAccountId`.
#[napi(js_name = "asAccountId")]
pub fn as_account_id(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_account_id(value)?;
        Ok(out)
    })
}

/// `redactRequestForHistory`.
#[napi(js_name = "redactRequestForHistory")]
pub fn redact_request_for_history(request: String) -> napi::Result<String> {
    run(move || {
        let request = crate::js::from_json(&request)?;
        let out = port::redact_request_for_history(request)?;
        crate::js::to_json(&out)
    })
}

/// `sanitizeApiStudioRequest`.
#[napi(js_name = "sanitizeApiStudioRequest")]
pub fn sanitize_api_studio_request(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::sanitize_api_studio_request(value)?;
        crate::js::to_json(&out)
    })
}

/// `capsFromSettings`.
#[napi(js_name = "capsFromSettings")]
pub fn caps_from_settings(settings: String) -> napi::Result<String> {
    run(move || {
        let settings = crate::js::from_json(&settings)?;
        let out = port::caps_from_settings(settings)?;
        crate::js::to_json(&out)
    })
}

/// `parseDisplaySize`.
#[napi(js_name = "parseDisplaySize")]
pub fn parse_display_size(output: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_display_size(output)?;
        crate::js::to_json(&out)
    })
}

/// `browserTabUrl`.
#[napi(js_name = "browserTabUrl")]
pub fn browser_tab_url(text: String) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::browser_tab_url(text)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `miniTabTitle`.
#[napi(js_name = "miniTabTitle")]
pub fn mini_tab_title(text: String, url: String) -> napi::Result<String> {
    run(move || {
        let out = port::mini_tab_title(text, url)?;
        Ok(out)
    })
}

/// `asMiniEntryId`.
#[napi(js_name = "asMiniEntryId")]
pub fn as_mini_entry_id(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_mini_entry_id(value)?;
        Ok(out)
    })
}

/// `sortPackageViews`.
#[napi(js_name = "sortPackageViews")]
pub fn sort_package_views(views: String) -> napi::Result<String> {
    run(move || {
        let views = crate::js::from_json(&views)?;
        let out = port::sort_package_views(views)?;
        crate::js::to_json(&out)
    })
}

/// `isLeapYear`.
#[napi(js_name = "isLeapYear")]
pub fn is_leap_year(year: f64) -> napi::Result<bool> {
    run(move || {
        let out = port::is_leap_year(year)?;
        Ok(out)
    })
}

/// `daysInMonth`.
#[napi(js_name = "daysInMonth")]
pub fn days_in_month(year: f64, month: f64) -> napi::Result<f64> {
    run(move || {
        let out = port::days_in_month(year, month)?;
        Ok(out)
    })
}

/// `parseIsoDate`.
#[napi(js_name = "parseIsoDate")]
pub fn parse_iso_date(date_str: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_iso_date(date_str)?;
        crate::js::to_json(&out)
    })
}

/// `formatIsoDate`.
#[napi(js_name = "formatIsoDate")]
pub fn format_iso_date(year: f64, month: f64, day: f64) -> napi::Result<String> {
    run(move || {
        let out = port::format_iso_date(year, month, day)?;
        Ok(out)
    })
}

/// `differenceInDays`.
#[napi(js_name = "differenceInDays")]
pub fn difference_in_days(from_date_iso: String, to_date_iso: String) -> napi::Result<f64> {
    run(move || {
        let out = port::difference_in_days(from_date_iso, to_date_iso)?;
        Ok(out)
    })
}

/// `advanceRenewalDate`.
#[napi(js_name = "advanceRenewalDate")]
pub fn advance_renewal_date(
    current_date_str: String,
    cycle: String,
    billing_day: Option<f64>,
) -> napi::Result<String> {
    run(move || {
        let out = port::advance_renewal_date(current_date_str, cycle, billing_day)?;
        crate::js::to_json(&out)
    })
}

/// `validateSubscriptionInput`.
#[napi(js_name = "validateSubscriptionInput")]
pub fn validate_subscription_input(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::validate_subscription_input(input)?;
        crate::js::to_json(&out)
    })
}

/// `isVirtualAdapterName`.
#[napi(js_name = "isVirtualAdapterName")]
pub fn is_virtual_adapter_name(name: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_virtual_adapter_name(name)?;
        Ok(out)
    })
}

/// `isVirtualMac`.
#[napi(js_name = "isVirtualMac")]
pub fn is_virtual_mac(mac: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::is_virtual_mac(mac)?;
        Ok(out)
    })
}

/// `isUsableLocalIpv4`.
#[napi(js_name = "isUsableLocalIpv4")]
pub fn is_usable_local_ipv4(address: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_usable_local_ipv4(address)?;
        Ok(out)
    })
}

/// `classifyTransportKind`.
#[napi(js_name = "classifyTransportKind")]
pub fn classify_transport_kind(name: String, address: String) -> napi::Result<String> {
    run(move || {
        let out = port::classify_transport_kind(name, address)?;
        Ok(out)
    })
}

/// `buildConnectionUrl`.
#[napi(js_name = "buildConnectionUrl")]
pub fn build_connection_url(address: String, port: f64, token: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_connection_url(address, port, token)?;
        Ok(out)
    })
}

/// `normalizeRemoteIp`.
#[napi(js_name = "normalizeRemoteIp")]
pub fn normalize_remote_ip(raw_ip: Option<String>) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_remote_ip(raw_ip)?;
        Ok(out)
    })
}

/// `isAllowedLocalRemoteIp`.
#[napi(js_name = "isAllowedLocalRemoteIp")]
pub fn is_allowed_local_remote_ip(raw_ip: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::is_allowed_local_remote_ip(raw_ip)?;
        Ok(out)
    })
}

/// `classifyRemoteTransport`.
#[napi(js_name = "classifyRemoteTransport")]
pub fn classify_remote_transport(
    raw_ip: Option<String>,
    interfaces: String,
) -> napi::Result<String> {
    run(move || {
        let interfaces = crate::js::from_json(&interfaces)?;
        let out = port::classify_remote_transport(raw_ip, interfaces)?;
        crate::js::to_json(&out)
    })
}

/// `starterKitFiles`.
#[napi(js_name = "starterKitFiles")]
pub fn starter_kit_files() -> napi::Result<String> {
    run(move || {
        let out = port::starter_kit_files()?;
        crate::js::to_json(&out)
    })
}

/// `asTicTacToeOutcome`.
#[napi(js_name = "asTicTacToeOutcome")]
pub fn as_tic_tac_toe_outcome(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_tic_tac_toe_outcome(value)?;
        Ok(out)
    })
}

/// `asTutorLessonStatus`.
#[napi(js_name = "asTutorLessonStatus")]
pub fn as_tutor_lesson_status(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_tutor_lesson_status(value)?;
        Ok(out)
    })
}

/// `asWizardChessOutcome`.
#[napi(js_name = "asWizardChessOutcome")]
pub fn as_wizard_chess_outcome(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::as_wizard_chess_outcome(value)?;
        Ok(out)
    })
}

/// `translateRequest`.
#[napi(js_name = "translateRequest")]
pub fn translate_request(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::translate_request(input)?;
        crate::js::to_json(&out)
    })
}

/// `translationUrl`.
#[napi(js_name = "translationUrl")]
pub fn translation_url(request: String) -> napi::Result<String> {
    run(move || {
        let request = crate::js::from_json(&request)?;
        let out = port::translation_url(request)?;
        Ok(out)
    })
}

/// `parseWebviewAssetUrl`.
#[napi(js_name = "parseWebviewAssetUrl")]
pub fn parse_webview_asset_url(raw_url: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_webview_asset_url(raw_url)?;
        crate::js::to_json(&out)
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

static S_EXTRACT_QUOTED_BODY_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("line", wire::Schema::Str16),
    ("literal", wire::Schema::Dyn),
]));

/// `extractQuotedBody` over the binary wire.
#[napi(js_name = "extractQuotedBodyWire")]
pub fn extract_quoted_body_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let events: Vec<Value> =
            r.list(|r| wire::read_value(r, S_EXTRACT_QUOTED_BODY_0.inner()))?;
        let out = &port::extract_quoted_body(events)?;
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

static S_PARSE_HEADERS_OUT: wire::Schema = wire::Schema::Map16(&wire::Schema::Str16);

/// `parseHeaders` over the binary wire.
#[napi(js_name = "parseHeadersWire")]
pub fn parse_headers_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let block: String = r.string16()?;
        let out = &port::parse_headers(block)?;
        wire::write_value(w, out, &S_PARSE_HEADERS_OUT)?;
        Ok(())
    })
}

static S_AS_ACCOUNT_STATUS_0: wire::Schema = wire::Schema::Dyn;
static S_AS_ACCOUNT_STATUS_OUT: wire::Schema = wire::Schema::Dyn;

/// `asAccountStatus` over the binary wire.
#[napi(js_name = "asAccountStatusWire")]
pub fn as_account_status_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_ACCOUNT_STATUS_0)?;
        let out = &port::as_account_status(value)?;
        wire::write_value(w, out, &S_AS_ACCOUNT_STATUS_OUT)?;
        Ok(())
    })
}

static S_AS_ACCOUNT_ID_0: wire::Schema = wire::Schema::Dyn;

/// `asAccountId` over the binary wire.
#[napi(js_name = "asAccountIdWire")]
pub fn as_account_id_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_ACCOUNT_ID_0)?;
        let out = &port::as_account_id(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_REDACT_REQUEST_FOR_HISTORY_0: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("method", wire::Schema::Str16),
    ("url", wire::Schema::Str16),
    (
        "pathVars",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "params",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "headers",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "body",
        wire::Schema::Obj(&[
            ("mode", wire::Schema::Str16),
            ("text", wire::Schema::Str16),
            (
                "fields",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("key", wire::Schema::Dyn),
                    ("value", wire::Schema::Dyn),
                    ("enabled", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "auth",
        wire::Schema::Obj(&[
            ("type", wire::Schema::Str16),
            ("token", wire::Schema::Str16),
            ("username", wire::Schema::Str16),
            ("password", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("addTo", wire::Schema::Str16),
        ]),
    ),
    ("specId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("operationId", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_REDACT_REQUEST_FOR_HISTORY_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("method", wire::Schema::Str16),
    ("url", wire::Schema::Str16),
    (
        "pathVars",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "params",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "headers",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "body",
        wire::Schema::Obj(&[
            ("mode", wire::Schema::Str16),
            ("text", wire::Schema::Str16),
            (
                "fields",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("key", wire::Schema::Dyn),
                    ("value", wire::Schema::Dyn),
                    ("enabled", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "auth",
        wire::Schema::Obj(&[
            ("type", wire::Schema::Str16),
            ("token", wire::Schema::Str16),
            ("username", wire::Schema::Str16),
            ("password", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("addTo", wire::Schema::Str16),
        ]),
    ),
    ("specId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("operationId", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `redactRequestForHistory` over the binary wire.
#[napi(js_name = "redactRequestForHistoryWire")]
pub fn redact_request_for_history_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let request: Value = wire::read_value(r, &S_REDACT_REQUEST_FOR_HISTORY_0)?;
        let out = &port::redact_request_for_history(request)?;
        wire::write_value(w, out, &S_REDACT_REQUEST_FOR_HISTORY_OUT)?;
        Ok(())
    })
}

static S_SANITIZE_API_STUDIO_REQUEST_0: wire::Schema = wire::Schema::Dyn;
static S_SANITIZE_API_STUDIO_REQUEST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("method", wire::Schema::Str16),
    ("url", wire::Schema::Str16),
    (
        "pathVars",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "params",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "headers",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("enabled", wire::Schema::Bool),
        ])),
    ),
    (
        "body",
        wire::Schema::Obj(&[
            ("mode", wire::Schema::Str16),
            ("text", wire::Schema::Str16),
            (
                "fields",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Dyn),
                    ("key", wire::Schema::Dyn),
                    ("value", wire::Schema::Dyn),
                    ("enabled", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "auth",
        wire::Schema::Obj(&[
            ("type", wire::Schema::Str16),
            ("token", wire::Schema::Str16),
            ("username", wire::Schema::Str16),
            ("password", wire::Schema::Str16),
            ("key", wire::Schema::Str16),
            ("value", wire::Schema::Str16),
            ("addTo", wire::Schema::Str16),
        ]),
    ),
    ("specId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("operationId", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `sanitizeApiStudioRequest` over the binary wire.
#[napi(js_name = "sanitizeApiStudioRequestWire")]
pub fn sanitize_api_studio_request_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_SANITIZE_API_STUDIO_REQUEST_0)?;
        let out = &port::sanitize_api_studio_request(value)?;
        wire::write_value(w, out, &S_SANITIZE_API_STUDIO_REQUEST_OUT)?;
        Ok(())
    })
}

static S_CAPS_FROM_SETTINGS_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn));
static S_CAPS_FROM_SETTINGS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Num),
    ("image", wire::Schema::Num),
    ("pinned", wire::Schema::Num),
]);

/// `capsFromSettings` over the binary wire.
#[napi(js_name = "capsFromSettingsWire")]
pub fn caps_from_settings_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let settings: Option<Value> =
            r.opt_js(|r| wire::read_value(r, S_CAPS_FROM_SETTINGS_0.inner()))?;
        let out = &port::caps_from_settings(settings)?;
        wire::write_value(w, out, &S_CAPS_FROM_SETTINGS_OUT)?;
        Ok(())
    })
}

static S_PARSE_DISPLAY_SIZE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("width", wire::Schema::Num),
    ("height", wire::Schema::Num),
]));

/// `parseDisplaySize` over the binary wire.
#[napi(js_name = "parseDisplaySizeWire")]
pub fn parse_display_size_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let output: String = r.string16()?;
        let out = &port::parse_display_size(output)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_DISPLAY_SIZE_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_AS_MINI_ENTRY_ID_0: wire::Schema = wire::Schema::Dyn;

/// `asMiniEntryId` over the binary wire.
#[napi(js_name = "asMiniEntryIdWire")]
pub fn as_mini_entry_id_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_MINI_ENTRY_ID_0)?;
        let out = &port::as_mini_entry_id(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_SORT_PACKAGE_VIEWS_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("protocol", wire::Schema::Str16),
    ("apiVersion", wire::Schema::Num),
    (
        "source",
        wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("location", wire::Schema::Str16),
            ("revision", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("installedAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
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
            ("tools", wire::Schema::Num),
            ("skills", wire::Schema::Num),
            ("commands", wire::Schema::Num),
            ("views", wire::Schema::Num),
            ("workflows", wire::Schema::Num),
        ]),
    ),
    (
        "views",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "commands",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("hasExecutable", wire::Schema::Bool),
    ("previousVersion", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]));
static S_SORT_PACKAGE_VIEWS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("version", wire::Schema::Str16),
    ("protocol", wire::Schema::Str16),
    ("apiVersion", wire::Schema::Num),
    (
        "source",
        wire::Schema::Obj(&[
            ("kind", wire::Schema::Str16),
            ("location", wire::Schema::Str16),
            ("revision", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
    ("installedAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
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
            ("tools", wire::Schema::Num),
            ("skills", wire::Schema::Num),
            ("commands", wire::Schema::Num),
            ("views", wire::Schema::Num),
            ("workflows", wire::Schema::Num),
        ]),
    ),
    (
        "views",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "commands",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("hasExecutable", wire::Schema::Bool),
    ("previousVersion", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `sortPackageViews` over the binary wire.
#[napi(js_name = "sortPackageViewsWire")]
pub fn sort_package_views_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let views: Value = wire::read_value(r, &S_SORT_PACKAGE_VIEWS_0)?;
        let out = &port::sort_package_views(views)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_SORT_PACKAGE_VIEWS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_PARSE_ISO_DATE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("year", wire::Schema::Num),
    ("month", wire::Schema::Num),
    ("day", wire::Schema::Num),
]);

/// `parseIsoDate` over the binary wire.
#[napi(js_name = "parseIsoDateWire")]
pub fn parse_iso_date_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let date_str: String = r.string16()?;
        let out = &port::parse_iso_date(date_str)?;
        wire::write_value(w, out, &S_PARSE_ISO_DATE_OUT)?;
        Ok(())
    })
}

static S_ADVANCE_RENEWAL_DATE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("nextRenewalDate", wire::Schema::Str16),
    ("billingDay", wire::Schema::Num),
]));

/// `advanceRenewalDate` over the binary wire.
#[napi(js_name = "advanceRenewalDateWire")]
pub fn advance_renewal_date_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let current_date_str: String = r.string16()?;
        let cycle: String = r.string16()?;
        let billing_day: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::advance_renewal_date(current_date_str, cycle, billing_day)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_ADVANCE_RENEWAL_DATE_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_VALIDATE_SUBSCRIPTION_INPUT_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_SUBSCRIPTION_INPUT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("name", wire::Schema::Str16),
    ("amount", wire::Schema::Num),
    ("currency", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("nextRenewalDate", wire::Schema::Str16),
    ("billingDay", wire::Schema::OptJs(&wire::Schema::Num)),
    ("cycle", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("reminderDays", wire::Schema::OptJs(&wire::Schema::Num)),
    ("status", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("notes", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("url", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `validateSubscriptionInput` over the binary wire.
#[napi(js_name = "validateSubscriptionInputWire")]
pub fn validate_subscription_input_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: Value = wire::read_value(r, &S_VALIDATE_SUBSCRIPTION_INPUT_0)?;
        let out = &port::validate_subscription_input(input)?;
        wire::write_value(w, out, &S_VALIDATE_SUBSCRIPTION_INPUT_OUT)?;
        Ok(())
    })
}

static S_CLASSIFY_REMOTE_TRANSPORT_1: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_CLASSIFY_REMOTE_TRANSPORT_OUT: wire::Schema = wire::Schema::Dyn;

/// `classifyRemoteTransport` over the binary wire.
#[napi(js_name = "classifyRemoteTransportWire")]
pub fn classify_remote_transport_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let raw_ip: Option<String> = r.opt_js(|r| r.string16())?;
        let interfaces: Value = wire::read_value(r, &S_CLASSIFY_REMOTE_TRANSPORT_1)?;
        let out = &port::classify_remote_transport(raw_ip, interfaces)?;
        wire::write_value(w, out, &S_CLASSIFY_REMOTE_TRANSPORT_OUT)?;
        Ok(())
    })
}

static S_STARTER_KIT_FILES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("path", wire::Schema::Str16),
    ("data", wire::Schema::Str16),
]));

/// `starterKitFiles` over the binary wire.
#[napi(js_name = "starterKitFilesWire")]
pub fn starter_kit_files_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |_r, w| {
        let out = &port::starter_kit_files()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_STARTER_KIT_FILES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_AS_TIC_TAC_TOE_OUTCOME_0: wire::Schema = wire::Schema::Dyn;

/// `asTicTacToeOutcome` over the binary wire.
#[napi(js_name = "asTicTacToeOutcomeWire")]
pub fn as_tic_tac_toe_outcome_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_TIC_TAC_TOE_OUTCOME_0)?;
        let out = &port::as_tic_tac_toe_outcome(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_AS_TUTOR_LESSON_STATUS_0: wire::Schema = wire::Schema::Dyn;

/// `asTutorLessonStatus` over the binary wire.
#[napi(js_name = "asTutorLessonStatusWire")]
pub fn as_tutor_lesson_status_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_TUTOR_LESSON_STATUS_0)?;
        let out = &port::as_tutor_lesson_status(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_AS_WIZARD_CHESS_OUTCOME_0: wire::Schema = wire::Schema::Dyn;

/// `asWizardChessOutcome` over the binary wire.
#[napi(js_name = "asWizardChessOutcomeWire")]
pub fn as_wizard_chess_outcome_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_AS_WIZARD_CHESS_OUTCOME_0)?;
        let out = &port::as_wizard_chess_outcome(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_TRANSLATE_REQUEST_0: wire::Schema = wire::Schema::Map16(&wire::Schema::Dyn);
static S_TRANSLATE_REQUEST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("sourceLanguage", wire::Schema::Str16),
    ("targetLanguage", wire::Schema::Str16),
    ("provider", wire::Schema::Dyn),
    ("model", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "images",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]);

/// `translateRequest` over the binary wire.
#[napi(js_name = "translateRequestWire")]
pub fn translate_request_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: Value = wire::read_value(r, &S_TRANSLATE_REQUEST_0)?;
        let out = &port::translate_request(input)?;
        wire::write_value(w, out, &S_TRANSLATE_REQUEST_OUT)?;
        Ok(())
    })
}

static S_TRANSLATION_URL_0: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("sourceLanguage", wire::Schema::Str16),
    ("targetLanguage", wire::Schema::Str16),
    ("provider", wire::Schema::Dyn),
    ("model", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "images",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]);

/// `translationUrl` over the binary wire.
#[napi(js_name = "translationUrlWire")]
pub fn translation_url_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let request: Value = wire::read_value(r, &S_TRANSLATION_URL_0)?;
        let out = &port::translation_url(request)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_WEBVIEW_ASSET_URL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("token", wire::Schema::Str16),
    ("packageId", wire::Schema::Str16),
    ("packagePath", wire::Schema::Str16),
]));

/// `parseWebviewAssetUrl` over the binary wire.
#[napi(js_name = "parseWebviewAssetUrlWire")]
pub fn parse_webview_asset_url_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let raw_url: String = r.string16()?;
        let out = &port::parse_webview_asset_url(raw_url)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_WEBVIEW_ASSET_URL_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}
