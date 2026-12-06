//! JS bindings for `src/main/organization/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `classifyRuntimeApproval`.
#[napi(js_name = "classifyRuntimeApproval")]
pub fn classify_runtime_approval(
    tool_name: Option<String>,
    reason: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let out = port::classify_runtime_approval(tool_name, reason)?;
        Ok(out)
    })
}

/// `nextCronAt`.
#[napi(js_name = "nextCronAt")]
pub fn next_cron_at(
    expression: String,
    timezone: Option<String>,
    from_ms: f64,
) -> napi::Result<f64> {
    run(move || {
        let out = port::next_cron_at(expression, timezone, from_ms)?;
        Ok(out)
    })
}

/// `validateCron`.
#[napi(js_name = "validateCron")]
pub fn validate_cron(expression: String, timezone: Option<String>) -> napi::Result<()> {
    run(move || {
        port::validate_cron(expression, timezone)?;
        Ok(())
    })
}

/// `reviewAssistState`.
#[napi(js_name = "reviewAssistState")]
pub fn review_assist_state(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::review_assist_state(input)?;
        crate::js::to_json(&out)
    })
}

/// `answerConfidence`.
#[napi(js_name = "answerConfidence")]
pub fn answer_confidence(answer: String) -> napi::Result<f64> {
    run(move || {
        let answer = crate::js::from_json(&answer)?;
        let out = port::answer_confidence(answer)?;
        Ok(out)
    })
}

/// `formatDecisionSupportForReviewer`.
#[napi(js_name = "formatDecisionSupportForReviewer")]
pub fn format_decision_support_for_reviewer(receipt: String) -> napi::Result<String> {
    run(move || {
        let receipt = crate::js::from_json(&receipt)?;
        let out = port::format_decision_support_for_reviewer(receipt)?;
        Ok(out)
    })
}

/// `formatDecisionSupportReceipt`.
#[napi(js_name = "formatDecisionSupportReceipt")]
pub fn format_decision_support_receipt(receipt: String) -> napi::Result<String> {
    run(move || {
        let receipt = crate::js::from_json(&receipt)?;
        let out = port::format_decision_support_receipt(receipt)?;
        Ok(out)
    })
}

/// `defaultPolicies`.
#[napi(js_name = "defaultPolicies")]
pub fn default_policies(company_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::default_policies(company_id)?;
        crate::js::to_json(&out)
    })
}

/// `defaultWorkflow`.
#[napi(js_name = "defaultWorkflow")]
pub fn default_workflow(company_id: String) -> napi::Result<String> {
    run(move || {
        let out = port::default_workflow(company_id)?;
        crate::js::to_json(&out)
    })
}

/// `isRetryableExecutionFailure`.
#[napi(js_name = "isRetryableExecutionFailure")]
pub fn is_retryable_execution_failure(message: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_retryable_execution_failure(message)?;
        Ok(out)
    })
}

/// `stallTimeoutMs`.
#[napi(js_name = "stallTimeoutMs")]
pub fn stall_timeout_ms(environment: String) -> napi::Result<f64> {
    run(move || {
        let environment = crate::js::from_json(&environment)?;
        let out = port::stall_timeout_ms(environment)?;
        Ok(out)
    })
}

/// `retryBackoffMs`.
#[napi(js_name = "retryBackoffMs")]
pub fn retry_backoff_ms(attempt: f64) -> napi::Result<f64> {
    run(move || {
        let out = port::retry_backoff_ms(attempt)?;
        Ok(out)
    })
}

/// `normalizeProjectPlan`.
#[napi(js_name = "normalizeProjectPlan")]
pub fn normalize_project_plan(raw: String, options: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let options = crate::js::from_json(&options)?;
        let out = port::normalize_project_plan(raw, options)?;
        crate::js::to_json(&out)
    })
}

/// `classifyTaskHeuristic`.
#[napi(js_name = "classifyTaskHeuristic")]
pub fn classify_task_heuristic(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::classify_task_heuristic(text)?;
        Ok(out)
    })
}

