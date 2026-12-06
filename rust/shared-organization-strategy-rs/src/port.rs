//! The Rust port of `src/shared/organization-strategy.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::collections::HashMap;

/// Port of `releaseReadinessFrom` (`src/shared/organization-strategy.ts:233`).
pub fn release_readiness_from(
    project_id: String,
    tasks: Vec<Value>,
    control: Value,
) -> Result<Value, String> {
    let evidence_arr = control
        .as_object()
        .and_then(|c| c.get("evidence"))
        .and_then(Value::as_array)
        .ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'Symbol(Symbol.iterator)')"
                .to_string()
        })?;

    let mut latest_evidence: HashMap<String, Option<String>> = HashMap::new();
    for receipt in evidence_arr {
        let Some(rec) = receipt.as_object() else {
            return Err("TypeError: Cannot read properties of null (reading 'taskId')".to_string());
        };
        if let Some(task_id) = rec.get("taskId").and_then(Value::as_str)
            && !latest_evidence.contains_key(task_id)
        {
            let status = rec
                .get("status")
                .and_then(Value::as_str)
                .map(ToString::to_string);
            latest_evidence.insert(task_id.to_string(), status);
        }
    }

    let mut project_tasks: Vec<&serde_json::Map<String, Value>> = Vec::new();
    for task in &tasks {
        let Some(obj) = task.as_object() else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'projectId')".to_string(),
            );
        };
        if obj.get("projectId").and_then(Value::as_str) == Some(project_id.as_str()) {
            project_tasks.push(obj);
        }
    }

    let completed: Vec<&serde_json::Map<String, Value>> = project_tasks
        .iter()
        .copied()
        .filter(|t| t.get("status").and_then(Value::as_str) == Some("completed"))
        .collect();

    let mut verified_tasks = 0usize;
    let mut missing_evidence_tasks = 0usize;
    let mut stale_evidence_tasks = 0usize;
    for task in &completed {
        let tid = task.get("id").and_then(Value::as_str).unwrap_or("");
        match latest_evidence.get(tid) {
            None => missing_evidence_tasks += 1,
            Some(status) => match status.as_deref() {
                Some("verified") => verified_tasks += 1,
                Some("stale" | "failed" | "pending_review") => stale_evidence_tasks += 1,
                _ => {}
            },
        }
    }

    let blocked_tasks = project_tasks
        .iter()
        .filter(|t| t.get("status").and_then(Value::as_str) == Some("blocked"))
        .count();
    let running_tasks = project_tasks
        .iter()
        .filter(|t| {
            matches!(
                t.get("status").and_then(Value::as_str),
                Some("in_progress" | "review")
            )
        })
        .count();

    let mut blockers: Vec<String> = Vec::new();
    if project_tasks.is_empty() {
        blockers.push("Project has no implementation tasks yet.".to_string());
    }
    if completed.len() != project_tasks.len() {
        blockers.push(format!(
            "{} task(s) are not completed.",
            project_tasks.len() - completed.len()
        ));
    }
    if missing_evidence_tasks > 0 {
        blockers.push(format!(
            "{missing_evidence_tasks} completed task(s) have no exact independent-review receipt."
        ));
    }
    if stale_evidence_tasks > 0 {
        blockers.push(format!(
            "{stale_evidence_tasks} completed task(s) have stale, failed, or pending evidence."
        ));
    }

    let state = if blockers.is_empty() {
        "ready"
    } else if blocked_tasks > 0 || stale_evidence_tasks > 0 {
        "blocked"
    } else {
        "not_ready"
    };

    Ok(json!({
        "projectId": project_id,
        "state": state,
        "totalTasks": project_tasks.len(),
        "completedTasks": completed.len(),
        "verifiedTasks": verified_tasks,
        "missingEvidenceTasks": missing_evidence_tasks,
        "staleEvidenceTasks": stale_evidence_tasks,
        "runningTasks": running_tasks,
        "blockedTasks": blocked_tasks,
        "blockers": blockers,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_ready_and_blocked_states() {
        let ready = release_readiness_from(
            "p1".into(),
            vec![json!({ "id": "t1", "projectId": "p1", "status": "completed" })],
            json!({ "evidence": [{ "taskId": "t1", "status": "verified" }] }),
        )
        .unwrap();
        assert_eq!(ready["state"], "ready");

        let empty = release_readiness_from("p1".into(), vec![], json!({ "evidence": [] })).unwrap();
        assert_eq!(empty["state"], "not_ready");
    }
}
