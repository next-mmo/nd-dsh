//! JS bindings for `src/shared/shortcuts.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isGlobalShortcutId`.
fn is_global_shortcut_id_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_global_shortcut_id(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isGlobalShortcutId")]
pub fn is_global_shortcut_id(value: String) -> Result<bool, JsError> {
    is_global_shortcut_id_inner(value).map_err(|e| JsError::new(&e))
}

/// `isCaptureDelaySeconds`.
fn is_capture_delay_seconds_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_capture_delay_seconds(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isCaptureDelaySeconds")]
pub fn is_capture_delay_seconds(value: String) -> Result<bool, JsError> {
    is_capture_delay_seconds_inner(value).map_err(|e| JsError::new(&e))
}

/// `asShortcutPlatform`.
fn as_shortcut_platform_inner(value: String) -> Result<String, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::as_shortcut_platform(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "asShortcutPlatform")]
pub fn as_shortcut_platform(value: String) -> Result<String, JsError> {
    as_shortcut_platform_inner(value).map_err(|e| JsError::new(&e))
}

/// `chordFromKeyboardEvent`.
fn chord_from_keyboard_event_inner(event: String, platform: String) -> Result<String, String> {
    let event = crate::js::from_json(&event)?;
    let out = port::chord_from_keyboard_event(event, platform)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "chordFromKeyboardEvent")]
pub fn chord_from_keyboard_event(event: String, platform: String) -> Result<String, JsError> {
    chord_from_keyboard_event_inner(event, platform).map_err(|e| JsError::new(&e))
}

/// `serializeChord`.
fn serialize_chord_inner(chord: String) -> Result<String, String> {
    let chord = crate::js::from_json(&chord)?;
    let out = port::serialize_chord(chord)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "serializeChord")]
pub fn serialize_chord(chord: String) -> Result<String, JsError> {
    serialize_chord_inner(chord).map_err(|e| JsError::new(&e))
}

/// `parseAccelerator`.
fn parse_accelerator_inner(accelerator: String) -> Result<String, String> {
    let out = port::parse_accelerator(accelerator)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "parseAccelerator")]
pub fn parse_accelerator(accelerator: String) -> Result<String, JsError> {
    parse_accelerator_inner(accelerator).map_err(|e| JsError::new(&e))
}

/// `modifierCount`.
fn modifier_count_inner(chord: String) -> Result<f64, String> {
    let chord = crate::js::from_json(&chord)?;
    let out = port::modifier_count(chord)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "modifierCount")]
pub fn modifier_count(chord: String) -> Result<f64, JsError> {
    modifier_count_inner(chord).map_err(|e| JsError::new(&e))
}

/// `findShortcutConflict`.
fn find_shortcut_conflict_inner(
    chord: String,
    platform: String,
    taken: String,
) -> Result<String, String> {
    let chord = crate::js::from_json(&chord)?;
    let taken = crate::js::from_json(&taken)?;
    let out = port::find_shortcut_conflict(chord, platform, taken)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "findShortcutConflict")]
pub fn find_shortcut_conflict(
    chord: String,
    platform: String,
    taken: String,
) -> Result<String, JsError> {
    find_shortcut_conflict_inner(chord, platform, taken).map_err(|e| JsError::new(&e))
}

/// `describeChord`.
fn describe_chord_inner(chord: String, platform: String) -> Result<String, String> {
    let chord = crate::js::from_json(&chord)?;
    let out = port::describe_chord(chord, platform)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "describeChord")]
pub fn describe_chord(chord: String, platform: String) -> Result<String, JsError> {
    describe_chord_inner(chord, platform).map_err(|e| JsError::new(&e))
}

/// `describeAccelerator`.
fn describe_accelerator_inner(accelerator: String, platform: String) -> Result<String, String> {
    let out = port::describe_accelerator(accelerator, platform)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "describeAccelerator")]