/// `formatVerificationEvidence`.
#[napi(js_name = "formatVerificationEvidence")]
pub fn format_verification_evidence(evidence: String) -> napi::Result<String> {
    run(move || {
        let evidence = crate::js::from_json(&evidence)?;
        let out = port::format_verification_evidence(evidence)?;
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

static S_REVIEW_ASSIST_STATE_0: wire::Schema = wire::Schema::Obj(&[
    ("company", wire::Schema::Str16),
    ("project", wire::Schema::Str16),
    (
        "task",
        wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("title", wire::Schema::Str16),
            ("description", wire::Schema::Str16),
            (
                "acceptanceCriteria",
                wire::Schema::List(&wire::Schema::Str16),
            ),
            (
                "workScopes",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("resultSummary", wire::Schema::OptJs(&wire::Schema::Str16)),
        ]),
    ),
]);
static S_REVIEW_ASSIST_STATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `reviewAssistState` over the binary wire.
#[napi(js_name = "reviewAssistStateWire")]
pub fn review_assist_state_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_REVIEW_ASSIST_STATE_0)?;
        let out = &port::review_assist_state(input)?;
        wire::write_value(w, out, &S_REVIEW_ASSIST_STATE_OUT)?;
        Ok(())
    })
}

static S_ANSWER_CONFIDENCE_0: wire::Schema = wire::Schema::Dyn;

/// `answerConfidence` over the binary wire.
#[napi(js_name = "answerConfidenceWire")]
pub fn answer_confidence_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let answer: serde_json::Value = wire::read_value(r, &S_ANSWER_CONFIDENCE_0)?;
        let out = &port::answer_confidence(answer)?;
        w.f64(*out);
        Ok(())
    })
}

static S_FORMAT_DECISION_SUPPORT_FOR_REVIEWER_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("purpose", wire::Schema::Str16),
        ("mode", wire::Schema::Str16),
        ("threshold", wire::Schema::Num),
        (
            "attempts",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("provider", wire::Schema::Str16),
                ("ok", wire::Schema::Bool),
                ("result", wire::Schema::Dyn),
                ("error", wire::Schema::OptJs(&wire::Schema::Str16)),
            ])),
        ),
        (
            "selectedProvider",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        ("escalated", wire::Schema::Bool),
        ("createdAt", wire::Schema::Num),
        ("kernelError", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));

/// `formatDecisionSupportForReviewer` over the binary wire.
#[napi(js_name = "formatDecisionSupportForReviewerWire")]
pub fn format_decision_support_for_reviewer_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let receipt: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_FORMAT_DECISION_SUPPORT_FOR_REVIEWER_0.inner()))?;
        let out = &port::format_decision_support_for_reviewer(receipt)?;
        w.string16(out);
        Ok(())
    })
}

static S_FORMAT_DECISION_SUPPORT_RECEIPT_0: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::Obj(&[
        ("purpose", wire::Schema::Str16),
        ("mode", wire::Schema::Str16),
        ("threshold", wire::Schema::Num),
        (
            "attempts",
            wire::Schema::List(&wire::Schema::Obj(&[
                ("provider", wire::Schema::Str16),
                ("ok", wire::Schema::Bool),
                ("result", wire::Schema::Dyn),
                ("error", wire::Schema::OptJs(&wire::Schema::Str16)),
            ])),
        ),
        (
            "selectedProvider",
            wire::Schema::OptJs(&wire::Schema::Str16),
        ),
        ("escalated", wire::Schema::Bool),
        ("createdAt", wire::Schema::Num),
        ("kernelError", wire::Schema::OptJs(&wire::Schema::Str16)),
    ]));

/// `formatDecisionSupportReceipt` over the binary wire.
#[napi(js_name = "formatDecisionSupportReceiptWire")]
pub fn format_decision_support_receipt_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let receipt: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_FORMAT_DECISION_SUPPORT_RECEIPT_0.inner()))?;
        let out = &port::format_decision_support_receipt(receipt)?;
        w.string16(out);
        Ok(())
    })
}

