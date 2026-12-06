//! The Rust port of `src/main/engines/nd-native/`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::path::{Component, PathBuf};

const ND_NATIVE_ENGINE_ID: &str = "nd-native";
const ND_NATIVE_PRIVATE_SELECTION_ENV: &str = "ND_DSH_NATIVE_PRIVATE_SELECTION";

fn is_js_undefined(value: &Value) -> bool {
    crate::js::is_undefined(value)
}

fn opt_str<'a>(obj: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(|v| v.as_str())
}

fn field_is_undefined(obj: &serde_json::Map<String, Value>, key: &str) -> bool {
    match obj.get(key) {
        None => true,
        Some(v) => is_js_undefined(v),
    }
}

fn normalize_path_buf(path: PathBuf) -> String {
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => match stack.last() {
                Some(Component::Normal(_)) => {
                    stack.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                None | Some(Component::ParentDir) => stack.push(comp),
                Some(Component::CurDir) => {}
            },
            other => stack.push(other),
        }
    }
    let out: PathBuf = stack.into_iter().collect();
    let s = out.to_string_lossy().into_owned();
    if cfg!(windows) { s.to_lowercase() } else { s }
}

fn resolve_normalized(value: &str) -> String {
    let normalized_input = if cfg!(windows) {
        value.replace('/', "\\")
    } else {
        value.to_string()
    };
    let p = PathBuf::from(&normalized_input);
    let joined = if p.is_absolute() {
        p
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if normalized_input.is_empty() {
            cwd
        } else {
            cwd.join(p)
        }
    };
    normalize_path_buf(joined)
}

fn same_root(left: &str, right: &str) -> bool {
    resolve_normalized(left) == resolve_normalized(right)
}

/// Port of `nativeExtensionProjectContext` (`src/main/engines/nd-native/native-extension-context.ts:22`).
pub fn native_extension_project_context(
    organization: Value,
    session_id: String,
    cwd: String,
    worktree: bool,
) -> Result<Value, String> {
    let org = organization.as_object().ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'filter')".to_string()
    })?;
    let runs_arr = org.get("runs").and_then(Value::as_array).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'filter')".to_string()
    })?;

    let mut session_runs: Vec<&serde_json::Map<String, Value>> = runs_arr
        .iter()
        .filter_map(Value::as_object)
        .filter(|run| {
            let sid_matches = opt_str(run, "sessionId") == Some(session_id.as_str());
            let engine_matches = field_is_undefined(run, "engineId")
                || opt_str(run, "engineId") == Some(ND_NATIVE_ENGINE_ID);
            sid_matches && engine_matches
        })
        .collect();

    crate::js::sort(&mut session_runs, |left, right| {
        let l = left
            .get("startedAt")
            .and_then(crate::js::as_number)
            .unwrap_or(f64::NAN);
        let r = right
            .get("startedAt")
            .and_then(crate::js::as_number)
            .unwrap_or(f64::NAN);
        r - l
    });

    let projects_arr = org.get("projects").and_then(Value::as_array);

    if let Some(run) = session_runs.first() {
        if !field_is_undefined(run, "workspaceRoot") {
            let workspace_root = opt_str(run, "workspaceRoot").ok_or_else(|| {
                "TypeError: The \"path\" argument must be of type string".to_string()
            })?;
            if !same_root(workspace_root, &cwd) {
                return Err(
                    "ND Agent extension context does not match the session worktree".to_string(),
                );
            }
        }
        let projects = projects_arr.ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
        })?;
        let run_project_id = run.get("projectId");
        let run_company_id = run.get("companyId");
        let project = projects
            .iter()
            .filter_map(Value::as_object)
            .find(|item| item.get("id") == run_project_id);
        match project {
            Some(proj) if proj.get("companyId") == run_company_id => {
                let company_id = run_company_id.cloned().unwrap_or_else(crate::js::undefined);
                let project_id = run_project_id.cloned().unwrap_or_else(crate::js::undefined);
                return Ok(json!({
                    "kind": "project",
                    "companyId": company_id,
                    "projectId": project_id,
                }));
            }
            _ => {
                return Err(
                    "ND Agent organization run no longer has a valid project context".to_string(),
                );
            }
        }
    }

    if worktree {
        return Err("ND Agent task worktree has no organization run context".to_string());
    }

    let project_id_val = org.get("activeProjectId");
    let project_id_str = project_id_val
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());

    let projects = projects_arr.ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
    })?;
    let project = project_id_val.and_then(|pid| {
        if is_js_undefined(pid) || pid.is_null() {
            None
        } else {
            projects
                .iter()
                .filter_map(Value::as_object)
                .find(|item| item.get("id") == Some(pid))
        }
    });

    match (project_id_str, project) {
        (Some(pid), Some(proj)) => {
            let company_id = proj
                .get("companyId")
                .cloned()
                .unwrap_or_else(crate::js::undefined);
            Ok(json!({
                "kind": "project",
                "companyId": company_id,
                "projectId": pid,
            }))
        }
        _ => Err("ND Agent extension calls require an active project context".to_string()),
    }
}

