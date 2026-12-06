//! JS bindings for `src/shared/os-toolkit-schedule.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isOsToolkitBackendChoice`.
fn is_os_toolkit_backend_choice_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_os_toolkit_backend_choice(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isOsToolkitBackendChoice")]
pub fn is_os_toolkit_backend_choice(value: String) -> Result<bool, JsError> {
    is_os_toolkit_backend_choice_inner(value).map_err(|e| JsError::new(&e))
}

/// `parseHHMM`.
fn parse_hhmm_inner(value: String) -> Result<Option<f64>, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::parse_hhmm(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "parseHHMM")]
pub fn parse_hhmm(value: String) -> Result<Option<f64>, JsError> {
    parse_hhmm_inner(value).map_err(|e| JsError::new(&e))
}

/// `formatHHMM`.
fn format_hhmm_inner(minutes: f64) -> Result<String, String> {
    let out = port::format_hhmm(minutes)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "formatHHMM")]
pub fn format_hhmm(minutes: f64) -> Result<String, JsError> {
    format_hhmm_inner(minutes).map_err(|e| JsError::new(&e))
}

/// `isLightNow`.
fn is_light_now_inner(day: f64, night: f64, current: f64) -> Result<bool, String> {
    let out = port::is_light_now(day, night, current)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isLightNow")]
pub fn is_light_now(day: f64, night: f64, current: f64) -> Result<bool, JsError> {
    is_light_now_inner(day, night, current).map_err(|e| JsError::new(&e))
}

/// `timelineSegments`.
fn timeline_segments_inner(schedule: String) -> Result<String, String> {
    let schedule = crate::js::from_json(&schedule)?;
    let out = port::timeline_segments(schedule)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "timelineSegments")]
pub fn timeline_segments(schedule: String) -> Result<String, JsError> {
    timeline_segments_inner(schedule).map_err(|e| JsError::new(&e))
}

/// `describeScheduleIssue`.
fn describe_schedule_issue_inner(reason: String) -> Result<String, String> {
    let out = port::describe_schedule_issue(reason)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "describeScheduleIssue")]
pub fn describe_schedule_issue(reason: String) -> Result<String, JsError> {
    describe_schedule_issue_inner(reason).map_err(|e| JsError::new(&e))
}

/// `resolveOsToolkitSettings`.
fn resolve_os_toolkit_settings_inner(raw: String) -> Result<String, String> {
    let raw = crate::js::from_json(&raw)?;
    let out = port::resolve_os_toolkit_settings(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "resolveOsToolkitSettings")]
pub fn resolve_os_toolkit_settings(raw: String) -> Result<String, JsError> {
    resolve_os_toolkit_settings_inner(raw).map_err(|e| JsError::new(&e))
}

/// `validateOsToolkitSetting`.
fn validate_os_toolkit_setting_inner(key: String, value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::validate_os_toolkit_setting(key, value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "validateOsToolkitSetting")]
pub fn validate_os_toolkit_setting(key: String, value: String) -> Result<String, JsError> {
    validate_os_toolkit_setting_inner(key, value).map_err(|e| JsError::new(&e))
}

/// `osToolkitApplyTarget`.
fn os_toolkit_apply_target_inner(
    extension_id: String,
    contribution_id: String,
    raw_mode: String,
) -> Result<String, String> {
    let raw_mode = crate::js::from_json(&raw_mode)?;
    let out = port::os_toolkit_apply_target(extension_id, contribution_id, raw_mode)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "osToolkitApplyTarget")]