pub fn describe_accelerator(accelerator: String, platform: String) -> Result<String, JsError> {
    describe_accelerator_inner(accelerator, platform).map_err(|e| JsError::new(&e))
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

static S_IS_GLOBAL_SHORTCUT_ID_0: wire::Schema = wire::Schema::Dyn;

/// `isGlobalShortcutId` over the binary wire.
#[wasm_bindgen(js_name = "isGlobalShortcutIdWire")]
pub fn is_global_shortcut_id_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_GLOBAL_SHORTCUT_ID_0)?;
        let out = &port::is_global_shortcut_id(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_IS_CAPTURE_DELAY_SECONDS_0: wire::Schema = wire::Schema::Dyn;

/// `isCaptureDelaySeconds` over the binary wire.
#[wasm_bindgen(js_name = "isCaptureDelaySecondsWire")]
pub fn is_capture_delay_seconds_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_CAPTURE_DELAY_SECONDS_0)?;
        let out = &port::is_capture_delay_seconds(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_AS_SHORTCUT_PLATFORM_0: wire::Schema = wire::Schema::Dyn;

/// `asShortcutPlatform` over the binary wire.
#[wasm_bindgen(js_name = "asShortcutPlatformWire")]
pub fn as_shortcut_platform_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_AS_SHORTCUT_PLATFORM_0)?;
        let out = &port::as_shortcut_platform(value)?;
        w.string16(out);
        Ok(())
    })
}

static S_CHORD_FROM_KEYBOARD_EVENT_0: wire::Schema = wire::Schema::Obj(&[
    ("code", wire::Schema::Str16),
    ("ctrlKey", wire::Schema::Bool),
    ("metaKey", wire::Schema::Bool),
    ("altKey", wire::Schema::Bool),
    ("shiftKey", wire::Schema::Bool),
]);
static S_CHORD_FROM_KEYBOARD_EVENT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]));

/// `chordFromKeyboardEvent` over the binary wire.
#[wasm_bindgen(js_name = "chordFromKeyboardEventWire")]
pub fn chord_from_keyboard_event_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let event: serde_json::Value = wire::read_value(r, &S_CHORD_FROM_KEYBOARD_EVENT_0)?;
        let platform: String = r.string16()?;
        let out = &port::chord_from_keyboard_event(event, platform)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_CHORD_FROM_KEYBOARD_EVENT_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_SERIALIZE_CHORD_0: wire::Schema = wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]);

/// `serializeChord` over the binary wire.
#[wasm_bindgen(js_name = "serializeChordWire")]
pub fn serialize_chord_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let chord: serde_json::Value = wire::read_value(r, &S_SERIALIZE_CHORD_0)?;
        let out = &port::serialize_chord(chord)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_ACCELERATOR_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]));

/// `parseAccelerator` over the binary wire.
#[wasm_bindgen(js_name = "parseAcceleratorWire")]
pub fn parse_accelerator_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let accelerator: String = r.string16()?;
        let out = &port::parse_accelerator(accelerator)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PARSE_ACCELERATOR_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_MODIFIER_COUNT_0: wire::Schema = wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]);

/// `modifierCount` over the binary wire.
#[wasm_bindgen(js_name = "modifierCountWire")]
pub fn modifier_count_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let chord: serde_json::Value = wire::read_value(r, &S_MODIFIER_COUNT_0)?;
        let out = &port::modifier_count(chord)?;
        w.f64(*out);
        Ok(())
    })
}

static S_FIND_SHORTCUT_CONFLICT_0: wire::Schema = wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]);
static S_FIND_SHORTCUT_CONFLICT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("code", wire::Schema::Str16),
    ("message", wire::Schema::Str16),
]));

/// `findShortcutConflict` over the binary wire.
#[wasm_bindgen(js_name = "findShortcutConflictWire")]
pub fn find_shortcut_conflict_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let chord: serde_json::Value = wire::read_value(r, &S_FIND_SHORTCUT_CONFLICT_0)?;
        let platform: String = r.string16()?;
        let taken: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::find_shortcut_conflict(chord, platform, taken)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_FIND_SHORTCUT_CONFLICT_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_DESCRIBE_CHORD_0: wire::Schema = wire::Schema::Obj(&[
    ("commandOrControl", wire::Schema::Bool),
    ("control", wire::Schema::Bool),
    ("alt", wire::Schema::Bool),
    ("shift", wire::Schema::Bool),
    ("super", wire::Schema::Bool),
    ("key", wire::Schema::Str16),
]);

/// `describeChord` over the binary wire.
#[wasm_bindgen(js_name = "describeChordWire")]
pub fn describe_chord_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let chord: serde_json::Value = wire::read_value(r, &S_DESCRIBE_CHORD_0)?;
        let platform: String = r.string16()?;
        let out = &port::describe_chord(chord, platform)?;
        w.string16(out);
        Ok(())
    })
}
