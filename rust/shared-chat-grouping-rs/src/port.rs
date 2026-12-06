//! The Rust port of `src/shared/chat-grouping.ts`.

#![forbid(unsafe_code)]

use crate::js;

const SKILL_NAMES: &[&str] = &["skill_load", "skill_run", "load_skill"];
const FS_WRITE_NAMES: &[&str] = &[
    "fs_edit",
    "fs_write",
    "fs_write_text",
    "fs_create",
    "fs_apply_patch",
    "fs_str_replace",
    "apply_patch",
    "file change",
];
const FS_READ_NAMES: &[&str] = &["fs_read", "fs_read_text", "fs_cat", "read_file"];
const CMD_NAMES: &[&str] = &[
    "bash",
    "shell",
    "shell_command",
    "run_command",
    "execute_command",
    "command execution",
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn contains_any_ci(haystack: &str, needles: &[&str]) -> bool {
    let lower = haystack.to_ascii_lowercase();
    needles.iter().any(|n| lower.contains(n))
}

fn sub_group_of(name: &str) -> &'static str {
    if name.starts_with("browser.") || name == "nd_browser_call" {
        "browser"
    } else if SKILL_NAMES.contains(&name) {
        "skill"
    } else if FS_WRITE_NAMES.contains(&name) {
        "file"
    } else if FS_READ_NAMES.contains(&name) {
        "read"
    } else if CMD_NAMES.contains(&name)
        || contains_any_ci(name, &["command", "shell", "terminal", "exec", "bash"])
    {
        "command"
    } else if contains_any_ci(name, &["grep", "glob", "search", "explore", "find"]) {
        "search"
    } else {
        "tool"
    }
}

fn group_label(icon: &str, n: usize) -> String {
    let s = if n == 1 { "" } else { "s" };
    match icon {
        "skill" => format!("Loaded {n} skill{s}"),
        "file" => format!("Edited {n} file{s}"),
        "read" => format!("Read {n} file{s}"),
        "browser" => format!("{n} browser action{s}"),
        "command" => format!("Ran {n} command{s}"),
        "search" => format!("Searched {n} file{s}"),
        _ => format!("Used {n} tool{s}"),
    }
}

