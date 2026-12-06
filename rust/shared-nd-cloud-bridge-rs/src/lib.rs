//! JS bindings for `src/shared/nd-cloud-bridge.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `isValidNdCloudReadBinding`.
fn is_valid_nd_cloud_read_binding_inner(value: String) -> Result<bool, String> {
    let value = crate::js::from_json(&value)?;
    let out = port::is_valid_nd_cloud_read_binding(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "isValidNdCloudReadBinding")]
pub fn is_valid_nd_cloud_read_binding(value: String) -> Result<bool, JsError> {
    is_valid_nd_cloud_read_binding_inner(value).map_err(|e| JsError::new(&e))
}

/// `buildNdCloudKanbanProjection`.
fn build_nd_cloud_kanban_projection_inner(
    snapshot: String,
    binding: String,
    generated_at: f64,
) -> Result<String, String> {
    let snapshot = crate::js::from_json(&snapshot)?;
    let binding = crate::js::from_json(&binding)?;
    let out = port::build_nd_cloud_kanban_projection(snapshot, binding, generated_at)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildNdCloudKanbanProjection")]
pub fn build_nd_cloud_kanban_projection(
    snapshot: String,
    binding: String,
    generated_at: f64,
) -> Result<String, JsError> {
    build_nd_cloud_kanban_projection_inner(snapshot, binding, generated_at)
        .map_err(|e| JsError::new(&e))
}

/// `canNdCloudDispatchLocalCommand`.
fn can_nd_cloud_dispatch_local_command_inner(_value: String) -> Result<String, String> {
    let _value = crate::js::from_json(&_value)?;
    let out = port::can_nd_cloud_dispatch_local_command(_value)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "canNdCloudDispatchLocalCommand")]
pub fn can_nd_cloud_dispatch_local_command(_value: String) -> Result<String, JsError> {
    can_nd_cloud_dispatch_local_command_inner(_value).map_err(|e| JsError::new(&e))
}

/// `buildNdCloudBoardSubmission`.
fn build_nd_cloud_board_submission_inner(
    snapshot: String,
    binding: String,
    revision: f64,
) -> Result<String, String> {
    let snapshot = crate::js::from_json(&snapshot)?;
    let binding = crate::js::from_json(&binding)?;
    let out = port::build_nd_cloud_board_submission(snapshot, binding, revision)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "buildNdCloudBoardSubmission")]
