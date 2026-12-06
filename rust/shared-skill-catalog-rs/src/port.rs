//! The Rust port of `src/shared/skill-catalog.ts`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashSet;

fn is_js_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn is_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(m) if m.len() == 1 && m.contains_key("$undefined") => false,
        Value::Object(m) if m.len() == 1 => m
            .get("$num")
            .and_then(Value::as_str)
            .is_none_or(|n| n != "NaN" && n != "-0"),
        Value::Object(_) => true,
    }
}

/// Port of `parseSkillCatalog` (`src/shared/skill-catalog.ts:11`).
pub fn parse_skill_catalog(value: Value) -> Result<Vec<Value>, String> {
    let skills = value
        .as_object()
        .and_then(|o| o.get("skills"))
        .and_then(Value::as_array)
        .ok_or_else(|| "skill.list returned no catalog".to_string())?;

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in skills {
        let Some(skill) = entry.as_object() else {
            continue;
        };
        let Some(name) = skill.get("name").and_then(Value::as_str) else {
            continue;
        };
        if name.trim_matches(is_js_ws).is_empty()
            || name.chars().any(is_js_ws)
            || name.starts_with('/')
            || !seen.insert(name.to_string())
        {
            continue;
        }
        let desc = skill
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("");
        let mut item = Map::from_iter([
            ("name".into(), json!(name)),
            ("description".into(), json!(desc)),
        ]);
        for key in ["displayName", "source", "selectionId"] {
            if let Some(Value::String(v)) = skill.get(key) {
                item.insert(key.into(), json!(v));
            }
        }
        if let Some(Value::String(w)) = skill.get("whenToUse")
            && !w.is_empty()
        {
            item.insert("whenToUse".into(), json!(w));
        }
        out.push(Value::Object(item));
    }
    Ok(out)
}

/// Port of `skillSelectionScope` (`src/shared/skill-catalog.ts:27`).
pub fn skill_selection_scope(
    selection: Option<Value>,
    owner: String,
) -> Result<Option<String>, String> {
    let Some(sel) = selection.filter(is_truthy) else {
        return Ok(None);
    };
    if sel
        .as_object()
        .and_then(|o| o.get("owner"))
        .and_then(Value::as_str)
        != Some(owner.as_str())
    {
        return Err("Skill project or session changed. Select the skill again.".to_string());
    }
    Ok(sel.get("scope").and_then(Value::as_str).map(str::to_string))
}

/// Port of `openSkillPicker` (`src/shared/skill-catalog.ts:33`).
pub fn open_skill_picker(prompt: String) -> Result<Value, String> {
    if prompt.starts_with('/') {
        let mut units = 0usize;
        let caret = prompt
            .chars()
            .find_map(|c| {
                if is_js_ws(c) {
                    Some(units)
                } else {
                    units += c.len_utf16();
                    None
                }
            })
            .unwrap_or(units);
        return Ok(json!({ "value": prompt, "caret": caret }));
    }
    let value = if prompt.is_empty() {
        "/".into()
    } else {
        format!("/ {prompt}")
    };
    Ok(json!({ "value": value, "caret": 1 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_scope_and_picker() {
        let cat = parse_skill_catalog(
            json!({ "skills": [{ "name": "a", "description": "d" }, { "name": "/b" }] }),
        )
        .unwrap();
        assert_eq!(cat.len(), 1);
        assert!(parse_skill_catalog(json!(null)).is_err());
        assert_eq!(
            skill_selection_scope(Some(json!({"owner":"o","scope":"s"})), "o".into()).unwrap(),
            Some("s".into())
        );
        assert!(skill_selection_scope(Some(json!({"owner":"x"})), "o".into()).is_err());
        assert_eq!(
            open_skill_picker("hi".into()).unwrap(),
            json!({"value":"/ hi","caret":1})
        );
        assert_eq!(
            open_skill_picker("/fix now".into()).unwrap(),
            json!({"value":"/fix now","caret":4})
        );
    }
}