static S_DEFAULT_POLICIES_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("companyId", wire::Schema::Str16),
    ("action", wire::Schema::Str16),
    ("effect", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
]));

/// `defaultPolicies` over the binary wire.
#[napi(js_name = "defaultPoliciesWire")]
pub fn default_policies_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let company_id: String = r.string16()?;
        let out = &port::default_policies(company_id)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_DEFAULT_POLICIES_OUT.inner())?;
        }
        Ok(())
    })
}

static S_DEFAULT_WORKFLOW_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("scope", wire::Schema::Str16),
    ("companyId", wire::Schema::Str16),
    ("projectId", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "steps",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("kind", wire::Schema::Str16),
            ("requiredRole", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
]);

/// `defaultWorkflow` over the binary wire.
#[napi(js_name = "defaultWorkflowWire")]
pub fn default_workflow_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let company_id: String = r.string16()?;
        let out = &port::default_workflow(company_id)?;
        wire::write_value(w, out, &S_DEFAULT_WORKFLOW_OUT)?;
        Ok(())
    })
}

/// `stallTimeoutMs` over the binary wire.
#[napi(js_name = "stallTimeoutMsWire")]
pub fn stall_timeout_ms_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let environment: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::stall_timeout_ms(environment)?;
        w.f64(*out);
        Ok(())
    })
}

static S_NORMALIZE_PROJECT_PLAN_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_PROJECT_PLAN_1: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[(
    "recoverRepeatedLists",
    wire::Schema::OptJs(&wire::Schema::Bool),
)]));
static S_NORMALIZE_PROJECT_PLAN_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "plan",
        wire::Schema::Obj(&[
            (
                "goal",
                wire::Schema::Obj(&[
                    ("title", wire::Schema::Str16),
                    ("description", wire::Schema::Str16),
                ]),
            ),
            (
                "milestones",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("title", wire::Schema::Dyn),
                    ("description", wire::Schema::Dyn),
                    ("tasks", wire::Schema::Dyn),
                ])),
            ),
            (
                "memory",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
                    ("title", wire::Schema::Dyn),
                    ("content", wire::Schema::Dyn),
                    ("tags", wire::Schema::Dyn),
                ]))),
            ),
        ]),
    ),
    ("adjustments", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `normalizeProjectPlan` over the binary wire.
#[napi(js_name = "normalizeProjectPlanWire")]
pub fn normalize_project_plan_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let raw: serde_json::Value = wire::read_value(r, &S_NORMALIZE_PROJECT_PLAN_0)?;
        let options: Option<serde_json::Value> =
            r.opt_js(|r| wire::read_value(r, S_NORMALIZE_PROJECT_PLAN_1.inner()))?;
        let out = &port::normalize_project_plan(raw, options)?;
        wire::write_value(w, out, &S_NORMALIZE_PROJECT_PLAN_OUT)?;
        Ok(())
    })
}

static S_FORMAT_VERIFICATION_EVIDENCE_0: wire::Schema = wire::Schema::Obj(&[
    ("status", wire::Schema::Str16),
    ("command", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("cwd", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("startedAt", wire::Schema::Num),
    ("completedAt", wire::Schema::Num),
    ("durationMs", wire::Schema::Num),
    ("exitCode", wire::Schema::OptJs(&wire::Schema::Num)),
    ("stdout", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("stderr", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("reason", wire::Schema::OptJs(&wire::Schema::Str16)),
    (
        "artifacts",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Obj(&[
            ("path", wire::Schema::Str16),
            ("kind", wire::Schema::Str16),
            ("size", wire::Schema::Num),
            ("sha256", wire::Schema::Str16),
        ]))),
    ),
]);

/// `formatVerificationEvidence` over the binary wire.
#[napi(js_name = "formatVerificationEvidenceWire")]
pub fn format_verification_evidence_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let evidence: serde_json::Value = wire::read_value(r, &S_FORMAT_VERIFICATION_EVIDENCE_0)?;
        let out = &port::format_verification_evidence(evidence)?;
        w.string16(out);
        Ok(())
    })
}
