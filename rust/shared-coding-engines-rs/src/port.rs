//! The Rust port of `src/shared/coding-engines.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const ND_HARNESS_ENGINE_ID: &str = "nd-harness";
const ND_NATIVE_ENGINE_ID: &str = "nd-native";
const CHATGPT_WEB_ENGINE_ID: &str = "chatgpt-web";
const GEMINI_WEB_ENGINE_ID: &str = "gemini-web";
const AISTUDIO_WEB_ENGINE_ID: &str = "aistudio-web";
const DEEPSEEK_WEB_ENGINE_ID: &str = "deepseek-web";
const GROK_WEB_ENGINE_ID: &str = "grok-web";
const QWEN_WEB_ENGINE_ID: &str = "qwen-web";
const ZAI_WEB_ENGINE_ID: &str = "zai-web";
const MISTRAL_WEB_ENGINE_ID: &str = "mistral-web";
const PERPLEXITY_WEB_ENGINE_ID: &str = "perplexity-web";
const POE_WEB_ENGINE_ID: &str = "poe-web";
const ARENA_WEB_ENGINE_ID: &str = "arena-web";
const META_WEB_ENGINE_ID: &str = "meta-web";
const DUCK_WEB_ENGINE_ID: &str = "duck-web";
const CODEX_ENGINE_ID: &str = "codex";
const CODEX_CLI_ENGINE_ID: &str = "codex-cli";
const ANTIGRAVITY_ENGINE_ID: &str = "antigravity";
const ZCODE_CLI_ENGINE_ID: &str = "zcode-cli";
const PI_CODING_ENGINE_ID: &str = "pi-coding";
const CURSOR_CLI_ENGINE_ID: &str = "cursor-cli";
const CLAUDE_CODE_CLI_ENGINE_ID: &str = "claude-code-cli";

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

fn web_engine_descriptor(
    id: &str,
    name: &str,
    description: &str,
    worker_instructions: &str,
) -> Value {
    json!({
        "id": id,
        "name": name,
        "integration": "primary",
        "available": true,
        "description": description,
        "capabilities": {
            "workspace": false,
            "filesystem": false,
            "shell": false,
            "browser": true,
            "skills": false,
            "mcp": false,
            "modelProviderRouting": false,
            "humanApprovals": false,
            "streaming": false,
            "persistentSessions": true,
        },
        "workerInstructions": worker_instructions,
    })
}

/// Port of `chatGptWebEngineDescriptor` (`src/shared/coding-engines.ts:38`).
pub fn chat_gpt_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        CHATGPT_WEB_ENGINE_ID,
        "ChatGPT Web",
        "Chat through the signed-in ChatGPT website in ND's visible browser. Conversation state stays on ChatGPT; code synchronizes through a safe per-chat Git branch on the project remote.",
        "\nExecution engine: ChatGPT Web. Conversation transport is the signed-in ChatGPT website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside ChatGPT.\n",
    ))
}

/// Port of `geminiWebEngineDescriptor` (`src/shared/coding-engines.ts:61`).
pub fn gemini_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        GEMINI_WEB_ENGINE_ID,
        "Gemini Web",
        "Chat through the signed-in Gemini website in ND's visible browser. Conversation state stays on Gemini; an optional per-project Gem (GEMS) keeps the chat scoped to the project instructions without any Git requirement.",
        "\nExecution engine: Gemini Web. Conversation transport is the signed-in Gemini website in ND's visible browser. No local code transport is assumed: Gemini has no connected Git or filesystem tools, so use conversation text only and never claim code was pushed or committed.\n",
    ))
}

/// Port of `aiStudioWebEngineDescriptor` (`src/shared/coding-engines.ts:84`).
pub fn ai_studio_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        AISTUDIO_WEB_ENGINE_ID,
        "Google AI Studio Web",
        "Chat and build apps through Google AI Studio (https://aistudio.google.com/apps) in ND's visible browser. Vibe coding, prototyping, and app building with Gemini models.",
        "\nExecution engine: Google AI Studio Web. Conversation transport is the signed-in Google AI Studio website in ND's visible browser. Build apps and prototypes with Gemini.\n",
    ))
}

