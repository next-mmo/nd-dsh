//! JS bindings for `src/shared/organization-delivery.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `taskInDeliveryScope`.
fn task_in_delivery_scope_inner(task: String, project: String) -> Result<bool, String> {
    let task = crate::js::from_json(&task)?;
    let project = crate::js::from_json(&project)?;
    let out = port::task_in_delivery_scope(task, project)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "taskInDeliveryScope")]
pub fn task_in_delivery_scope(task: String, project: String) -> Result<bool, JsError> {
    task_in_delivery_scope_inner(task, project).map_err(|e| JsError::new(&e))
}

/// `compareDeliveryTasks`.
fn compare_delivery_tasks_inner(a: String, b: String) -> Result<f64, String> {
    let a = crate::js::from_json(&a)?;
    let b = crate::js::from_json(&b)?;
    let out = port::compare_delivery_tasks(a, b)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "compareDeliveryTasks")]
pub fn compare_delivery_tasks(a: String, b: String) -> Result<f64, JsError> {
    compare_delivery_tasks_inner(a, b).map_err(|e| JsError::new(&e))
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

static S_TASK_IN_DELIVERY_SCOPE_0: wire::Schema = wire::Schema::Obj(&[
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
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("taskId", wire::Schema::Str16),
            ("timestamp", wire::Schema::Num),
            (
                "fromAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "toAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "changedBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("reason", wire::Schema::Str16),
        ]))),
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
]);
static S_TASK_IN_DELIVERY_SCOPE_1: wire::Schema = wire::Schema::Obj(&[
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
]);

/// `taskInDeliveryScope` over the binary wire.
#[wasm_bindgen(js_name = "taskInDeliveryScopeWire")]
pub fn task_in_delivery_scope_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let task: serde_json::Value = wire::read_value(r, &S_TASK_IN_DELIVERY_SCOPE_0)?;
        let project: serde_json::Value = wire::read_value(r, &S_TASK_IN_DELIVERY_SCOPE_1)?;
        let out = &port::task_in_delivery_scope(task, project)?;
        w.bool(*out);
        Ok(())
    })
}

static S_COMPARE_DELIVERY_TASKS_0: wire::Schema = wire::Schema::Obj(&[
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
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("taskId", wire::Schema::Str16),
            ("timestamp", wire::Schema::Num),
            (
                "fromAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "toAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "changedBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("reason", wire::Schema::Str16),
        ]))),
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
]);
static S_COMPARE_DELIVERY_TASKS_1: wire::Schema = wire::Schema::Obj(&[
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
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("taskId", wire::Schema::Str16),
            ("timestamp", wire::Schema::Num),
            (
                "fromAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "toAssignee",
                wire::Schema::OptJs(&wire::Schema::Obj(&[
                    ("kind", wire::Schema::Dyn),
                    ("id", wire::Schema::Str16),
                ])),
            ),
            (
                "changedBy",
                wire::Schema::Obj(&[("kind", wire::Schema::Dyn), ("id", wire::Schema::Dyn)]),
            ),
            ("reason", wire::Schema::Str16),
        ]))),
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
]);

/// `compareDeliveryTasks` over the binary wire.
#[wasm_bindgen(js_name = "compareDeliveryTasksWire")]
pub fn compare_delivery_tasks_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let a: serde_json::Value = wire::read_value(r, &S_COMPARE_DELIVERY_TASKS_0)?;
        let b: serde_json::Value = wire::read_value(r, &S_COMPARE_DELIVERY_TASKS_1)?;
        let out = &port::compare_delivery_tasks(a, b)?;
        w.f64(*out);
        Ok(())
    })
}
