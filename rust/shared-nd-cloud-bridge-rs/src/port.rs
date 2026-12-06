//! The Rust port of `src/shared/nd-cloud-bridge.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::collections::HashSet;

const ND_CLOUD_BRIDGE_VERSION: f64 = 1.0;

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn safe_id(value: Option<&Value>) -> Option<&str> {
    let s = value?.as_str()?;
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return None;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return None;
    }
    if bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
    {
        Some(s)
    } else {
        None
    }
}

fn is_safe_nonneg_int(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&n)
}

fn is_plain_object(value: &Value) -> bool {
    value.is_object()
        && !crate::js::is_undefined(value)
        && crate::js::as_number(value).is_none()
        && crate::js::string_units(value).is_none()
}

/// Port of `isValidNdCloudReadBinding` (`src/shared/nd-cloud-bridge.ts:46`).
pub fn is_valid_nd_cloud_read_binding(value: Value) -> Result<bool, String> {
    if !is_plain_object(&value) {
        return Ok(false);
    }
    let Some(obj) = value.as_object() else {
        return Ok(false);
    };
    if obj.get("schemaVersion").and_then(crate::js::as_number) != Some(ND_CLOUD_BRIDGE_VERSION) {
        return Ok(false);
    }
    if obj.get("enabled") != Some(&Value::Bool(true)) {
        return Ok(false);
    }
    if safe_id(obj.get("tenantId")).is_none()
        || safe_id(obj.get("cloudProjectId")).is_none()
        || safe_id(obj.get("localCompanyId")).is_none()
        || safe_id(obj.get("localProjectId")).is_none()
    {
        return Ok(false);
    }
    let Some(caps) = obj.get("capabilities").and_then(Value::as_array) else {
        return Ok(false);
    };
    Ok(caps.len() == 1 && caps[0].as_str() == Some("kanban.read"))
}

fn ascii_locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    for (ca, cb) in a.chars().zip(b.chars()) {
        let la = ca.to_ascii_lowercase();
        let lb = cb.to_ascii_lowercase();
        if la != lb {
            return la.cmp(&lb);
        }
        if ca != cb {
            // In en-US localeCompare, lowercase sorts before uppercase.
            return cb.cmp(&ca);
        }
    }
    a.len().cmp(&b.len())
}