/// Port of `deepSeekWebEngineDescriptor` (`src/shared/coding-engines.ts:107`).
pub fn deep_seek_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        DEEPSEEK_WEB_ENGINE_ID,
        "DeepSeek Web",
        "Chat through the signed-in DeepSeek website in ND's visible browser. Each chat keeps its conversation on chat.deepseek.com; DeepThink can be selected per chat, and no Git or filesystem transport is assumed.",
        "\nExecution engine: DeepSeek Web. Conversation transport is the signed-in DeepSeek website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside DeepSeek.\n",
    ))
}

/// Port of `grokWebEngineDescriptor` (`src/shared/coding-engines.ts:130`).
pub fn grok_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        GROK_WEB_ENGINE_ID,
        "Grok Web",
        "Chat through the signed-in Grok website (https://grok.com/) in ND's visible browser. Each chat keeps its conversation on grok.com; models like grok-3, grok-2, Think, and DeepSearch can be selected per chat, and no Git or filesystem transport is assumed.",
        "\nExecution engine: Grok Web. Conversation transport is the signed-in Grok website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Grok.\n",
    ))
}

/// Port of `qwenWebEngineDescriptor` (`src/shared/coding-engines.ts:153`).
pub fn qwen_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        QWEN_WEB_ENGINE_ID,
        "Qwen Web",
        "Chat through the signed-in Qwen Web website (https://chat.qwen.ai/) in ND's visible browser. Coding, reasoning, and translation with Qwen models.",
        "\nExecution engine: Qwen Web. Conversation transport is the signed-in Qwen Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Qwen Web.\n",
    ))
}

/// Port of `zaiWebEngineDescriptor` (`src/shared/coding-engines.ts:176`).
pub fn zai_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        ZAI_WEB_ENGINE_ID,
        "Z.ai Web",
        "Chat through the signed-in Z.ai Web website (https://chat.z.ai/) in ND's visible browser. Coding and technical tasks with GLM models.",
        "\nExecution engine: Z.ai Web. Conversation transport is the signed-in Z.ai Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Z.ai Web.\n",
    ))
}

/// Port of `mistralWebEngineDescriptor` (`src/shared/coding-engines.ts:201`).
pub fn mistral_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        MISTRAL_WEB_ENGINE_ID,
        "Mistral Web",
        "Chat through the signed-in Mistral Web website (https://chat.mistral.ai/) in ND's visible browser. Coding, productivity, and chat with Mistral models.",
        "\nExecution engine: Mistral Web. Conversation transport is the signed-in Mistral Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Mistral Web.\n",
    ))
}

/// Port of `perplexityWebEngineDescriptor` (`src/shared/coding-engines.ts:226`).
pub fn perplexity_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        PERPLEXITY_WEB_ENGINE_ID,
        "Perplexity Web",
        "Chat through the signed-in Perplexity Web website (https://www.perplexity.ai/) in ND's visible browser. Deep research and cited answers with Perplexity models.",
        "\nExecution engine: Perplexity Web. Conversation transport is the signed-in Perplexity Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Perplexity Web.\n",
    ))
}

/// Port of `poeWebEngineDescriptor` (`src/shared/coding-engines.ts:249`).
pub fn poe_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        POE_WEB_ENGINE_ID,
        "Poe Web",
        "Chat through the signed-in Poe Web website (https://poe.com/) in ND's visible browser. Multiple AI models in one site with Poe.",
        "\nExecution engine: Poe Web. Conversation transport is the signed-in Poe Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Poe Web.\n",
    ))
}

/// Port of `arenaWebEngineDescriptor` (`src/shared/coding-engines.ts:272`).
pub fn arena_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        ARENA_WEB_ENGINE_ID,
        "Arena AI Web",
        "Chat through the signed-in Arena AI Web website (https://arena.ai/) in ND's visible browser. Compare AI model responses with Arena AI.",
        "\nExecution engine: Arena AI Web. Conversation transport is the signed-in Arena AI Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Arena AI Web.\n",
    ))
}

