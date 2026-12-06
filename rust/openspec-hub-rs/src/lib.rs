//! JS bindings for `src/main/extensions/openspec-hub/`: generated from the signatures in `port.rs` by rust-anything.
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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `extractBlocks`.
#[napi(js_name = "extractBlocks")]
pub fn extract_blocks(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::extract_blocks(text)?;
        crate::js::to_json(&out)
    })
}

/// `parseActionPayload`.
#[napi(js_name = "parseActionPayload")]
pub fn parse_action_payload(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::parse_action_payload(raw)?;
        crate::js::to_json(&out)
    })
}

/// `loadConfig`.
#[napi(js_name = "loadConfig")]
pub fn load_config(config_path: String) -> napi::Result<String> {
    run(move || {
        let out = port::load_config(config_path)?;
        crate::js::to_json(&out)
    })
}

/// `findProject`.
#[napi(js_name = "findProject")]
pub fn find_project(config: String, id: String) -> napi::Result<String> {
    run(move || {
        let config = crate::js::from_json(&config)?;
        let out = port::find_project(config, id)?;
        crate::js::to_json(&out)
    })
}

/// `buildHubConfig`.
#[napi(js_name = "buildHubConfig")]
pub fn build_hub_config(
    workspaces: String,
    extra_roots: String,
    registered: String,
) -> napi::Result<String> {
    run(move || {
        let workspaces = crate::js::from_json(&workspaces)?;
        let registered = crate::js::from_json(&registered)?;
        let out = port::build_hub_config(workspaces, extra_roots, registered)?;
        crate::js::to_json(&out)
    })
}

/// `deriveStage`.
#[napi(js_name = "deriveStage")]
pub fn derive_stage(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::derive_stage(input)?;
        Ok(out)
    })
}

/// `parseTasks`.
#[napi(js_name = "parseTasks")]
pub fn parse_tasks(markdown: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_tasks(markdown)?;
        crate::js::to_json(&out)
    })
}

/// `parseChecklist`.
#[napi(js_name = "parseChecklist")]
pub fn parse_checklist(markdown: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_checklist(markdown)?;
        crate::js::to_json(&out)
    })
}

/// `parseDeltaMarkdown`.
#[napi(js_name = "parseDeltaMarkdown")]
pub fn parse_delta_markdown(spec: String, markdown: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_delta_markdown(spec, markdown)?;
        crate::js::to_json(&out)
    })
}

/// `collectDocs`.
#[napi(js_name = "collectDocs")]
pub fn collect_docs(root: String) -> napi::Result<String> {
    run(move || {
        let out = port::collect_docs(root)?;
        crate::js::to_json(&out)
    })
}

/// `docRelPath`.
#[napi(js_name = "docRelPath")]
pub fn doc_rel_path(doc_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::doc_rel_path(doc_id)?;
        Ok(out)
    })
}

/// `buildChangeDetail`.
#[napi(js_name = "buildChangeDetail")]
pub async fn build_change_detail(project: String, summary: String) -> napi::Result<String> {
    run_async(async move {
        let project = crate::js::from_json(&project)?;
        let summary = crate::js::from_json(&summary)?;
        let out = port::build_change_detail(project, summary).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `readProjectFile`.
#[napi(js_name = "readProjectFile")]
pub fn read_project_file(root: String, rel: String) -> napi::Result<String> {
    run(move || {
        let out = port::read_project_file(root, rel)?;
        Ok(out)
    })
}

/// `projectFileExists`.
#[napi(js_name = "projectFileExists")]
pub fn project_file_exists(root: String, rel: String) -> napi::Result<bool> {
    run(move || {
        let out = port::project_file_exists(root, rel)?;
        Ok(out)
    })
}

/// `walkProjectDir`.
#[napi(js_name = "walkProjectDir")]
pub fn walk_project_dir(root: String, rel_dir: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::walk_project_dir(root, rel_dir)?;
        Ok(out)
    })
}

/// `listSubdirs`.
#[napi(js_name = "listSubdirs")]
pub fn list_subdirs(root: String, rel_dir: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::list_subdirs(root, rel_dir)?;
        Ok(out)
    })
}

/// `validateTicketInput`.
#[napi(js_name = "validateTicketInput")]
pub fn validate_ticket_input(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::validate_ticket_input(input)?;
        crate::js::to_json(&out)
    })
}