pub fn build_nd_cloud_board_submission(
    snapshot: String,
    binding: String,
    revision: f64,
) -> Result<String, JsError> {
    build_nd_cloud_board_submission_inner(snapshot, binding, revision).map_err(|e| JsError::new(&e))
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

static S_IS_VALID_ND_CLOUD_READ_BINDING_0: wire::Schema = wire::Schema::Dyn;

/// `isValidNdCloudReadBinding` over the binary wire.
#[wasm_bindgen(js_name = "isValidNdCloudReadBindingWire")]
pub fn is_valid_nd_cloud_read_binding_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_VALID_ND_CLOUD_READ_BINDING_0)?;
        let out = &port::is_valid_nd_cloud_read_binding(value)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_BUILD_ND_CLOUD_KANBAN_PROJECTION_0: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("activeCompanyId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("activeProjectId", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "companies",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("mission", wire::Schema::Str16),
            ("autonomyLevel", wire::Schema::Num),
            ("subagentMode", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "projects",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("objective", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("workspacePath", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("repoUrls", wire::Schema::List(&wire::Schema::Str16)),
            ("teamIds", wire::Schema::List(&wire::Schema::Str16)),
            ("progress", wire::Schema::Num),
            (
                "deliveryMilestoneId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("startCommand", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("testCommand", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("targetPort", wire::Schema::OptJs(&wire::Schema::Num)),
            ("targetUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("healthCheckPath", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "roles",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("responsibility", wire::Schema::Str16),
            ("systemPrompt", wire::Schema::Str16),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
            ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("modelId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "teams",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("purpose", wire::Schema::Str16),
            ("roleIds", wire::Schema::List(&wire::Schema::Str16)),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
        ])),
    ),
    (
        "agents",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("roleId", wire::Schema::Str16),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
            ("currentTaskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("lastSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("modelId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "engineModels",
                wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn)),
            ),
        ])),
    ),
    (
        "skills",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("scope", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("instructions", wire::Schema::Str16),
            ("companyId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("roleId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "workflows",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("scope", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "goals",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("progress", wire::Schema::Num),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
    (
        "milestones",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("goalId", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("order", wire::Schema::Num),
        ])),
    ),
    (
        "tasks",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("goalId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("milestoneId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("queueOrder", wire::Schema::OptJs(&wire::Schema::Num)),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            (
                "acceptanceCriteria",
                wire::Schema::List(&wire::Schema::Str16),
            ),
            ("priority", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("dependsOn", wire::Schema::List(&wire::Schema::Str16)),
            ("assigneeKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("assignedAgentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "assignedMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "collaboratorIds",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "accountableMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("reviewerKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("reviewerAgentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "reviewerMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "handoffs",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            (
                "workScopes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("evidenceKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "artifactPaths",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "executionSessionId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("reviewSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("resultSummary", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "humanSubmission",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Str16),
                    ("memberId", wire::Schema::Str16),
                    (
                        "checkpointCommit",
                        wire::Schema::OptJs(&wire::Schema::Str16),
                    ),
                ])),
            ),
            ("reviewSummary", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "integrationState",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "integrationSummary",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("integratedHead", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "sourceScheduleId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("sourceTriggerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "sourceActivityId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "requestedSkillIds",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("blockedReason", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "memory",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("title", wire::Schema::Str16),
            ("content", wire::Schema::Str16),
            ("tags", wire::Schema::List(&wire::Schema::Str16)),
            ("source", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "policies",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
            ("effect", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
        ])),
    ),
    (
        "activity",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
    (
        "runs",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("goalId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("sessionId", wire::Schema::Str16),
            ("engineId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceRoot", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceBranch", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("baselineCommit", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "checkpointCommit",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "verification",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("status", wire::Schema::Dyn),
                    ("command", wire::Schema::Dyn),
                    ("cwd", wire::Schema::Dyn),
                    ("checkpointCommit", wire::Schema::Dyn),
                    ("exitCode", wire::Schema::Dyn),
                    ("reason", wire::Schema::Dyn),
                    ("completedAt", wire::Schema::Dyn),
                ])),
            ),
            ("runtimePermitId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("output", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("error", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("startedAt", wire::Schema::Num),
            ("completedAt", wire::Schema::OptJs(&wire::Schema::Num)),
        ])),
    ),
    (
        "members",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("displayName", wire::Schema::Str16),
            ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("accessRole", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "capabilities",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            (
                "projectGrants",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "messages",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("kind", wire::Schema::Str16),
            ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("replyToId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "author",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("body", wire::Schema::Str16),
            ("mentionActorIds", wire::Schema::List(&wire::Schema::Str16)),
            ("runId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "decisions",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("title", wire::Schema::Str16),
            ("summary", wire::Schema::Str16),
            ("rationale", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            (
                "createdBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            (
                "supersedesDecisionId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "approvalRequests",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("targetKind", wire::Schema::Str16),
            ("targetId", wire::Schema::Str16),
            ("targetRevision", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "requestedBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("requiredApproverKind", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("resolvedAt", wire::Schema::OptJs(&wire::Schema::Num)),
        ]))),
    ),
    (
        "approvalVerdicts",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("requestId", wire::Schema::Str16),
            (
                "actor",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("verdict", wire::Schema::Str16),
            ("comment", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
        ]))),
    ),
    (
        "coordination",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("runId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::Str16),
            ("summary", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
]);
static S_BUILD_ND_CLOUD_KANBAN_PROJECTION_1: wire::Schema = wire::Schema::Dyn;
static S_BUILD_ND_CLOUD_KANBAN_PROJECTION_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("schema_version", wire::Schema::Num),
        ("source_system", wire::Schema::Str16),
        ("tenant_id", wire::Schema::Str16),
        ("cloud_project_id", wire::Schema::Str16),
        ("local_project_id", wire::Schema::Str16),
        ("generated_at", wire::Schema::Num),
        (
            "tasks",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("id", wire::Schema::Str16),
                ("title", wire::Schema::Str16),
                ("status", wire::Schema::Dyn),
                ("priority", wire::Schema::Dyn),
                ("updatedAt", wire::Schema::Num),
            ])),
        ),
    ]));