/// Port of `metaWebEngineDescriptor` (`src/shared/coding-engines.ts:295`).
pub fn meta_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        META_WEB_ENGINE_ID,
        "Meta AI Web",
        "Chat through the signed-in Meta AI Web website (https://www.meta.ai/) in ND's visible browser. General chat and images with Meta AI.",
        "\nExecution engine: Meta AI Web. Conversation transport is the signed-in Meta AI Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Meta AI Web.\n",
    ))
}

/// Port of `duckWebEngineDescriptor` (`src/shared/coding-engines.ts:318`).
pub fn duck_web_engine_descriptor() -> Result<Value, String> {
    Ok(web_engine_descriptor(
        DUCK_WEB_ENGINE_ID,
        "Duck.ai Web",
        "Chat through the signed-in Duck.ai Web website (https://duck.ai/) in ND's visible browser. Privacy-focused AI chat with Duck.ai.",
        "\nExecution engine: Duck.ai Web. Conversation transport is the signed-in Duck.ai Web website in ND's visible browser. Do not assume direct ND filesystem or shell tools exist inside Duck.ai Web.\n",
    ))
}

/// Port of `workerAssignableCodingEngines` (`src/shared/coding-engines.ts:342`).
pub fn worker_assignable_coding_engines(engines: Vec<Value>) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for engine in engines {
        let Some(caps) = engine.get("capabilities") else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'workspace')".to_string(),
            );
        };
        if caps.is_null() || crate::js::is_undefined(caps) {
            return Err(
                "TypeError: Cannot read properties of null/undefined (reading 'workspace')"
                    .to_string(),
            );
        }
        if caps.get("workspace").is_some_and(is_js_truthy) {
            out.push(engine);
        }
    }
    Ok(out)
}

/// Port of `codingEngineInstallCommand` (`src/shared/coding-engines.ts:347`).
pub fn coding_engine_install_command(
    help: Option<Value>,
    platform: String,
) -> Result<Option<String>, String> {
    let Some(h) = help else {
        return Ok(None);
    };
    if h.is_null() || crate::js::is_undefined(&h) {
        return Ok(None);
    }
    let Some(command) = h.get("command") else {
        return Ok(None);
    };
    if crate::js::is_undefined(command) {
        return Ok(None);
    }
    if let Some(s) = command.as_str() {
        return Ok(Some(s.to_string()));
    }
    if command.is_null() {
        return Err("TypeError: Cannot read properties of null".to_string());
    }
    Ok(command
        .get(&platform)
        .and_then(|v| v.as_str())
        .map(String::from))
}

#[allow(clippy::too_many_arguments)]
fn build_catalog_entry(
    id: &str,
    name: &str,
    integration: &str,
    available: Value,
    description: &str,
    unavailable_reason: Option<&str>,
    install_help: Option<Value>,
    capabilities: Value,
    worker_instructions: &str,
) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(id.to_string()));
    map.insert("name".to_string(), Value::String(name.to_string()));
    map.insert(
        "integration".to_string(),
        Value::String(integration.to_string()),
    );
    map.insert("available".to_string(), available);
    map.insert(
        "description".to_string(),
        Value::String(description.to_string()),
    );
    if let Some(reason) = unavailable_reason {
        map.insert(
            "unavailableReason".to_string(),
            Value::String(reason.to_string()),
        );
    }
    if let Some(help) = install_help {
        map.insert("installHelp".to_string(), help);
    }
    map.insert("capabilities".to_string(), capabilities);
    map.insert(
        "workerInstructions".to_string(),
        Value::String(worker_instructions.to_string()),
    );
    Value::Object(map)
}