/// `clip`.
#[napi(js_name = "clip")]
pub fn clip(text: String, max: f64) -> napi::Result<String> {
    run(move || {
        let out = port::clip(text, max)?;
        crate::js::to_json(&out)
    })
}

/// `lineDiff`.
#[napi(js_name = "lineDiff")]
pub fn line_diff(before: String, after: String) -> napi::Result<String> {
    run(move || {
        let out = port::line_diff(before, after)?;
        crate::js::to_json(&out)
    })
}

/// `replaceSection`.
#[napi(js_name = "replaceSection")]
pub fn replace_section(markdown: String, section: String, body: String) -> napi::Result<String> {
    run(move || {
        let out = port::replace_section(markdown, section, body)?;
        Ok(out)
    })
}

/// `flipCheckbox`.
#[napi(js_name = "flipCheckbox")]
pub fn flip_checkbox(line: String, done: bool) -> napi::Result<String> {
    run(move || {
        let out = port::flip_checkbox(line, done)?;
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

static S_EXTRACT_BLOCKS_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "blocks",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("type", wire::Schema::Str16),
            ("body", wire::Schema::Str16),
        ])),
    ),
    ("cleanText", wire::Schema::Str16),
]);

/// `extractBlocks` over the binary wire.
#[napi(js_name = "extractBlocksWire")]
pub fn extract_blocks_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let out = &port::extract_blocks(text)?;
        wire::write_value(w, out, &S_EXTRACT_BLOCKS_OUT)?;
        Ok(())
    })
}

