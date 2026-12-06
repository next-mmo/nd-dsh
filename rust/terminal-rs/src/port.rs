//! The Rust port of `src/main/terminal/`.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::collections::HashSet;

fn is_undefined_marker(v: &Value) -> bool {
    matches!(v, Value::Object(map) if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)))
}

fn is_js_truthy(v: &Value) -> bool {
    if is_undefined_marker(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn value_key(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(val) if is_undefined_marker(val) => "undefined".to_string(),
        Some(val) => serde_json::to_string(val).unwrap_or_else(|_| "null".to_string()),
    }
}

fn parse_terminal_set(terminal_ids: &Value) -> Option<HashSet<String>> {
    let Value::Object(map) = terminal_ids else {
        return None;
    };
    if map.len() != 1 {
        return None;
    }
    let Value::Array(items) = map.get("$set")? else {
        return None;
    };
    Some(items.iter().map(|v| value_key(Some(v))).collect())
}

fn walk_layout(
    node: &Value,
    depth: usize,
    terminal_set: Option<&HashSet<String>>,
    panes: &mut HashSet<String>,
    visible: &mut HashSet<String>,
) -> Result<(), String> {
    if depth > 24 {
        return Err("Terminal layout is too deeply nested".to_string());
    }
    if matches!(node, Value::Null) || is_undefined_marker(node) {
        return Err(
            "TypeError: Cannot read properties of null/undefined (reading 'type')".to_string(),
        );
    }
    let node_type = match node {
        Value::Object(map) => map.get("type"),
        _ => None,
    };
    if node_type.and_then(Value::as_str) == Some("leaf") {
        let Some(set) = terminal_set else {
            return Err("TypeError: terminalIds.has is not a function".to_string());
        };
        let (terminal_id, pane_id) = match node {
            Value::Object(map) => (map.get("terminalId"), map.get("paneId")),
            _ => (None, None),
        };
        let term_key = value_key(terminal_id);
        let pane_key = value_key(pane_id);
        if !set.contains(&term_key) {
            return Err("Terminal layout references another session".to_string());
        }
        if panes.contains(&pane_key) {
            return Err("Duplicate terminal pane".to_string());
        }
        if visible.contains(&term_key) {
            return Err("A terminal cannot appear in more than one pane".to_string());
        }
        panes.insert(pane_key);
        visible.insert(term_key);
        return Ok(());
    }

    if let Value::Object(map) = node
        && let Some(ratio) = map.get("ratio")
        && !is_undefined_marker(ratio)
    {
        let valid = ratio
            .as_f64()
            .is_some_and(|r| r.is_finite() && (0.1..=0.9).contains(&r));
        if !valid {
            return Err("Invalid terminal split ratio".to_string());
        }
    }

    let (first, second) = match node {
        Value::Object(map) => (map.get("first"), map.get("second")),
        _ => (None, None),
    };
    static UNDEFINED: Value = Value::Null;
    walk_layout(
        first.unwrap_or(&UNDEFINED),
        depth + 1,
        terminal_set,
        panes,
        visible,
    )?;
    walk_layout(
        second.unwrap_or(&UNDEFINED),
        depth + 1,
        terminal_set,
        panes,
        visible,
    )
}

/// Port of `validateLayout` (`src/main/terminal/terminal-manager.ts:577`).
pub fn validate_layout(
    layout: Option<serde_json::Value>,
    terminal_ids: serde_json::Value,
) -> Result<(), String> {
    let Some(root) = layout else {
        return Ok(());
    };
    if !is_js_truthy(&root) {
        return Ok(());
    }
    let terminal_set = parse_terminal_set(&terminal_ids);
    let mut panes = HashSet::new();
    let mut visible = HashSet::new();
    walk_layout(&root, 0, terminal_set.as_ref(), &mut panes, &mut visible)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_valid_null_leaf_and_split_layouts() {
        assert_eq!(validate_layout(None, json!({ "$set": ["t1"] })), Ok(()));
        assert_eq!(
            validate_layout(
                Some(json!({ "type": "leaf", "paneId": "p1", "terminalId": "t1" })),
                json!({ "$set": ["t1"] }),
            ),
            Ok(())
        );
        assert_eq!(
            validate_layout(
                Some(json!({
                    "type": "split",
                    "direction": "horizontal",
                    "ratio": 0.5,
                    "first": { "type": "leaf", "paneId": "p1", "terminalId": "t1" },
                    "second": { "type": "leaf", "paneId": "p2", "terminalId": "t2" }
                })),
                json!({ "$set": ["t1", "t2"] }),
            ),
            Ok(())
        );
    }

    #[test]
    fn rejects_invalid_panes_ratios_and_deep_nesting() {
        let ids = json!({ "$set": ["t1", "t2"] });
        assert_eq!(
            validate_layout(
                Some(json!({ "type": "leaf", "paneId": "p1", "terminalId": "other" })),
                ids.clone(),
            ),
            Err("Terminal layout references another session".to_string())
        );
        assert_eq!(
            validate_layout(
                Some(json!({
                    "type": "split",
                    "ratio": 0.5,
                    "first": { "type": "leaf", "paneId": "p1", "terminalId": "t1" },
                    "second": { "type": "leaf", "paneId": "p1", "terminalId": "t2" }
                })),
                ids.clone(),
            ),
            Err("Duplicate terminal pane".to_string())
        );
        assert_eq!(
            validate_layout(
                Some(json!({
                    "type": "split",
                    "ratio": 0.5,
                    "first": { "type": "leaf", "paneId": "p1", "terminalId": "t1" },
                    "second": { "type": "leaf", "paneId": "p2", "terminalId": "t1" }
                })),
                ids.clone(),
            ),
            Err("A terminal cannot appear in more than one pane".to_string())
        );
        assert_eq!(
            validate_layout(
                Some(json!({
                    "type": "split",
                    "ratio": 0.95,
                    "first": { "type": "leaf", "paneId": "p1", "terminalId": "t1" },
                    "second": { "type": "leaf", "paneId": "p2", "terminalId": "t2" }
                })),
                ids.clone(),
            ),
            Err("Invalid terminal split ratio".to_string())
        );
        let mut deep = json!({ "type": "leaf", "paneId": "p1", "terminalId": "t1" });
        for _ in 0..25 {
            deep = json!({ "type": "split", "ratio": 0.5, "first": deep, "second": { "type": "leaf", "paneId": "p2", "terminalId": "t2" } });
        }
        assert_eq!(
            validate_layout(Some(deep), ids),
            Err("Terminal layout is too deeply nested".to_string())
        );
    }
}
