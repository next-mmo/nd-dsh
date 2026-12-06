//! JS bindings for `src/shared/session-date-group.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `sessionAgeInDays`.
fn session_age_in_days_inner(updated_at: f64, now: f64) -> Result<f64, String> {
    let out = port::session_age_in_days(updated_at, now)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sessionAgeInDays")]
pub fn session_age_in_days(updated_at: f64, now: f64) -> Result<f64, JsError> {
    session_age_in_days_inner(updated_at, now).map_err(|e| JsError::new(&e))
}

/// `sessionDateGroup`.
fn session_date_group_inner(updated_at: f64, now: f64) -> Result<String, String> {
    let out = port::session_date_group(updated_at, now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "sessionDateGroup")]
pub fn session_date_group(updated_at: f64, now: f64) -> Result<String, JsError> {
    session_date_group_inner(updated_at, now).map_err(|e| JsError::new(&e))
}

/// `bucketEntriesByDate`.
fn bucket_entries_by_date_inner(entries: String, now: f64) -> Result<String, String> {
    let entries = crate::js::from_json(&entries)?;
    let out = port::bucket_entries_by_date(entries, now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "bucketEntriesByDate")]
pub fn bucket_entries_by_date(entries: String, now: f64) -> Result<String, JsError> {
    bucket_entries_by_date_inner(entries, now).map_err(|e| JsError::new(&e))
}

/// `groupSessionsByDate`.
fn group_sessions_by_date_inner(
    harness_nodes: String,
    engine_sessions: String,
    now: f64,
) -> Result<String, String> {
    let harness_nodes = crate::js::from_json(&harness_nodes)?;
    let engine_sessions = crate::js::from_json(&engine_sessions)?;
    let out = port::group_sessions_by_date(harness_nodes, engine_sessions, now)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "groupSessionsByDate")]
pub fn group_sessions_by_date(
    harness_nodes: String,
    engine_sessions: String,
    now: f64,
) -> Result<String, JsError> {
    group_sessions_by_date_inner(harness_nodes, engine_sessions, now).map_err(|e| JsError::new(&e))
}

/// `groupSessionsByProject`.
fn group_sessions_by_project_inner(
    projects: String,
    harness_nodes: String,
    harness_sessions: String,
    engine_sessions: String,
    session_projects: String,
    now: f64,
) -> Result<String, String> {
    let projects = crate::js::from_json(&projects)?;
    let harness_nodes = crate::js::from_json(&harness_nodes)?;
    let harness_sessions = crate::js::from_json(&harness_sessions)?;
    let engine_sessions = crate::js::from_json(&engine_sessions)?;
    let session_projects = crate::js::from_json(&session_projects)?;
    let out = port::group_sessions_by_project(
        projects,
        harness_nodes,
        harness_sessions,
        engine_sessions,
        session_projects,
        now,
    )?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "groupSessionsByProject")]
pub fn group_sessions_by_project(
    projects: String,
    harness_nodes: String,
    harness_sessions: String,
    engine_sessions: String,
    session_projects: String,
    now: f64,
) -> Result<String, JsError> {
    group_sessions_by_project_inner(
        projects,
        harness_nodes,
        harness_sessions,
        engine_sessions,
        session_projects,
        now,
    )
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

static S_SESSION_DATE_GROUP_OUT: wire::Schema = wire::Schema::Dyn;

/// `sessionDateGroup` over the binary wire.
#[wasm_bindgen(js_name = "sessionDateGroupWire")]
pub fn session_date_group_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let updated_at: f64 = r.f64()?;
        let now: f64 = r.f64()?;
        let out = &port::session_date_group(updated_at, now)?;
        wire::write_value(w, out, &S_SESSION_DATE_GROUP_OUT)?;
        Ok(())
    })
}

static S_BUCKET_ENTRIES_BY_DATE_0: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_BUCKET_ENTRIES_BY_DATE_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("group", wire::Schema::Dyn),
    ("entries", wire::Schema::List(&wire::Schema::Dyn)),
]));

/// `bucketEntriesByDate` over the binary wire.
#[wasm_bindgen(js_name = "bucketEntriesByDateWire")]
pub fn bucket_entries_by_date_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let entries: Value = wire::read_value(r, &S_BUCKET_ENTRIES_BY_DATE_0)?;
        let now: f64 = r.f64()?;
        let out = &port::bucket_entries_by_date(entries, now)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUCKET_ENTRIES_BY_DATE_OUT.inner())?;
        }
        Ok(())
    })
}