static S_PARSE_ACTION_PAYLOAD_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_ACTION_PAYLOAD_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseActionPayload` over the binary wire.
#[napi(js_name = "parseActionPayloadWire")]
pub fn parse_action_payload_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let raw: Value = wire::read_value(r, &S_PARSE_ACTION_PAYLOAD_0)?;
        let out = &port::parse_action_payload(raw)?;
        wire::write_value(w, out, &S_PARSE_ACTION_PAYLOAD_OUT)?;
        Ok(())
    })
}

static S_LOAD_CONFIG_OUT: wire::Schema = wire::Schema::Obj(&[(
    "projects",
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("path", wire::Schema::Str16),
        ("store", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("watch", wire::Schema::OptJs(&wire::Schema::Bool)),
    ])),
)]);

/// `loadConfig` over the binary wire.
#[napi(js_name = "loadConfigWire")]
pub fn load_config_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let config_path: String = r.string16()?;
        let out = &port::load_config(config_path)?;
        wire::write_value(w, out, &S_LOAD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_FIND_PROJECT_0: wire::Schema = wire::Schema::Obj(&[(
    "projects",
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("path", wire::Schema::Str16),
        ("store", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("watch", wire::Schema::OptJs(&wire::Schema::Bool)),
    ])),
)]);
static S_FIND_PROJECT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("path", wire::Schema::Str16),
    ("store", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("watch", wire::Schema::OptJs(&wire::Schema::Bool)),
]);

/// `findProject` over the binary wire.
#[napi(js_name = "findProjectWire")]
pub fn find_project_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let config: Value = wire::read_value(r, &S_FIND_PROJECT_0)?;
        let id: String = r.string16()?;
        let out = &port::find_project(config, id)?;
        wire::write_value(w, out, &S_FIND_PROJECT_OUT)?;
        Ok(())
    })
}

static S_BUILD_HUB_CONFIG_0: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("root", wire::Schema::Str16),
    ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
]));
static S_BUILD_HUB_CONFIG_2: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
        ("path", wire::Schema::Str16),
        ("name", wire::Schema::OptJs(&wire::Schema::Str16)),
    ])));
static S_BUILD_HUB_CONFIG_OUT: wire::Schema = wire::Schema::Obj(&[(
    "projects",
    wire::Schema::List(&wire::Schema::Obj(&[
        ("id", wire::Schema::Str16),
        ("name", wire::Schema::Str16),
        ("path", wire::Schema::Str16),
        ("store", wire::Schema::OptJs(&wire::Schema::Str16)),
        ("watch", wire::Schema::OptJs(&wire::Schema::Bool)),
    ])),
)]);

/// `buildHubConfig` over the binary wire.
#[napi(js_name = "buildHubConfigWire")]
pub fn build_hub_config_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let workspaces: Value = wire::read_value(r, &S_BUILD_HUB_CONFIG_0)?;
        let extra_roots: String = r.string16()?;
        let registered: Value = wire::read_value(r, &S_BUILD_HUB_CONFIG_2)?;
        let out = &port::build_hub_config(workspaces, extra_roots, registered)?;
        wire::write_value(w, out, &S_BUILD_HUB_CONFIG_OUT)?;
        Ok(())
    })
}

static S_DERIVE_STAGE_0: wire::Schema = wire::Schema::Obj(&[
    ("archived", wire::Schema::Bool),
    ("artifactsDone", wire::Schema::Num),
    ("artifactTotal", wire::Schema::Num),
    ("completedTasks", wire::Schema::Num),
    ("totalTasks", wire::Schema::Num),
]);

/// `deriveStage` over the binary wire.
#[napi(js_name = "deriveStageWire")]
pub fn derive_stage_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: Value = wire::read_value(r, &S_DERIVE_STAGE_0)?;
        let out = &port::derive_stage(input)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_TASKS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("done", wire::Schema::Bool),
    ("section", wire::Schema::Str16),
]));

/// `parseTasks` over the binary wire.
#[napi(js_name = "parseTasksWire")]
pub fn parse_tasks_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let markdown: String = r.string16()?;
        let out = &port::parse_tasks(markdown)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_TASKS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_PARSE_CHECKLIST_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("done", wire::Schema::Bool),
    ("section", wire::Schema::Str16),
]));

/// `parseChecklist` over the binary wire.
#[napi(js_name = "parseChecklistWire")]
pub fn parse_checklist_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let markdown: String = r.string16()?;
        let out = &port::parse_checklist(markdown)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_CHECKLIST_OUT.inner())?;
        }
        Ok(())
    })
}

static S_PARSE_DELTA_MARKDOWN_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("spec", wire::Schema::Str16),
    ("operation", wire::Schema::Str16),
    (
        "requirements",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("name", wire::Schema::Str16),
            ("text", wire::Schema::Str16),
            ("scenarios", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
]));

/// `parseDeltaMarkdown` over the binary wire.
#[napi(js_name = "parseDeltaMarkdownWire")]
pub fn parse_delta_markdown_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let spec: String = r.string16()?;
        let markdown: String = r.string16()?;
        let out = &port::parse_delta_markdown(spec, markdown)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_DELTA_MARKDOWN_OUT.inner())?;
        }
        Ok(())
    })
}

static S_COLLECT_DOCS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("kind", wire::Schema::Str16),
    ("relPath", wire::Schema::Str16),
]));

/// `collectDocs` over the binary wire.
#[napi(js_name = "collectDocsWire")]
pub fn collect_docs_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let root: String = r.string16()?;
        let out = &port::collect_docs(root)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_COLLECT_DOCS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_VALIDATE_TICKET_INPUT_0: wire::Schema = wire::Schema::Obj(&[
    ("title", wire::Schema::Str16),
    ("description", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("status", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("priority", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("linkedChangeId", wire::Schema::OptJs(&wire::Schema::Str16)),
]);
static S_VALIDATE_TICKET_INPUT_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateTicketInput` over the binary wire.
#[napi(js_name = "validateTicketInputWire")]
pub fn validate_ticket_input_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: Value = wire::read_value(r, &S_VALIDATE_TICKET_INPUT_0)?;
        let out = &port::validate_ticket_input(input)?;
        wire::write_value(w, out, &S_VALIDATE_TICKET_INPUT_OUT)?;
        Ok(())
    })
}

static S_CLIP_OUT: wire::Schema = wire::Schema::Str16;

/// `clip` over the binary wire.
#[napi(js_name = "clipWire")]
pub fn clip_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let max: f64 = r.f64()?;
        let out = &port::clip(text, max)?;
        wire::write_value(w, out, &S_CLIP_OUT)?;
        Ok(())
    })
}

static S_LINE_DIFF_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("type", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
]));

/// `lineDiff` over the binary wire.
#[napi(js_name = "lineDiffWire")]
pub fn line_diff_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let before: String = r.string16()?;
        let after: String = r.string16()?;
        let out = &port::line_diff(before, after)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_LINE_DIFF_OUT.inner())?;
        }
        Ok(())
    })
}
