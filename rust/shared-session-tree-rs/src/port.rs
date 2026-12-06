//! The Rust port of `src/shared/session-tree.ts`.

#![forbid(unsafe_code)]

use crate::js;
use std::collections::{HashMap, HashSet};

fn subagent_parent(session: &serde_json::Value) -> Option<String> {
    let o = session.as_object()?;
    if o.get("origin").and_then(serde_json::Value::as_str) == Some("subagent") {
        o.get("parentSessionId")
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    } else {
        None
    }
}

fn session_id_key(v: &serde_json::Value) -> Option<String> {
    v.as_object()
        .and_then(|o| o.get("sessionId"))
        .and_then(|val| {
            if js::is_undefined(val) {
                None
            } else {
                Some(val.to_string())
            }
        })
}

fn has_parent_cycle(
    child_key: &Option<String>,
    parent_key: &str,
    by_id: &HashMap<Option<String>, usize>,
    sessions: &[serde_json::Value],
) -> bool {
    let mut seen: HashSet<Option<String>> = HashSet::new();
    seen.insert(child_key.clone());
    let mut cursor = Some(parent_key.to_string());
    while let Some(pid) = cursor {
        let key = Some(serde_json::Value::String(pid).to_string());
        if !seen.insert(key.clone()) {
            return true;
        }
        cursor = by_id
            .get(&key)
            .and_then(|&idx| subagent_parent(&sessions[idx]));
    }
    false
}

fn materialize(
    idx: usize,
    sessions: &[serde_json::Value],
    children_of: &[Vec<usize>],
) -> serde_json::Value {
    let children: Vec<serde_json::Value> = children_of[idx]
        .iter()
        .map(|&c| materialize(c, sessions, children_of))
        .collect();
    serde_json::json!({ "session": sessions[idx], "children": children })
}

/// Port of `buildSessionTree` (`src/shared/session-tree.ts:18`).
pub fn build_session_tree(sessions: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let items: Vec<serde_json::Value> = match sessions {
        serde_json::Value::Array(a) => a,
        serde_json::Value::String(s) => s
            .chars()
            .map(|c| serde_json::Value::String(c.to_string()))
            .collect(),
        _ => return Err("TypeError: sessions is not iterable".to_string()),
    };
    let mut by_id: HashMap<Option<String>, usize> = HashMap::new();
    for (idx, session) in items.iter().enumerate() {
        if session.is_null() || js::is_undefined(session) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'sessionId')".to_string(),
            );
        }
        by_id.entry(session_id_key(session)).or_insert(idx);
    }
    let mut children_of: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    let mut roots = Vec::new();
    for session in &items {
        let key = session_id_key(session);
        let node_idx = by_id[&key];
        let parent_idx = subagent_parent(session)
            .and_then(|pid| {
                let pkey = Some(serde_json::Value::String(pid.clone()).to_string());
                by_id.get(&pkey).copied().map(|pidx| (pid, pidx))
            })
            .filter(|(pid, pidx)| {
                *pidx != node_idx && !has_parent_cycle(&key, pid, &by_id, &items)
            });
        if let Some((_, pidx)) = parent_idx {
            children_of[pidx].push(node_idx);
        } else {
            roots.push(node_idx);
        }
    }
    Ok(roots
        .into_iter()
        .map(|r| materialize(r, &items, &children_of))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_subagents_and_breaks_cycles() {
        let tree = build_session_tree(serde_json::json!([
            {"sessionId": "root"},
            {"sessionId": "sub", "origin": "subagent", "parentSessionId": "root"},
            {"sessionId": "cycA", "origin": "subagent", "parentSessionId": "cycB"},
            {"sessionId": "cycB", "origin": "subagent", "parentSessionId": "cycA"},
        ]))
        .unwrap();
        assert_eq!(tree.len(), 3);
        assert_eq!(tree[0]["children"][0]["session"]["sessionId"], "sub");
    }
}