/// `buildNdCloudKanbanProjection` over the binary wire.
#[wasm_bindgen(js_name = "buildNdCloudKanbanProjectionWire")]
pub fn build_nd_cloud_kanban_projection_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value =
            wire::read_value(r, &S_BUILD_ND_CLOUD_KANBAN_PROJECTION_0)?;
        let binding: serde_json::Value =
            wire::read_value(r, &S_BUILD_ND_CLOUD_KANBAN_PROJECTION_1)?;
        let generated_at: f64 = r.f64()?;
        let out = &port::build_nd_cloud_kanban_projection(snapshot, binding, generated_at)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_BUILD_ND_CLOUD_KANBAN_PROJECTION_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_CAN_ND_CLOUD_DISPATCH_LOCAL_COMMAND_0: wire::Schema = wire::Schema::Dyn;
static S_CAN_ND_CLOUD_DISPATCH_LOCAL_COMMAND_OUT: wire::Schema = wire::Schema::Bool;

/// `canNdCloudDispatchLocalCommand` over the binary wire.
#[wasm_bindgen(js_name = "canNdCloudDispatchLocalCommandWire")]
pub fn can_nd_cloud_dispatch_local_command_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let _value: serde_json::Value =
            wire::read_value(r, &S_CAN_ND_CLOUD_DISPATCH_LOCAL_COMMAND_0)?;
        let out = &port::can_nd_cloud_dispatch_local_command(_value)?;
        wire::write_value(w, out, &S_CAN_ND_CLOUD_DISPATCH_LOCAL_COMMAND_OUT)?;
        Ok(())
    })
}