/// Port of `groupEntries` (`src/shared/chat-grouping.ts:32`).
pub fn group_entries(entries_val: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    if entries_val.is_null() || js::is_undefined(&entries_val) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".to_string());
    }
    let entries: Vec<serde_json::Value> = match entries_val {
        serde_json::Value::Array(a) => a,
        serde_json::Value::String(s) => s
            .chars()
            .map(|c| serde_json::Value::String(c.to_string()))
            .collect(),
        _ => return Ok(Vec::new()),
    };
    let mut groups = Vec::new();
    let mut i = 0;
    while i < entries.len() {
        let entry = &entries[i];
        let eo = entry.as_object();
        let kind = eo
            .and_then(|o| o.get("kind"))
            .and_then(serde_json::Value::as_str);
        if kind == Some("reasoning") {
            let key = eo
                .and_then(|o| o.get("id"))
                .cloned()
                .unwrap_or_else(js::undefined);
            let mut texts = vec![
                eo.and_then(|o| o.get("text"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            ];
            i += 1;
            while i < entries.len()
                && entries[i].get("kind").and_then(serde_json::Value::as_str) == Some("reasoning")
            {
                texts.push(
                    entries[i]
                        .get("text")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                );
                i += 1;
            }
            groups.push(serde_json::json!({ "kind": "reasoning-group", "key": key, "text": texts.join("\n") }));
            continue;
        }
        if kind == Some("context") {
            let key = eo
                .and_then(|o| o.get("id"))
                .cloned()
                .unwrap_or_else(js::undefined);
            let mut blocks = Vec::new();
            while i < entries.len()
                && entries[i].get("kind").and_then(serde_json::Value::as_str) == Some("context")
            {
                blocks.push(serde_json::json!({
                    "source": entries[i].get("source").cloned().unwrap_or_else(js::undefined),
                    "text": entries[i].get("text").cloned().unwrap_or_else(js::undefined),
                }));
                i += 1;
            }
            groups
                .push(serde_json::json!({ "kind": "context-group", "key": key, "blocks": blocks }));
            continue;
        }
        if kind != Some("tool") {
            let key = eo
                .and_then(|o| o.get("id"))
                .cloned()
                .unwrap_or_else(js::undefined);
            groups.push(serde_json::json!({ "kind": "entry", "key": key, "entry": entry }));
            i += 1;
            continue;
        }
        let mut run = Vec::new();
        while i < entries.len()
            && entries[i].get("kind").and_then(serde_json::Value::as_str) == Some("tool")
        {
            run.push(&entries[i]);
            i += 1;
        }
        let mut j = 0;
        while j < run.len() {
            let icon = sub_group_of(
                run[j]
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(""),
            );
            let mut batch = Vec::new();
            while j < run.len()
                && sub_group_of(
                    run[j]
                        .get("name")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or(""),
                ) == icon
            {
                batch.push(run[j].clone());
                j += 1;
            }
            let key = batch[0].get("id").cloned().unwrap_or_else(js::undefined);
            groups.push(serde_json::json!({ "kind": "tool-group", "key": key, "tools": batch, "label": group_label(icon, batch.len()), "icon": icon }));
        }
    }
    Ok(groups)
}

fn preview_args(args: &serde_json::Value) -> Option<String> {
    let rec = args.as_object()?;
    if let Some(cmd) = rec.get("command") {
        if let Some(s) = cmd.as_str() {
            let t = js_trim(s);
            if !t.is_empty() {
                return Some(t.to_string());
            }
        } else if let Some(arr) = cmd.as_array()
            && !arr.is_empty()
            && arr.iter().all(serde_json::Value::is_string)
        {
            return Some(
                arr.iter()
                    .filter_map(serde_json::Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
    }
    if let Some(nested) = rec.get("arguments").filter(|v| v.is_object()) {
        return preview_args(nested);
    }
    let path = rec
        .get("path")
        .filter(|v| !v.is_null() && !js::is_undefined(v))
        .or_else(|| {
            rec.get("file_path")
                .filter(|v| !v.is_null() && !js::is_undefined(v))
        })
        .or_else(|| {
            rec.get("filePath")
                .filter(|v| !v.is_null() && !js::is_undefined(v))
        });
    path.and_then(serde_json::Value::as_str)
        .map(js_trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Port of `toolPreview` (`src/shared/chat-grouping.ts:113`).
pub fn tool_preview(t: serde_json::Value) -> Result<Option<String>, String> {
    if t.is_null() || js::is_undefined(&t) {
        return Err("TypeError: Cannot read properties of null (reading 'args')".to_string());
    }
    Ok(t.as_object()
        .and_then(|o| o.get("args"))
        .and_then(preview_args))
}

fn push_change(out: &mut Vec<serde_json::Value>, path: &str, val: Option<&serde_json::Value>) {
    let (mut added, mut removed, mut action) = (0.0_f64, 0.0_f64, "unknown");
    if let Some(v) = val.and_then(serde_json::Value::as_object) {
        if let Some(n) = v.get("add").and_then(js::as_number) {
            added = n;
        }
        if let Some(n) = v.get("remove").and_then(js::as_number) {
            removed = n;
        }
        if let Some(n) = v.get("added").and_then(js::as_number) {
            added = n;
        }
        if let Some(n) = v.get("removed").and_then(js::as_number) {
            removed = n;
        }
        if let Some(a) = v.get("action").and_then(serde_json::Value::as_str) {
            if a.contains("add") || a.contains("creat") {
                action = "add";
            } else if a.contains("edit") || a.contains("modif") {
                action = "edit";
            } else if a.contains("delet") || a.contains("remov") {
                action = "delete";
            }
        }
    }
    if action == "unknown" {
        if added > 0.0 && removed == 0.0 {
            action = "add";
        } else if removed > 0.0 && added == 0.0 {
            action = "delete";
        } else if added > 0.0 || removed > 0.0 {
            action = "edit";
        }
    }
    out.push(serde_json::json!({ "path": path, "action": action, "added": js::number(added), "removed": js::number(removed) }));
}

/// Port of `parseFileChanges` (`src/shared/chat-grouping.ts:142`).
pub fn parse_file_changes(args: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let Some(rec) = args.as_object() else {
        return Ok(Vec::new());
    };
    let files = rec
        .get("files")
        .filter(|v| !v.is_null() && !js::is_undefined(v))
        .or_else(|| rec.get("changes"));
    let mut result = Vec::new();
    if let Some(map) = files.and_then(serde_json::Value::as_object) {
        for (path, val) in map {
            push_change(&mut result, path, Some(val));
        }
    } else if let Some(arr) = files.and_then(serde_json::Value::as_array) {
        for item in arr {
            if let Some(ro) = item.as_object() {
                let p = ro
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .or_else(|| ro.get("file").and_then(serde_json::Value::as_str))
                    .unwrap_or("");
                if !p.is_empty() {
                    push_change(&mut result, p, Some(item));
                }
            } else if let Some(s) = item.as_str() {
                push_change(&mut result, s, None);
            }
        }
    }
    Ok(result)
}

/// Port of `sumFileChanges` (`src/shared/chat-grouping.ts:189`).
pub fn sum_file_changes(changes_val: serde_json::Value) -> Result<serde_json::Value, String> {
    let changes: Vec<serde_json::Value> = match changes_val {
        serde_json::Value::Array(a) => a,
        serde_json::Value::String(s) => s
            .chars()
            .map(|c| serde_json::Value::String(c.to_string()))
            .collect(),
        _ => return Err("TypeError: changes is not iterable".to_string()),
    };
    let (mut added, mut removed) = (0.0_f64, 0.0_f64);
    for c in &changes {
        if c.is_null() || js::is_undefined(c) {
            return Err("TypeError: Cannot read properties of null (reading 'added')".to_string());
        }
        added += c
            .as_object()
            .and_then(|o| o.get("added"))
            .and_then(js::as_number)
            .unwrap_or(f64::NAN);
        removed += c
            .as_object()
            .and_then(|o| o.get("removed"))
            .and_then(js::as_number)
            .unwrap_or(f64::NAN);
    }
    Ok(
        serde_json::json!({ "added": js::number(added), "removed": js::number(removed), "files": changes.len() }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_parses_changes() {
        let g = group_entries(
            serde_json::json!([{"kind":"tool","id":"1","name":"read_file","args":{"path":"a.ts"}}]),
        )
        .unwrap();
        assert_eq!(g[0]["label"], "Read 1 file");
        assert_eq!(
            tool_preview(serde_json::json!({"args":{"command":["git","status"]}})).unwrap(),
            Some("git status".into())
        );
        let fc =
            parse_file_changes(serde_json::json!({"files":{"a.ts":{"add":3,"remove":0}}})).unwrap();
        assert_eq!(
            sum_file_changes(serde_json::Value::Array(fc)).unwrap(),
            serde_json::json!({"added":3,"removed":0,"files":1})
        );
    }
}