/// Port of `nativePrivateSelectionEnabled` (`src/main/engines/nd-native/native-selection-gate.ts:8`).
pub fn native_private_selection_enabled(env: Option<Value>) -> Result<bool, String> {
    let Some(env_val) = env else {
        return Err(
            "TypeError: Cannot read properties of null (reading 'ND_DSH_NATIVE_PRIVATE_SELECTION')"
                .to_string(),
        );
    };

    if is_js_undefined(&env_val) {
        return Ok(std::env::var(ND_NATIVE_PRIVATE_SELECTION_ENV)
            .map(|v| v.trim() == "1")
            .unwrap_or(false));
    }

    let Some(map) = env_val.as_object() else {
        // Non-object primitives (0, true, "x", []) yield undefined on property lookup in JS.
        return Ok(false);
    };

    match map.get(ND_NATIVE_PRIVATE_SELECTION_ENV) {
        None | Some(Value::Null) => Ok(false),
        Some(v) if is_js_undefined(v) => Ok(false),
        Some(Value::String(s)) => Ok(s.trim() == "1"),
        Some(_) => Err(
            "TypeError: env.ND_DSH_NATIVE_PRIVATE_SELECTION?.trim is not a function".to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(runs: Value, active_project_id: Option<&str>) -> Value {
        json!({
            "version": 1,
            "activeCompanyId": "company-b",
            "activeProjectId": active_project_id,
            "companies": [],
            "projects": [
                { "id": "project-a", "companyId": "company-a" },
                { "id": "project-b", "companyId": "company-b" }
            ],
            "runs": runs
        })
    }

    #[test]
    fn resolves_newest_matching_run() {
        let state = snapshot(
            json!([
                {
                    "id": "run-old",
                    "companyId": "company-b",
                    "projectId": "project-b",
                    "sessionId": "nd-native-one",
                    "workspaceRoot": "C:/worktrees/old",
                    "startedAt": 5
                },
                {
                    "id": "run-new",
                    "companyId": "company-a",
                    "projectId": "project-a",
                    "sessionId": "nd-native-one",
                    "engineId": "nd-native",
                    "workspaceRoot": "C:/worktrees/project-a/task-1",
                    "startedAt": 20
                }
            ]),
            Some("project-b"),
        );
        let res = native_extension_project_context(
            state,
            "nd-native-one".to_string(),
            "c:\\worktrees\\project-a\\sub\\..\\task-1\\".to_string(),
            true,
        )
        .unwrap();
        assert_eq!(
            res,
            json!({ "kind": "project", "companyId": "company-a", "projectId": "project-a" })
        );
    }

    #[test]
    fn rejects_mismatched_worktree_and_orphans() {
        let state = snapshot(
            json!([{
                "id": "run-a",
                "companyId": "company-a",
                "projectId": "project-a",
                "sessionId": "nd-native-one",
                "engineId": "nd-native",
                "workspaceRoot": "C:/worktrees/project-a/task-1",
                "startedAt": 10
            }]),
            Some("project-b"),
        );
        let err = native_extension_project_context(
            state,
            "nd-native-one".to_string(),
            "C:/worktrees/project-a/task-2".to_string(),
            true,
        )
        .unwrap_err();
        assert!(err.contains("does not match the session worktree"));

        let err2 = native_extension_project_context(
            snapshot(json!([]), Some("project-b")),
            "nd-native-orphan".to_string(),
            "C:/worktrees/old/task-1".to_string(),
            true,
        )
        .unwrap_err();
        assert!(err2.contains("has no organization run context"));
    }

    #[test]
    fn falls_back_to_active_project_for_interactive_chat() {
        let res = native_extension_project_context(
            snapshot(json!([]), Some("project-b")),
            "nd-native-chat".to_string(),
            "C:/projects/b".to_string(),
            false,
        )
        .unwrap();
        assert_eq!(
            res,
            json!({ "kind": "project", "companyId": "company-b", "projectId": "project-b" })
        );
    }

    #[test]
    fn selection_gate_checks_trimmed_one() {
        assert!(!native_private_selection_enabled(Some(json!({}))).unwrap());
        assert!(
            !native_private_selection_enabled(Some(
                json!({ "ND_DSH_NATIVE_PRIVATE_SELECTION": "0" })
            ))
            .unwrap()
        );
        assert!(
            !native_private_selection_enabled(Some(
                json!({ "ND_DSH_NATIVE_PRIVATE_SELECTION": "true" })
            ))
            .unwrap()
        );
        assert!(
            native_private_selection_enabled(Some(
                json!({ "ND_DSH_NATIVE_PRIVATE_SELECTION": " 1 " })
            ))
            .unwrap()
        );
        assert!(native_private_selection_enabled(None).is_err());
    }
}