pub fn os_toolkit_apply_target(
    extension_id: String,
    contribution_id: String,
    raw_mode: String,
) -> Result<String, JsError> {
    os_toolkit_apply_target_inner(extension_id, contribution_id, raw_mode)
        .map_err(|e| JsError::new(&e))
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

static S_IS_OS_TOOLKIT_BACKEND_CHOICE_0: wire::Schema = wire::Schema::Dyn;

/// `isOsToolkitBackendChoice` over the binary wire.
#[wasm_bindgen(js_name = "isOsToolkitBackendChoiceWire")]
pub fn is_os_toolkit_backend_choice_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_IS_OS_TOOLKIT_BACKEND_CHOICE_0)?;
        let out = &port::is_os_toolkit_backend_choice(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_PARSE_HHMM_0: wire::Schema = wire::Schema::Dyn;

/// `parseHHMM` over the binary wire.
#[wasm_bindgen(js_name = "parseHHMMWire")]
pub fn parse_hhmm_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: Value = wire::read_value(r, &S_PARSE_HHMM_0)?;
        let out = &port::parse_hhmm(value)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_FORMAT_HHMM_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `formatHHMM` over the binary wire.
#[wasm_bindgen(js_name = "formatHHMMWire")]
pub fn format_hhmm_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let minutes: f64 = r.f64()?;
        let out = &port::format_hhmm(minutes)?;
        wire::write_value(w, out, &S_FORMAT_HHMM_OUT)?;
        Ok(())
    })
}

static S_TIMELINE_SEGMENTS_0: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("dayStart", wire::Schema::Str16),
    ("nightStart", wire::Schema::Str16),
]));
static S_TIMELINE_SEGMENTS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("theme", wire::Schema::Str16),
    ("start", wire::Schema::Num),
    ("end", wire::Schema::Num),
]));

/// `timelineSegments` over the binary wire.
#[wasm_bindgen(js_name = "timelineSegmentsWire")]
pub fn timeline_segments_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let schedule: Option<Value> =
            r.opt_js(|r| wire::read_value(r, S_TIMELINE_SEGMENTS_0.inner()))?;
        let out = &port::timeline_segments(schedule)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_TIMELINE_SEGMENTS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_RESOLVE_OS_TOOLKIT_SETTINGS_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn));
static S_RESOLVE_OS_TOOLKIT_SETTINGS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("schedulerEnabled", wire::Schema::Bool),
    ("backend", wire::Schema::Dyn),
    ("dayStart", wire::Schema::Str16),
    ("nightStart", wire::Schema::Str16),
    ("applyApps", wire::Schema::Bool),
    ("applySystem", wire::Schema::Bool),
    ("lightSwitchSync", wire::Schema::Bool),
    ("startupReconcile", wire::Schema::Bool),
]);

/// `resolveOsToolkitSettings` over the binary wire.
#[wasm_bindgen(js_name = "resolveOsToolkitSettingsWire")]
pub fn resolve_os_toolkit_settings_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<Value> =
            r.opt_js(|r| wire::read_value(r, S_RESOLVE_OS_TOOLKIT_SETTINGS_0.inner()))?;
        let out = &port::resolve_os_toolkit_settings(raw)?;
        wire::write_value(w, out, &S_RESOLVE_OS_TOOLKIT_SETTINGS_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_OS_TOOLKIT_SETTING_1: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_OS_TOOLKIT_SETTING_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateOsToolkitSetting` over the binary wire.
#[wasm_bindgen(js_name = "validateOsToolkitSettingWire")]
pub fn validate_os_toolkit_setting_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let key: String = r.string16()?;
        let value: Value = wire::read_value(r, &S_VALIDATE_OS_TOOLKIT_SETTING_1)?;
        let out = &port::validate_os_toolkit_setting(key, value)?;
        wire::write_value(w, out, &S_VALIDATE_OS_TOOLKIT_SETTING_OUT)?;
        Ok(())
    })
}

static S_OS_TOOLKIT_APPLY_TARGET_2: wire::Schema = wire::Schema::Dyn;
static S_OS_TOOLKIT_APPLY_TARGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `osToolkitApplyTarget` over the binary wire.
#[wasm_bindgen(js_name = "osToolkitApplyTargetWire")]
pub fn os_toolkit_apply_target_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let extension_id: String = r.string16()?;
        let contribution_id: String = r.string16()?;
        let raw_mode: Value = wire::read_value(r, &S_OS_TOOLKIT_APPLY_TARGET_2)?;
        let out = &port::os_toolkit_apply_target(extension_id, contribution_id, raw_mode)?;
        wire::write_value(w, out, &S_OS_TOOLKIT_APPLY_TARGET_OUT)?;
        Ok(())
    })
}
