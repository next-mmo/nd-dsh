//! The Rust port of `src/shared/session-project-scope.ts`.

#![forbid(unsafe_code)]

use crate::js;
use std::collections::{HashMap, HashSet};

const PERSONAL_PROJECT_ID: &str = "personal";

fn map_get(session_projects: &serde_json::Value, key: &str) -> Result<Option<String>, String> {
    if session_projects.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    if js::is_undefined(session_projects) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    Ok(session_projects
        .as_object()
        .and_then(|m| m.get(key))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string))
}

/// Port of `isSessionInProjectScope` (`src/shared/session-project-scope.ts:19`).
pub fn is_session_in_project_scope(
    session_id: String,
    active_project_id: Option<String>,
    session_projects: serde_json::Value,
) -> Result<bool, String> {
    let Some(active) = active_project_id.filter(|s| !s.is_empty()) else {
        return Ok(true);
    };
    let pid = map_get(&session_projects, &session_id)?;
    if active == PERSONAL_PROJECT_ID {
        return Ok(pid.is_none() || pid.as_deref() == Some(PERSONAL_PROJECT_ID));
    }
    Ok(pid.as_deref() == Some(active.as_str()))
}

fn resolve_project(
    sid: &str,
    by_id: &HashMap<String, usize>,
    items: &[serde_json::Value],
    session_projects: &serde_json::Value,
    resolved: &mut HashMap<String, Option<String>>,
    trail: &mut HashSet<String>,
) -> Result<Option<String>, String> {
    if let Some(cached) = resolved.get(sid) {
        return Ok(cached.clone());
    }
    if let Some(direct) = map_get(session_projects, sid)? {
        resolved.insert(sid.to_string(), Some(direct.clone()));
        return Ok(Some(direct));
    }
    if trail.contains(sid) {
        return Ok(None);
    }
    let parent_id = by_id
        .get(sid)
        .and_then(|&idx| items[idx].as_object())
        .filter(|o| o.get("origin").and_then(serde_json::Value::as_str) == Some("subagent"))
        .and_then(|o| o.get("parentSessionId").and_then(serde_json::Value::as_str))
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let Some(pid) = parent_id else {
        resolved.insert(sid.to_string(), None);
        return Ok(None);
    };
    trail.insert(sid.to_string());
    let inherited = resolve_project(&pid, by_id, items, session_projects, resolved, trail)?;
    trail.remove(sid);
    resolved.insert(sid.to_string(), inherited.clone());
    Ok(inherited)
}

/// Port of `filterSessionsInProjectScope` (`src/shared/session-project-scope.ts:74`).
pub fn filter_sessions_in_project_scope(
    items_val: serde_json::Value,
    active_project_id: Option<String>,
    session_projects: serde_json::Value,
) -> Result<Vec<serde_json::Value>, String> {
    let Some(active) = active_project_id.filter(|s| !s.is_empty()) else {
        return match items_val {
            serde_json::Value::Array(a) => Ok(a),
            serde_json::Value::String(s) => Ok(s
                .chars()
                .map(|c| serde_json::Value::String(c.to_string()))
                .collect()),
            _ => Err("TypeError: items is not iterable".to_string()),
        };
    };
    let serde_json::Value::Array(items) = items_val else {
        return Err("TypeError: items.map is not a function".to_string());
    };
    let mut by_id = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        if item.is_null() || js::is_undefined(item) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'sessionId')".to_string(),
            );
        }
        let sid = item
            .as_object()
            .and_then(|o| o.get("sessionId"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string();
        by_id.insert(sid, idx);
    }
    let mut resolved = HashMap::new();
    let mut trail = HashSet::new();
    for item in &items {
        let sid = item
            .as_object()
            .and_then(|o| o.get("sessionId"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        resolve_project(
            sid,
            &by_id,
            &items,
            &session_projects,
            &mut resolved,
            &mut trail,
        )?;
    }
    Ok(items
        .into_iter()
        .filter(|item| {
            let sid = item
                .as_object()
                .and_then(|o| o.get("sessionId"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let pid = resolved.get(sid).and_then(|v| v.as_deref());
            if active == PERSONAL_PROJECT_ID {
                pid.is_none() || pid == Some(PERSONAL_PROJECT_ID)
            } else {
                pid == Some(active.as_str())
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_with_subagent_inheritance() {
        let items = serde_json::json!([
            {"sessionId": "p1"},
            {"sessionId": "c1", "origin": "subagent", "parentSessionId": "p1"},
            {"sessionId": "other"},
        ]);
        let map = serde_json::json!({"p1": "proj-a"});
        let res = filter_sessions_in_project_scope(items, Some("proj-a".into()), map).unwrap();
        assert_eq!(res.len(), 2);
    }
}
