//! JS bindings for `src/main/engines/nd-native/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `nativeExtensionProjectContext`.
#[napi(js_name = "nativeExtensionProjectContext")]
pub fn native_extension_project_context(
    organization: String,
    session_id: String,
    cwd: String,
    worktree: bool,
) -> napi::Result<String> {
    run(move || {
        let organization = crate::js::from_json(&organization)?;
        let out = port::native_extension_project_context(organization, session_id, cwd, worktree)?;
        crate::js::to_json(&out)
    })
}

/// `nativePrivateSelectionEnabled`.
#[napi(js_name = "nativePrivateSelectionEnabled")]
pub fn native_private_selection_enabled(env: String) -> napi::Result<bool> {
    run(move || {
        let env = crate::js::from_json(&env)?;
        let out = port::native_private_selection_enabled(env)?;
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

static S_NATIVE_EXTENSION_PROJECT_CONTEXT_0: wire::Schema = wire::Schema::Obj(&[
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
static S_NATIVE_EXTENSION_PROJECT_CONTEXT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("kind", wire::Schema::Str16),
    ("companyId", wire::Schema::Str16),
    ("projectId", wire::Schema::Str16),
]);

/// `nativeExtensionProjectContext` over the binary wire.
#[napi(js_name = "nativeExtensionProjectContextWire")]
pub fn native_extension_project_context_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let organization: serde_json::Value =
            wire::read_value(r, &S_NATIVE_EXTENSION_PROJECT_CONTEXT_0)?;
        let session_id: String = r.string16()?;
        let cwd: String = r.string16()?;
        let worktree: bool = r.bool()?;
        let out = &port::native_extension_project_context(organization, session_id, cwd, worktree)?;
        wire::write_value(w, out, &S_NATIVE_EXTENSION_PROJECT_CONTEXT_OUT)?;
        Ok(())
    })
}

/// `nativePrivateSelectionEnabled` over the binary wire.
#[napi(js_name = "nativePrivateSelectionEnabledWire")]
pub fn native_private_selection_enabled_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let env: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::native_private_selection_enabled(env)?;
        w.bool(*out);
        Ok(())
    })
}