static S_GROUP_SESSIONS_BY_DATE_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "session",
        wire::Schema::Obj(&[
            ("sessionId", wire::Schema::Str16),
            ("updatedAt", wire::Schema::Num),
            ("running", wire::Schema::Bool),
            ("blank", wire::Schema::Bool),
            ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentPreset", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
            (
                "projections",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("asOfSeq", wire::Schema::Num),
                    ("values", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "children",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("session", wire::Schema::Dyn),
            ("children", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
]));
static S_GROUP_SESSIONS_BY_DATE_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("sessionId", wire::Schema::Str16),
    ("engineId", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("createdAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
    ("running", wire::Schema::Bool),
    ("hidden", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("browserTabId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
]));
static S_GROUP_SESSIONS_BY_DATE_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("group", wire::Schema::Dyn),
    ("entries", wire::Schema::List(&wire::Schema::Dyn)),
]));

/// `groupSessionsByDate` over the binary wire.
#[wasm_bindgen(js_name = "groupSessionsByDateWire")]
pub fn group_sessions_by_date_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let harness_nodes: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_DATE_0.inner()))?;
        let engine_sessions: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_DATE_1.inner()))?;
        let now: f64 = r.f64()?;
        let out = &port::group_sessions_by_date(harness_nodes, engine_sessions, now)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_GROUP_SESSIONS_BY_DATE_OUT.inner())?;
        }
        Ok(())
    })
}

static S_GROUP_SESSIONS_BY_PROJECT_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("active", wire::Schema::Bool),
]));
static S_GROUP_SESSIONS_BY_PROJECT_1: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "session",
        wire::Schema::Obj(&[
            ("sessionId", wire::Schema::Str16),
            ("updatedAt", wire::Schema::Num),
            ("running", wire::Schema::Bool),
            ("blank", wire::Schema::Bool),
            ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentPreset", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
            (
                "projections",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("asOfSeq", wire::Schema::Num),
                    ("values", wire::Schema::Dyn),
                ])),
            ),
        ]),
    ),
    (
        "children",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("session", wire::Schema::Dyn),
            ("children", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
]));
static S_GROUP_SESSIONS_BY_PROJECT_2: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("sessionId", wire::Schema::Str16),
    ("updatedAt", wire::Schema::Num),
    ("running", wire::Schema::Bool),
    ("blank", wire::Schema::Bool),
    ("parentSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("origin", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("agentPreset", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
    (
        "projections",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("asOfSeq", wire::Schema::Num),
            ("values", wire::Schema::Map16(&wire::Schema::Dyn)),
        ])),
    ),
]));
static S_GROUP_SESSIONS_BY_PROJECT_3: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("sessionId", wire::Schema::Str16),
    ("engineId", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("createdAt", wire::Schema::Num),
    ("updatedAt", wire::Schema::Num),
    ("running", wire::Schema::Bool),
    ("hidden", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("browserTabId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("archived", wire::Schema::OptJs(&wire::Schema::Bool)),
]));
static S_GROUP_SESSIONS_BY_PROJECT_4: wire::Schema = wire::Schema::Dyn;
static S_GROUP_SESSIONS_BY_PROJECT_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("entries", wire::Schema::List(&wire::Schema::Dyn)),
    (
        "groups",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("group", wire::Schema::Dyn),
            ("entries", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
]));

/// `groupSessionsByProject` over the binary wire.
#[wasm_bindgen(js_name = "groupSessionsByProjectWire")]
pub fn group_sessions_by_project_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let projects: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_PROJECT_0.inner()))?;
        let harness_nodes: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_PROJECT_1.inner()))?;
        let harness_sessions: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_PROJECT_2.inner()))?;
        let engine_sessions: Vec<Value> =
            r.list(|r| wire::read_value(r, S_GROUP_SESSIONS_BY_PROJECT_3.inner()))?;
        let session_projects: Value = wire::read_value(r, &S_GROUP_SESSIONS_BY_PROJECT_4)?;
        let now: f64 = r.f64()?;
        let out = &port::group_sessions_by_project(
            projects,
            harness_nodes,
            harness_sessions,
            engine_sessions,
            session_projects,
            now,
        )?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_GROUP_SESSIONS_BY_PROJECT_OUT.inner())?;
        }
        Ok(())
    })
}