/// Port of `buildNdCloudKanbanProjection` (`src/shared/nd-cloud-bridge.ts:66`).
pub fn build_nd_cloud_kanban_projection(
    snapshot: Value,
    binding: Value,
    generated_at: f64,
) -> Result<Option<Value>, String> {
    if !is_valid_nd_cloud_read_binding(binding.clone())? || !is_safe_nonneg_int(generated_at) {
        return Ok(None);
    }
    let snap = snapshot.as_object().ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
    })?;
    let projects = snap
        .get("projects")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
        })?;
    let companies = snap
        .get("companies")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'find')".to_string()
        })?;
    let tasks_arr = snap.get("tasks").and_then(Value::as_array).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'filter')".to_string()
    })?;

    let bind_obj = binding
        .as_object()
        .ok_or_else(|| "invalid binding".to_string())?;
    let tenant_id = bind_obj
        .get("tenantId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let cloud_project_id = bind_obj
        .get("cloudProjectId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let local_company_id = bind_obj
        .get("localCompanyId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let local_project_id = bind_obj
        .get("localProjectId")
        .and_then(Value::as_str)
        .unwrap_or("");

    let project = projects.iter().filter_map(Value::as_object).find(|p| {
        p.get("id").and_then(Value::as_str) == Some(local_project_id)
            && p.get("companyId").and_then(Value::as_str) == Some(local_company_id)
    });
    let company = companies
        .iter()
        .filter_map(Value::as_object)
        .find(|c| c.get("id").and_then(Value::as_str) == Some(local_company_id));

    let (Some(proj), Some(comp)) = (project, company) else {
        return Ok(None);
    };
    let proj_id = proj.get("id").and_then(Value::as_str).unwrap_or("");
    let comp_id = comp.get("id").and_then(Value::as_str).unwrap_or("");

    let mut tasks: Vec<Value> = tasks_arr
        .iter()
        .filter_map(Value::as_object)
        .filter(|t| {
            t.get("projectId").and_then(Value::as_str) == Some(proj_id)
                && t.get("companyId").and_then(Value::as_str) == Some(comp_id)
        })
        .map(|t| {
            json!({
                "id": t.get("id").cloned().unwrap_or_else(crate::js::undefined),
                "title": t.get("title").cloned().unwrap_or_else(crate::js::undefined),
                "status": t.get("status").cloned().unwrap_or_else(crate::js::undefined),
                "priority": t.get("priority").cloned().unwrap_or_else(crate::js::undefined),
                "updatedAt": t.get("updatedAt").cloned().unwrap_or_else(crate::js::undefined),
            })
        })
        .collect();

    tasks.sort_by(|a, b| {
        let sa = a.get("id").and_then(Value::as_str).unwrap_or("");
        let sb = b.get("id").and_then(Value::as_str).unwrap_or("");
        ascii_locale_cmp(sa, sb)
    });

    Ok(Some(json!({
        "schema_version": 1,
        "source_system": "nd-dsh",
        "tenant_id": tenant_id,
        "cloud_project_id": cloud_project_id,
        "local_project_id": local_project_id,
        "generated_at": crate::js::number(generated_at),
        "tasks": tasks,
    })))
}

/// Port of `canNdCloudDispatchLocalCommand` (`src/shared/nd-cloud-bridge.ts:104`).
pub fn can_nd_cloud_dispatch_local_command(_value: Value) -> Result<Value, String> {
    Ok(Value::Bool(false))
}

/// Port of `buildNdCloudBoardSubmission` (`src/shared/nd-cloud-bridge.ts:133`).
pub fn build_nd_cloud_board_submission(
    snapshot: Value,
    binding: Value,
    revision: f64,
) -> Result<Option<Value>, String> {
    if !is_valid_nd_cloud_read_binding(binding.clone())?
        || !is_safe_nonneg_int(revision)
        || revision < 1.0
    {
        return Ok(None);
    }
    let Some(projection) = build_nd_cloud_kanban_projection(snapshot, binding.clone(), 0.0)? else {
        return Ok(None);
    };
    let Some(proj_tasks) = projection.get("tasks").and_then(Value::as_array) else {
        return Ok(None);
    };
    if proj_tasks.len() > 500 {
        return Ok(None);
    }

    let mut ids: HashSet<String> = HashSet::new();
    let mut out_tasks: Vec<Value> = Vec::with_capacity(proj_tasks.len());
    for task in proj_tasks {
        let Some(id) = safe_id(task.get("id")) else {
            return Ok(None);
        };
        let Some(title) = task.get("title").and_then(Value::as_str) else {
            return Ok(None);
        };
        if trim_js(title).is_empty() || title.len() > 250 {
            return Ok(None);
        }
        let Some(updated_at) = task.get("updatedAt").and_then(crate::js::as_number) else {
            return Ok(None);
        };
        if !is_safe_nonneg_int(updated_at) || !ids.insert(id.to_string()) {
            return Ok(None);
        }
        out_tasks.push(json!({
            "id": id,
            "title": title,
            "status": task.get("status").cloned().unwrap_or_else(crate::js::undefined),
            "priority": task.get("priority").cloned().unwrap_or_else(crate::js::undefined),
            "updated_at": crate::js::number(updated_at),
        }));
    }

    let bind_obj = binding
        .as_object()
        .ok_or_else(|| "invalid binding".to_string())?;
    Ok(Some(json!({
        "schema_version": 1,
        "source_system": "nd-dsh",
        "tenant_id": bind_obj.get("tenantId").cloned().unwrap_or_else(crate::js::undefined),
        "cloud_project_id": bind_obj.get("cloudProjectId").cloned().unwrap_or_else(crate::js::undefined),
        "local_company_id": bind_obj.get("localCompanyId").cloned().unwrap_or_else(crate::js::undefined),
        "local_project_id": bind_obj.get("localProjectId").cloned().unwrap_or_else(crate::js::undefined),
        "revision": crate::js::number(revision),
        "tasks": out_tasks,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_binding_and_builds_projection_and_submission() {
        let binding = json!({
            "schemaVersion": 1,
            "enabled": true,
            "tenantId": "tenant-1",
            "cloudProjectId": "cloud-1",
            "localCompanyId": "comp-1",
            "localProjectId": "proj-1",
            "capabilities": ["kanban.read"]
        });
        assert!(is_valid_nd_cloud_read_binding(binding.clone()).unwrap());
        let snap = json!({
            "companies": [{ "id": "comp-1" }],
            "projects": [{ "id": "proj-1", "companyId": "comp-1" }],
            "tasks": [
                { "id": "t-2", "companyId": "comp-1", "projectId": "proj-1", "title": "Second", "status": "ready", "priority": "high", "updatedAt": 20 },
                { "id": "t-1", "companyId": "comp-1", "projectId": "proj-1", "title": "First", "status": "backlog", "priority": "low", "updatedAt": 10 }
            ]
        });
        let proj = build_nd_cloud_kanban_projection(snap.clone(), binding.clone(), 1000.0)
            .unwrap()
            .unwrap();
        assert_eq!(proj["tasks"][0]["id"], "t-1");
        let sub = build_nd_cloud_board_submission(snap, binding, 3.0)
            .unwrap()
            .unwrap();
        assert_eq!(sub["revision"], 3);
        assert_eq!(sub["tasks"][0]["updated_at"], 10);
        assert_eq!(
            can_nd_cloud_dispatch_local_command(json!({})).unwrap(),
            json!(false)
        );
    }
}