/// Port of `buildCodingEngineCatalog` (`src/shared/coding-engines.ts:361`).
pub fn build_coding_engine_catalog(availability: Value) -> Result<Vec<Value>, String> {
    if availability.is_null() || crate::js::is_undefined(&availability) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    let prop = |key: &str| -> Value {
        availability
            .get(key)
            .cloned()
            .unwrap_or_else(crate::js::undefined)
    };
    let harness_val = prop("harnessReady");
    let codex_val = prop("codexReady");
    let codex_cli_val = prop("codexCliReady");
    let antigravity_val = prop("antigravityReady");
    let zcode_cli_val = prop("zcodeCliReady");
    let pi_val = prop("piCodingReady");
    let cursor_val = prop("cursorCliReady");
    let claude_val = prop("claudeCodeCliReady");

    let harness_ready = is_js_truthy(&harness_val);
    let native_ready = availability.get("nativeReady") == Some(&Value::Bool(true));
    let codex_ready = is_js_truthy(&codex_val);
    let codex_cli_ready = is_js_truthy(&codex_cli_val);
    let antigravity_ready = is_js_truthy(&antigravity_val);
    let zcode_cli_ready = is_js_truthy(&zcode_cli_val);
    let pi_ready = is_js_truthy(&pi_val);
    let cursor_ready = is_js_truthy(&cursor_val);
    let claude_ready = is_js_truthy(&claude_val);

    let harness_reason = if harness_ready {
        None
    } else {
        Some(
            "The ND runtime is not set up on this install. Set it up in Settings \u{2192} Capabilities, or reinstall ND.",
        )
    };
    let codex_reason = if harness_ready {
        if codex_ready {
            None
        } else {
            Some(
                "The bundled Codex adapter is missing from this install. Set the runtime up in Settings \u{2192} Capabilities, or reinstall ND.",
            )
        }
    } else {
        Some(
            "Codex delegation needs the ND runtime, which is not set up on this install. Set it up in Settings \u{2192} Capabilities, or reinstall ND.",
        )
    };
    let codex_cli_reason = (!codex_cli_ready)
        .then_some("The bundled Codex CLI payload is missing from this install. Set the runtime up in Settings \u{2192} Capabilities, or reinstall ND.");
    let antigravity_reason = (!antigravity_ready)
        .then_some("The Antigravity CLI (agy) is not installed. Install it from the official Antigravity page. (Developers can override the path with ND_DSH_ANTIGRAVITY_BINARY.)");
    let zcode_cli_reason = (!zcode_cli_ready)
        .then_some("The ZCode CLI is not installed. Install the ZCode desktop app. (Developers can override the path with ND_DSH_ZCODE_BINARY.)");
    let pi_reason = (!pi_ready)
        .then_some("The Pi coding agent CLI (pi) is not installed. Install the @mariozechner/pi-coding-agent package. (Developers can override the path with ND_DSH_PI_BINARY.)");
    let cursor_reason = (!cursor_ready)
        .then_some("The Cursor CLI (cursor-agent) is not installed. Follow the official Cursor CLI installation guide. (Developers can override the path with ND_DSH_CURSOR_BINARY.)");
    let claude_reason = (!claude_ready)
        .then_some("The Claude Code CLI is not installed. Install it from the official Claude Code page. (Developers can override the path with ND_DSH_CLAUDE_BINARY.)");

    Ok(vec![
        build_catalog_entry(
            ND_HARNESS_ENGINE_ID,
            "ND Harness",
            "primary",
            harness_val,
            "Primary ND coding runtime with durable sessions, workspace tools, browser control, skills, MCP, approvals, and provider-neutral model routing.",
            harness_reason,
            None,
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": true,
                "skills": true,
                "mcp": true,
                "modelProviderRouting": true,
                "humanApprovals": true,
                "streaming": true,
                "persistentSessions": true,
            }),
            "\nExecution engine: ND Harness. Work directly in the project workspace using the available ND tools.\n",
        ),
        build_catalog_entry(
            ND_NATIVE_ENGINE_ID,
            "ND Agent (Rust)",
            "primary",
            Value::Bool(native_ready),
            "ND-owned Rust agent runtime using ND model routes, workspace tools, browser and extension brokerage, approvals, and durable sessions.",
            if native_ready {
                None
            } else {
                Some("ND Agent is in private workflow verification.")
            },
            None,
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": false,
                "browser": true,
                "skills": true,
                "mcp": false,
                "modelProviderRouting": true,
                "humanApprovals": true,
                "streaming": true,
                "persistentSessions": true,
            }),
            "\nExecution engine: ND Agent. Use ND workspace tools and the visible ND browser.\n",
        ),
        build_catalog_entry(
            CODEX_ENGINE_ID,
            "Codex (delegated)",
            "delegated",
            codex_val,
            "Official Codex app-server exposed as a one-shot coding engine through the pinned ND Harness adapter. Authentication and model configuration remain native to Codex.",
            codex_reason,
            None,
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": false,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "humanApprovals": false,
                "streaming": false,
                "persistentSessions": false,
            }),
            "\nExecution engine: Codex CLI (delegated through the ND runtime).\nYou MUST delegate the implementation to the subagent_codex tool as one self-contained task that includes the project objective, task description, acceptance criteria, and relevant review feedback. Do not implement the requested code changes yourself before that delegation. After Codex returns, inspect the actual workspace, run appropriate validation with your ND tools, and report an evidence-based result. If Codex authentication, project trust, sandbox policy, or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            CODEX_CLI_ENGINE_ID,
            "Codex CLI",
            "primary",
            codex_cli_val,
            "Official Codex app-server managed directly by ND: streamed chat threads, approval prompts, and workspace-scoped unattended runs. Authentication and model configuration remain native to Codex.",
            codex_cli_reason,
            None,
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": false,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "nativeModelSelection": true,
                "humanApprovals": true,
                "streaming": true,
                "persistentSessions": false,
            }),
            "\nExecution engine: Codex CLI (direct, managed by ND).\nImplement the requested changes yourself with your native Codex tools inside the provided project workspace. Inspect before editing, stay inside the workspace sandbox, and run meaningful validation before declaring the task complete. If authentication, project trust, sandbox policy, or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            ANTIGRAVITY_ENGINE_ID,
            "Antigravity CLI",
            "primary",
            antigravity_val,
            "Google Antigravity CLI (agy) managed directly by ND: streamed multi-turn conversations over the stream-json wires with native Google-account authentication. Model configuration and headless permission policy remain native to Antigravity.",
            antigravity_reason,
            Some(json!({ "url": "https://antigravity.google" })),
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": true,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "nativeModelSelection": true,
                "readOnlyReview": true,
                "humanApprovals": false,
                "streaming": true,
                "persistentSessions": false,
            }),
            "\nExecution engine: Antigravity CLI (direct, managed by ND).\nImplement the requested changes yourself with your native Antigravity tools inside the provided project workspace. The session is headless: tools the user has not allow-listed in the Antigravity CLI settings are auto-denied, so report permission denials clearly instead of retrying or inventing completion. Do not use Antigravity browser tools; ND owns browser control. If authentication or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            ZCODE_CLI_ENGINE_ID,
            "ZCode CLI",
            "primary",
            zcode_cli_val,
            "ZCode CLI app-server managed directly by ND: streamed multi-turn chats, approval prompts routed through ND, and workspace-scoped turns. Authentication, model, and permission-mode configuration remain native to ZCode.",
            zcode_cli_reason,
            None,
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": false,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "humanApprovals": true,
                "streaming": true,
                "persistentSessions": false,
            }),
            "\nExecution engine: ZCode CLI (direct, managed by ND).\nImplement the requested changes yourself with your native ZCode tools inside the provided project workspace. Inspect before editing, stay inside the workspace, and run meaningful validation before declaring the task complete. Permission prompts are surfaced through ND; unattended runs deny them, so allow-list risky tools in ZCode settings instead of retrying. Do not use ZCode browser tools; ND owns browser control. If authentication, model configuration, or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            PI_CODING_ENGINE_ID,
            "Pi CLI",
            "primary",
            pi_val,
            "Pi coding agent (pi --mode rpc) managed directly by ND: streamed multi-turn conversations over JSONL RPC with ND provider routing, embedded browser sharing, and workspace skills.",
            pi_reason,
            Some(json!({ "command": "npm install -g @mariozechner/pi-coding-agent" })),
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": true,
                "skills": true,
                "mcp": false,
                "modelProviderRouting": true,
                "humanApprovals": false,
                "streaming": true,
                "persistentSessions": false,
            }),
            "\nExecution engine: Pi CLI (direct, managed by ND).\nImplement the requested changes yourself with your native Pi tools inside the provided project workspace. Inspect before editing, stay inside the workspace, and run meaningful validation before declaring the task complete. Pi has no permission gate: follow the task instructions strictly and do not touch anything outside the workspace. If authentication or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            CURSOR_CLI_ENGINE_ID,
            "Cursor CLI",
            "primary",
            cursor_val,
            "Cursor CLI (cursor-agent -p) managed directly by ND: streamed headless turns over the stream-json wires with native Cursor authentication and models. Runs with --force because headless Cursor otherwise only proposes diffs instead of applying them.",
            cursor_reason,
            Some(json!({ "url": "https://cursor.com/docs/cli/installation" })),
            json!({
                "workspace": true,
                "filesystem": true,
                "shell": true,
                "browser": false,
                "skills": false,
                "mcp": false,
                "modelProviderRouting": false,
                "nativeModelSelection": true,
                "humanApprovals": false,
                "streaming": true,
                "persistentSessions": false,
            }),
            "\nExecution engine: Cursor CLI (direct, managed by ND).\nImplement the requested changes yourself with your native Cursor tools inside the provided project workspace. Inspect before editing, stay inside the workspace, and run meaningful validation before declaring the task complete. The session is headless with changes applied directly, so scope every edit to the task at hand. Do not use Cursor browser tools; ND owns browser control. If authentication or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
        build_catalog_entry(
            CLAUDE_CODE_CLI_ENGINE_ID,
            "Claude Code CLI",
            "primary",
            claude_val,
            "Claude Code CLI (claude -p) managed directly by ND: streamed multi-turn conversations over the headless stream-json wires with native Claude authentication and settings. File edits run under acceptEdits; headless permission prompts stay denied by the CLI itself.",
            claude_reason,
            Some(json!({
                "url": "https://claude.com/product/claude-code",
                "command": "npm install -g @anthropic-ai/claude-code",
            })),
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
            }),
            "\nExecution engine: Claude Code CLI (direct, managed by ND).\nImplement the requested changes yourself with your native Claude Code tools inside the provided project workspace. Inspect before editing, stay inside the workspace, and run meaningful validation before declaring the task complete. The session is headless: tools the user has not allow-listed in Claude Code settings are denied, so report permission denials clearly instead of retrying or inventing completion. Do not use Claude browser tools; ND owns browser control. If authentication or execution fails, report the blocker clearly and do not invent completion.\n",
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptors_and_catalog_work() {
        assert_eq!(
            chat_gpt_web_engine_descriptor().unwrap()["id"],
            "chatgpt-web"
        );
        assert_eq!(gemini_web_engine_descriptor().unwrap()["id"], "gemini-web");
        assert_eq!(duck_web_engine_descriptor().unwrap()["id"], "duck-web");
        let cat = build_coding_engine_catalog(json!({
            "harnessReady": true,
            "nativeReady": false,
            "codexReady": true,
            "codexCliReady": false,
            "antigravityReady": false,
            "zcodeCliReady": false,
            "piCodingReady": true,
            "cursorCliReady": false,
            "claudeCodeCliReady": false
        }))
        .unwrap();
        assert_eq!(cat.len(), 9);
        assert_eq!(worker_assignable_coding_engines(cat).unwrap().len(), 9);
        assert_eq!(
            coding_engine_install_command(
                Some(json!({ "command": { "win32": "winget install x" } })),
                "win32".into()
            )
            .unwrap(),
            Some("winget install x".to_string())
        );
    }
}