static S_BUILD_ND_CLOUD_BOARD_SUBMISSION_0: wire::Schema = wire::Schema::Obj(&[
    ("version", wire::Schema::Num),
    ("activeCompanyId", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("activeProjectId", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "companies",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("mission", wire::Schema::Str16),
            ("autonomyLevel", wire::Schema::Num),
            ("subagentMode", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "projects",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("objective", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("workspacePath", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("repoUrls", wire::Schema::List(&wire::Schema::Str16)),
            ("teamIds", wire::Schema::List(&wire::Schema::Str16)),
            ("progress", wire::Schema::Num),
            (
                "deliveryMilestoneId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("startCommand", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("testCommand", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("targetPort", wire::Schema::OptJs(&wire::Schema::Num)),
            ("targetUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("healthCheckPath", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "roles",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("responsibility", wire::Schema::Str16),
            ("systemPrompt", wire::Schema::Str16),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
            ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("modelId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "teams",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("purpose", wire::Schema::Str16),
            ("roleIds", wire::Schema::List(&wire::Schema::Str16)),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
        ])),
    ),
    (
        "agents",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("roleId", wire::Schema::Str16),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("skillIds", wire::Schema::List(&wire::Schema::Str16)),
            ("currentTaskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("lastSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("providerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("modelId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "engineModels",
                wire::Schema::OptJs(&wire::Schema::Map16(&wire::Schema::Dyn)),
            ),
        ])),
    ),
    (
        "skills",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("scope", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("instructions", wire::Schema::Str16),
            ("companyId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("roleId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "workflows",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("scope", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
        ])),
    ),
    (
        "goals",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("progress", wire::Schema::Num),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
    (
        "milestones",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("goalId", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("order", wire::Schema::Num),
        ])),
    ),
    (
        "tasks",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("goalId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("milestoneId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("queueOrder", wire::Schema::OptJs(&wire::Schema::Num)),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            (
                "acceptanceCriteria",
                wire::Schema::List(&wire::Schema::Str16),
            ),
            ("priority", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("dependsOn", wire::Schema::List(&wire::Schema::Str16)),
            ("assigneeKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("assignedAgentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "assignedMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "collaboratorIds",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "accountableMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("reviewerKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("reviewerAgentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "reviewerMemberId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "handoffs",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            (
                "workScopes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("evidenceKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "artifactPaths",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            (
                "executionSessionId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("reviewSessionId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("resultSummary", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "humanSubmission",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("id", wire::Schema::Str16),
                    ("memberId", wire::Schema::Str16),
                    (
                        "checkpointCommit",
                        wire::Schema::OptJs(&wire::Schema::Str16),
                    ),
                ])),
            ),
            ("reviewSummary", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "integrationState",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "integrationSummary",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("integratedHead", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "sourceScheduleId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("sourceTriggerId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "sourceActivityId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "requestedSkillIds",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("blockedReason", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "memory",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("title", wire::Schema::Str16),
            ("content", wire::Schema::Str16),
            ("tags", wire::Schema::List(&wire::Schema::Str16)),
            ("source", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ])),
    ),
    (
        "policies",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("action", wire::Schema::Str16),
            ("effect", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
        ])),
    ),
    (
        "activity",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("type", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
    (
        "runs",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("goalId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("sessionId", wire::Schema::Str16),
            ("engineId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceKind", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceRoot", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("workspaceBranch", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("baselineCommit", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "checkpointCommit",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            (
                "verification",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("status", wire::Schema::Dyn),
                    ("command", wire::Schema::Dyn),
                    ("cwd", wire::Schema::Dyn),
                    ("checkpointCommit", wire::Schema::Dyn),
                    ("exitCode", wire::Schema::Dyn),
                    ("reason", wire::Schema::Dyn),
                    ("completedAt", wire::Schema::Dyn),
                ])),
            ),
            ("runtimePermitId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("output", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("error", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("startedAt", wire::Schema::Num),
            ("completedAt", wire::Schema::OptJs(&wire::Schema::Num)),
        ])),
    ),
    (
        "members",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("displayName", wire::Schema::Str16),
            ("title", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("status", wire::Schema::Str16),
            ("accessRole", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "capabilities",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            (
                "projectGrants",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Dyn)),
            ),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "messages",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("kind", wire::Schema::Str16),
            ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("replyToId", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "author",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("body", wire::Schema::Str16),
            ("mentionActorIds", wire::Schema::List(&wire::Schema::Str16)),
            ("runId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "decisions",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("title", wire::Schema::Str16),
            ("summary", wire::Schema::Str16),
            ("rationale", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            (
                "createdBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            (
                "supersedesDecisionId",
                wire::Schema::OptJs(&wire::Schema::Str16),
            ),
            ("createdAt", wire::Schema::Num),
            ("updatedAt", wire::Schema::Num),
        ]))),
    ),
    (
        "approvalRequests",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("targetKind", wire::Schema::Str16),
            ("targetId", wire::Schema::Str16),
            ("targetRevision", wire::Schema::OptJs(&wire::Schema::Str16)),
            (
                "requestedBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("requiredApproverKind", wire::Schema::Str16),
            ("status", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
            ("resolvedAt", wire::Schema::OptJs(&wire::Schema::Num)),
        ]))),
    ),
    (
        "approvalVerdicts",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("requestId", wire::Schema::Str16),
            (
                "actor",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("verdict", wire::Schema::Str16),
            ("comment", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("createdAt", wire::Schema::Num),
        ]))),
    ),
    (
        "coordination",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("companyId", wire::Schema::Str16),
            ("projectId", wire::Schema::Str16),
            ("teamId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("taskId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("runId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("agentId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("kind", wire::Schema::Str16),
            ("summary", wire::Schema::Str16),
            ("createdAt", wire::Schema::Num),
        ])),
    ),
]);
static S_BUILD_ND_CLOUD_BOARD_SUBMISSION_1: wire::Schema = wire::Schema::Dyn;
static S_BUILD_ND_CLOUD_BOARD_SUBMISSION_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("schema_version", wire::Schema::Num),
        ("source_system", wire::Schema::Str16),
        ("tenant_id", wire::Schema::Str16),
        ("cloud_project_id", wire::Schema::Str16),
        ("local_company_id", wire::Schema::Str16),
        ("local_project_id", wire::Schema::Str16),
        ("revision", wire::Schema::Num),
        (
            "tasks",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("id", wire::Schema::Str16),
                ("title", wire::Schema::Str16),
                ("status", wire::Schema::Dyn),
                ("priority", wire::Schema::Dyn),
                ("updated_at", wire::Schema::Num),
            ])),
        ),
    ]));

/// `buildNdCloudBoardSubmission` over the binary wire.
#[wasm_bindgen(js_name = "buildNdCloudBoardSubmissionWire")]
pub fn build_nd_cloud_board_submission_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let snapshot: serde_json::Value =
            wire::read_value(r, &S_BUILD_ND_CLOUD_BOARD_SUBMISSION_0)?;
        let binding: serde_json::Value = wire::read_value(r, &S_BUILD_ND_CLOUD_BOARD_SUBMISSION_1)?;
        let revision: f64 = r.f64()?;
        let out = &port::build_nd_cloud_board_submission(snapshot, binding, revision)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_BUILD_ND_CLOUD_BOARD_SUBMISSION_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}
