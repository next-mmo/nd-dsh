//! The Rust port of `src/shared/extra-coding-engines.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const OPENCODE_CLI_ENGINE_ID: &str = "opencode-cli";
const GOOSE_CLI_ENGINE_ID: &str = "goose-cli";
const JCODE_CLI_ENGINE_ID: &str = "jcode-cli";
const HERMES_CLI_ENGINE_ID: &str = "hermes-cli";
const MINIMAX_CLI_ENGINE_ID: &str = "minimax-cli";

fn is_js_truthy(v: &Value) -> bool {
    if crate::js::is_undefined(v) {
        return false;
    }
    if let Some(obj) = v.as_object()
        && obj.len() == 1
        && let Some(tag) = obj.get("$num").and_then(|x| x.as_str())
    {
        return !matches!(tag, "NaN" | "-0");
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn workspace_capabilities() -> Value {
    json!({
        "workspace": true,
        "filesystem": true,
        "shell": true,
        "browser": false,
        "skills": false,
        "mcp": false,
        "modelProviderRouting": false,
        "humanApprovals": false,
        "streaming": true,
        "persistentSessions": false,
    })
}

fn build_cli_entry(
    id: &str,
    name: &str,
    available: Value,
    description: &str,
    unavailable_msg: &str,
    capabilities: Value,
    worker_instructions: Option<&str>,
) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(id.to_string()));
    map.insert("name".to_string(), Value::String(name.to_string()));
    map.insert(
        "integration".to_string(),
        Value::String("primary".to_string()),
    );
    let ready = is_js_truthy(&available);
    map.insert("available".to_string(), available);
    map.insert(
        "description".to_string(),
        Value::String(description.to_string()),
    );
    if !ready {
        map.insert(
            "unavailableReason".to_string(),
            Value::String(unavailable_msg.to_string()),
        );
    }
    map.insert("capabilities".to_string(), capabilities);
    if let Some(instr) = worker_instructions {
        map.insert(
            "workerInstructions".to_string(),
            Value::String(instr.to_string()),
        );
    }
    Value::Object(map)
}

/// Port of `buildExtraCodingEngineCatalog` (`src/shared/extra-coding-engines.ts:35`).
pub fn build_extra_coding_engine_catalog(availability: Value) -> Result<Vec<Value>, String> {
    if availability.is_null() || crate::js::is_undefined(&availability) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    let prop = |key: &str| -> Value {
        availability
            .get(key)
            .cloned()
            .unwrap_or_else(crate::js::undefined)
    };

    Ok(vec![
        build_cli_entry(
            OPENCODE_CLI_ENGINE_ID,
            "OpenCode CLI",
            prop("opencodeCliReady"),
            "OpenCode managed directly by ND through its headless JSON event stream. Native OpenCode authentication, provider selection, project rules, and permission policy remain authoritative.",
            "The OpenCode CLI is not installed. Install the OpenCode CLI or the OpenCode Desktop app. (Developers can override the path with ND_DSH_OPENCODE_BINARY.)",
            workspace_capabilities(),
            Some(
                "\nExecution engine: OpenCode CLI (direct, managed by ND).\nWork only inside the provided project workspace. ND does not enable OpenCode's dangerous permission-bypass flag; native permission rules remain authoritative. Run meaningful validation before declaring completion. If authentication, provider setup, permission policy, or execution blocks the task, report the blocker and do not invent completion.\n",
            ),
        ),
        build_cli_entry(
            GOOSE_CLI_ENGINE_ID,
            "Goose CLI",
            prop("gooseCliReady"),
            "Agentic AI Foundation goose managed directly by ND through its headless stream-json run mode with native provider and security configuration.",
            "The goose CLI is not installed. Install goose from the Agentic AI Foundation release. (Developers can override the path with ND_DSH_GOOSE_BINARY.)",
            workspace_capabilities(),
            Some(
                "\nExecution engine: Goose CLI (direct, managed by ND).\nImplement the requested work inside the provided workspace using goose's native developer tools. Keep changes task-scoped, avoid unrelated external extensions, and validate the result before reporting completion. Native goose provider, extension, and security configuration remains authoritative.\n",
            ),
        ),
        build_cli_entry(
            JCODE_CLI_ENGINE_ID,
            "JCode CLI",
            prop("jcodeCliReady"),
            "JCode managed directly by ND through its documented wrapper-oriented NDJSON run contract with native provider/model selection.",
            "The JCode CLI is not installed. Install it from https://jcode.sh. (Developers can override the path with ND_DSH_JCODE_BINARY.)",
            workspace_capabilities(),
            Some(
                "\nExecution engine: JCode CLI (direct, managed by ND).\nImplement and validate the requested changes inside the provided project workspace. ND invokes JCode in quiet wrapper mode with update/self-development side effects disabled; native authentication, provider, model, tool policy, and project AGENTS.md remain authoritative.\n",
            ),
        ),
        build_cli_entry(
            HERMES_CLI_ENGINE_ID,
            "Hermes CLI",
            prop("hermesCliReady"),
            "Nous Research Hermes Agent managed directly by ND through its documented one-shot stream-json interface with native session resume and tool events.",
            "The Hermes Agent CLI is not installed. Install Hermes Agent. (Developers can override the path with ND_DSH_HERMES_BINARY.)",
            workspace_capabilities(),
            Some(
                "\nExecution engine: Hermes Agent CLI (direct, managed by ND).\nImplement the requested work inside the provided project workspace, respecting Hermes' native safety and tool configuration. ND does not enable Hermes yolo mode. If a headless permission, authentication, provider, or tool-policy restriction blocks the task, report it clearly instead of retrying unsafely.\n",
            ),
        ),
        build_cli_entry(
            MINIMAX_CLI_ENGINE_ID,
            "MiniMax CLI",
            prop("minimaxCliReady"),
            "MiniMax mmx text CLI exposed as an interactive model-backed chat engine. mmx itself is not a coding harness, so ND does not claim filesystem, shell, workspace execution, or organization-worker support for it.",
            "The MiniMax CLI (mmx) is not installed. Install mmx-cli. (Developers can override the path with ND_DSH_MINIMAX_BINARY.)",
            json!({
                "workspace": false,
                "filesystem": false,
                "shell": false,
                "browser": false,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "humanApprovals": false,
                "streaming": false,
                "persistentSessions": false,
            }),
            None,
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_extra_catalog_for_ready_and_missing_clis() {
        let out = build_extra_coding_engine_catalog(json!({
            "opencodeCliReady": true,
            "gooseCliReady": false,
            "jcodeCliReady": true,
            "hermesCliReady": false,
            "minimaxCliReady": true
        }))
        .unwrap();
        assert_eq!(out.len(), 5);
        assert_eq!(out[0]["id"], "opencode-cli");
        assert!(out[0].get("unavailableReason").is_none());
        assert!(out[1].get("unavailableReason").is_some());
        assert_eq!(out[4]["capabilities"]["workspace"], false);
        assert!(build_extra_coding_engine_catalog(Value::Null).is_err());
    }
}
