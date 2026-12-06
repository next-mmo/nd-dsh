//! The Rust port of `src/shared/extensions.ts`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

fn is_undefined_marker(v: &Value) -> bool {
    matches!(v, Value::Object(map) if map.len() == 1 && map.get("$undefined") == Some(&Value::Bool(true)))
}

fn is_nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null)) || v.is_some_and(is_undefined_marker)
}

fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Object(map) = obj else {
        return None;
    };
    map.get(key).filter(|v| !is_undefined_marker(v))
}

fn raw_prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Object(map) = obj else {
        return None;
    };
    map.get(key)
}

fn is_js_truthy(v: Option<&Value>) -> bool {
    let Some(val) = v else {
        return false;
    };
    if is_undefined_marker(val) {
        return false;
    }
    match val {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn js_to_string(v: Option<&Value>) -> String {
    let Some(val) = v else {
        return "undefined".to_string();
    };
    if is_undefined_marker(val) {
        return "undefined".to_string();
    }
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                if f == 0.0 {
                    "0".to_string()
                } else {
                    f.to_string()
                }
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if matches!(x, Value::Null) || is_undefined_marker(x) {
                    String::new()
                } else {
                    js_to_string(Some(x))
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn js_undefined() -> Value {
    json!({ "$undefined": true })
}

fn require_object_or_primitive<'a>(v: &'a Value, label: &str) -> Result<&'a Value, String> {
    if is_nullish(Some(v)) {
        return Err(format!(
            "TypeError: Cannot read properties of null/undefined ({label})"
        ));
    }
    Ok(v)
}

fn demo_manifest(
    id: &str,
    name: &str,
    description: &str,
    surface: &str,
    demo_prompt: &str,
    instructions: &str,
) -> Value {
    json!({
        "id": id,
        "name": name,
        "description": description,
        "surface": surface,
        "version": "1.0.0",
        "enabled": false,
        "builtInDemo": true,
        "demoPrompt": demo_prompt,
        "instructions": instructions,
        "engineRoutes": [],
        "providerRoutes": []
    })
}

/// Port of `cloneBuiltinExtensionDemos` (`src/shared/extensions.ts:182`).
pub fn clone_builtin_extension_demos() -> Result<Vec<serde_json::Value>, String> {
    Ok(vec![
        demo_manifest(
            "demo-counter-memory",
            "Counter Memory Demo",
            "Remembers the latest counter value and injects it into later agent turns.",
            "memory",
            "Remember that demo counter is 7, then in a new task tell me the saved value.",
            "For the Counter Memory Demo, treat the durable demo counter value supplied by ND as authoritative context and never invent a different saved value.",
        ),
        demo_manifest(
            "demo-counter-subagent",
            "Counter Subagent Demo",
            "Delegates a tiny counter implementation/review task through the selected coding engine.",
            "subagent",
            "Ask a subagent to implement a counter with increment, decrement, reset, and tests.",
            "When asked to exercise the Counter Subagent Demo, split implementation and review into separate delegated responsibilities when the target engine exposes delegation.",
        ),
        demo_manifest(
            "demo-counter-plugin",
            "Counter Plugin Demo",
            "Reference plugin bundle used to demonstrate one ND extension routed across multiple engines.",
            "plugin",
            "Use the Counter Plugin Demo and explain which adapter route ND selected.",
            "The Counter Plugin Demo exposes counter_get, counter_add, and counter_reset through ND extension tools. Use the routed tool transport instead of inventing counter state.",
        ),
        demo_manifest(
            "demo-counter-mcp",
            "Counter MCP Demo",
            "Sample MCP counter tools: counter_get, counter_add, and counter_reset.",
            "mcp",
            "Use counter_reset, counter_add 3, counter_add 4, then counter_get. The result should be 7.",
            "The Counter MCP Demo exposes counter_get(), counter_add(amount), and counter_reset(). Use the routed tool transport and do not invent a tool result.",
        ),
        demo_manifest(
            "demo-counter-skill",
            "Counter Skill Demo",
            "A reusable skill that builds a polished counter app with validation and accessibility.",
            "skill",
            "Use the counter skill to create a small accessible React counter app.",
            "Counter Skill Demo requirements: accessible increment/decrement/reset controls, visible numeric value, keyboard usability, and deterministic tests for state transitions.",
        ),
        demo_manifest(
            "demo-counter-command",
            "Counter Command Demo",
            "Demonstrates a portable /counter command translated by ND for each engine.",
            "command",
            "/counter create --framework react --tests",
            "Interpret /counter create as a portable ND command requesting a small counter sample with tests. Preserve the user arguments when translating it for the target engine.",
        ),
        demo_manifest(
            "demo-counter-hook",
            "Counter Hook Demo",
            "Runs a safe demo lifecycle check before and after counter tasks.",
            "hook",
            "Run the counter demo and show the pre-run and post-run hook results.",
            "Counter Hook Demo semantics: pre-run records the starting value; post-run verifies the final counter is finite and reports the observed transition.",
        ),
    ])
}

/// Port of `providerAllowed` (`src/shared/extensions.ts:191`).
pub fn provider_allowed(
    extension: serde_json::Value,
    provider: Option<serde_json::Value>,
) -> Result<bool, String> {
    let prov = match provider.as_ref() {
        Some(v) if is_js_truthy(Some(v)) => v,
        _ => return Ok(true),
    };
    if !is_js_truthy(prop(prov, "enabled")) {
        return Ok(false);
    }
    require_object_or_primitive(&extension, "extension")?;
    let Some(routes_val) = prop(&extension, "providerRoutes") else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    };
    if is_nullish(Some(routes_val)) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".to_string());
    }
    let Value::Array(routes) = routes_val else {
        return Err("TypeError: extension.providerRoutes.find is not a function".to_string());
    };
    if routes.is_empty() {
        return Ok(true);
    }
    let prov_id = prop(prov, "id");
    for route in routes {
        if is_nullish(Some(route)) {
            return Err(
                "TypeError: Cannot read properties of null/undefined (reading 'providerId')"
                    .to_string(),
            );
        }
        if prop(route, "providerId") == prov_id {
            return Ok(is_js_truthy(prop(route, "enabled")));
        }
    }
    Ok(false)
}

/// Port of `hasExecutableToolRuntime` (`src/shared/extensions.ts:199`).
pub fn has_executable_tool_runtime(extension: serde_json::Value) -> Result<bool, String> {
    require_object_or_primitive(&extension, "extension")?;
    let built_in_demo = prop(&extension, "builtInDemo") == Some(&Value::Bool(true));
    let surface = prop(&extension, "surface").and_then(Value::as_str);
    if built_in_demo && matches!(surface, Some("mcp" | "plugin")) {
        return Ok(true);
    }
    let runtime_kind = prop(&extension, "runtime")
        .and_then(|rt| prop(rt, "kind"))
        .and_then(Value::as_str);
    Ok(runtime_kind == Some("mcp-stdio"))
}

fn route_result(
    extension: &Value,
    engine_id: Option<&Value>,
    provider_id: Option<&Value>,
    adapter: &str,
    supported: bool,
    reason: &str,
) -> Value {
    let mut map = Map::new();
    map.insert(
        "extensionId".to_string(),
        raw_prop(extension, "id")
            .cloned()
            .unwrap_or_else(js_undefined),
    );
    map.insert(
        "engineId".to_string(),
        engine_id.cloned().unwrap_or_else(js_undefined),
    );
    if is_js_truthy(provider_id)
        && let Some(pid) = provider_id
    {
        map.insert("providerId".to_string(), pid.clone());
    }
    map.insert("adapter".to_string(), Value::String(adapter.to_string()));
    map.insert("supported".to_string(), Value::Bool(supported));
    map.insert("reason".to_string(), Value::String(reason.to_string()));
    Value::Object(map)
}

fn is_harness_engine(engine_id: Option<&Value>) -> Result<bool, String> {
    let Some(val) = engine_id else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'includes')".to_string(),
        );
    };
    match val {
        Value::String(s) => Ok(s == "nd-harness" || s.contains("harness")),
        _ => Err("TypeError: engineId.includes is not a function".to_string()),
    }
}

fn engine_caps_bool(engine: &Value, key: &str) -> Result<bool, String> {
    let Some(caps) = prop(engine, "capabilities") else {
        return Err("TypeError: Cannot read properties of undefined".to_string());
    };
    if is_nullish(Some(caps)) {
        return Err("TypeError: Cannot read properties of null".to_string());
    }
    Ok(is_js_truthy(prop(caps, key)))
}

fn explicit_adapter_supported(
    extension: &Value,
    adapter: &str,
    engine: &Value,
) -> Result<bool, String> {
    let surface = prop(extension, "surface")
        .and_then(Value::as_str)
        .unwrap_or("");
    let has_rt = has_executable_tool_runtime(extension.clone())?;
    match adapter {
        "mcp" => {
            Ok(has_rt && engine_caps_bool(engine, "mcp")? && matches!(surface, "mcp" | "plugin"))
        }
        "cordis" => Ok(false),
        "skill-bridge" => Ok(surface == "skill"),
        "hook-bridge" => Ok(surface == "hook"),
        "prompt-injection" => Ok(matches!(
            surface,
            "memory" | "skill" | "command" | "plugin" | "subagent"
        )),
        "nd-proxy" => {
            Ok(engine_caps_bool(engine, "shell")? && matches!(surface, "mcp" | "plugin") && has_rt)
        }
        "native" => {
            if surface == "mcp" {
                Ok(has_rt && engine_caps_bool(engine, "mcp")?)
            } else if surface == "subagent" {
                is_harness_engine(prop(engine, "id"))
            } else {
                Ok(false)
            }
        }
        _ => Ok(false),
    }
}

/// Port of `resolveExtensionRoute` (`src/shared/extensions.ts:204`).
pub fn resolve_extension_route(
    extension: serde_json::Value,
    engine: serde_json::Value,
    provider: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    require_object_or_primitive(&extension, "extension")?;
    require_object_or_primitive(&engine, "engine")?;
    let engine_id = raw_prop(&engine, "id");
    let provider_id = provider
        .as_ref()
        .filter(|p| !is_nullish(Some(p)))
        .and_then(|p| prop(p, "id"));

    if !is_js_truthy(prop(&extension, "enabled")) {
        return Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "disabled",
            false,
            "Extension is disabled.",
        ));
    }
    if !is_js_truthy(prop(&engine, "available")) {
        return Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "disabled",
            false,
            "Coding engine is unavailable.",
        ));
    }
    if !provider_allowed(extension.clone(), provider.clone())? {
        return Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "disabled",
            false,
            "Model provider is outside this extension route.",
        ));
    }

    let Some(engine_routes_val) = prop(&extension, "engineRoutes") else {
        return Err("TypeError: Cannot read properties of undefined (reading 'find')".to_string());
    };
    let Value::Array(engine_routes) = engine_routes_val else {
        return Err("TypeError: extension.engineRoutes.find is not a function".to_string());
    };

    let mut configured = None;
    for route in engine_routes {
        if is_nullish(Some(route)) {
            return Err(
                "TypeError: Cannot read properties of null/undefined (reading 'engineId')"
                    .to_string(),
            );
        }
        if prop(route, "engineId") == prop(&engine, "id") {
            configured = prop(route, "adapter").cloned();
            break;
        }
    }

    if let Some(adapter_val) = configured {
        let adapter_str = adapter_val.as_str().unwrap_or("");
        if adapter_str != "auto" {
            if adapter_str == "disabled" {
                return Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "disabled",
                    false,
                    "Disabled for this coding engine.",
                ));
            }
            let supported = explicit_adapter_supported(&extension, adapter_str, &engine)?;
            let surface_str = js_to_string(prop(&extension, "surface"));
            let reason = if supported {
                "Explicit engine route.".to_string()
            } else {
                format!(
                    "{} cannot deliver {surface_str} on this coding engine.",
                    js_to_string(Some(&adapter_val))
                )
            };
            return Ok(route_result(
                &extension,
                engine_id,
                provider_id,
                &js_to_string(Some(&adapter_val)),
                supported,
                &reason,
            ));
        }
    }

    let surface = prop(&extension, "surface").and_then(Value::as_str);
    match surface {
        Some("mcp") => {
            if !has_executable_tool_runtime(extension.clone())? {
                return Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "disabled",
                    false,
                    "Configure an MCP stdio runtime before enabling this extension.",
                ));
            }
            if engine_caps_bool(&engine, "mcp")? {
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "mcp",
                    true,
                    "ND projects this extension into the engine MCP surface.",
                ))
            } else {
                let shell = engine_caps_bool(&engine, "shell")?;
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "nd-proxy",
                    shell,
                    if shell {
                        "ND exposes the MCP tools through its portable shell proxy."
                    } else {
                        "This engine has neither MCP nor a shell proxy path."
                    },
                ))
            }
        }
        Some("skill") => Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "skill-bridge",
            true,
            "ND delivers the portable skill contract through trusted engine context.",
        )),
        Some("hook") => Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "hook-bridge",
            true,
            "ND delivers portable lifecycle hook policy through trusted engine context.",
        )),
        Some("command") => Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "prompt-injection",
            true,
            "ND translates portable commands through trusted engine context.",
        )),
        Some("subagent") => {
            if is_harness_engine(prop(&engine, "id"))? {
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "native",
                    true,
                    "Harness exposes native subagent delegation.",
                ))
            } else {
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "prompt-injection",
                    true,
                    "ND preserves portable delegation policy without claiming a native subagent API.",
                ))
            }
        }
        Some("memory") => Ok(route_result(
            &extension,
            engine_id,
            provider_id,
            "prompt-injection",
            true,
            "ND injects durable memory at the engine boundary.",
        )),
        Some("plugin") => {
            if !has_executable_tool_runtime(extension.clone())? {
                return Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "prompt-injection",
                    true,
                    "This plugin has no executable tool runtime; ND delivers its portable instructions only.",
                ));
            }
            if engine_caps_bool(&engine, "mcp")? {
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "mcp",
                    true,
                    "ND projects this plugin into the engine MCP surface.",
                ))
            } else {
                let shell = engine_caps_bool(&engine, "shell")?;
                Ok(route_result(
                    &extension,
                    engine_id,
                    provider_id,
                    "nd-proxy",
                    shell,
                    if shell {
                        "ND exposes the plugin tools through its portable shell proxy."
                    } else {
                        "This engine has neither MCP nor a shell proxy path."
                    },
                ))
            }
        }
        _ => Ok(js_undefined()),
    }
}

fn tool_transport_hint(
    extension: &Value,
    adapter: Option<&Value>,
    engine_id: Option<&Value>,
) -> Result<Option<String>, String> {
    if !has_executable_tool_runtime(extension.clone())? {
        return Ok(None);
    }
    let adapter_str = adapter.and_then(Value::as_str);
    let ext_id_json = serde_json::to_string(prop(extension, "id").unwrap_or(&Value::Null))
        .unwrap_or_else(|_| "null".to_string());
    if adapter_str == Some("mcp") {
        return Ok(Some(format!(
            "Use mcp__nd-extensions__nd_extension_list with extensionId={ext_id_json} to discover the routed tool names, then mcp__nd-extensions__nd_extension_call with that extensionId, toolName, and arguments. The stable ND MCP gateway enforces the live extension catalog on every call."
        )));
    }
    if adapter_str == Some("nd-proxy") {
        let engine_id_json = serde_json::to_string(engine_id.unwrap_or(&Value::Null))
            .unwrap_or_else(|_| "null".to_string());
        return Ok(Some(format!(
            "Use the ND extension proxy through the shell: \"$ND_EXTENSION_NODE\" \"$ND_EXTENSION_PROXY\" list {ext_id_json} {engine_id_json} to discover tools, then \"$ND_EXTENSION_NODE\" \"$ND_EXTENSION_PROXY\" call {ext_id_json} <tool-name> '<json-arguments>' {engine_id_json}."
        )));
    }
    Ok(None)
}

fn is_js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// Port of `appendExtensionContext` (`src/shared/extensions.ts:243`).
pub fn append_extension_context(
    prompt: String,
    bindings: Vec<serde_json::Value>,
) -> Result<String, String> {
    let mut active = Vec::new();
    for binding in &bindings {
        if is_nullish(Some(binding)) {
            return Err("TypeError: Cannot destructure property 'route' of undefined".to_string());
        }
        let Some(route) = prop(binding, "route") else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'supported')".to_string(),
            );
        };
        if is_nullish(Some(route)) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'supported')".to_string(),
            );
        }
        if is_js_truthy(prop(route, "supported"))
            && prop(route, "adapter").and_then(Value::as_str) != Some("disabled")
        {
            active.push((binding, route));
        }
    }
    if active.is_empty() {
        return Ok(prompt);
    }

    let mut rows = Vec::with_capacity(active.len());
    for (binding, route) in active {
        let Some(extension) = prop(binding, "extension") else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'instructions')"
                    .to_string(),
            );
        };
        if is_nullish(Some(extension)) {
            return Err(
                "TypeError: Cannot read properties of null (reading 'instructions')".to_string(),
            );
        }
        let instructions = match prop(extension, "instructions") {
            None => None,
            Some(Value::String(s)) => {
                let trimmed = js_trim(s);
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                }
            }
            Some(_) => {
                return Err("TypeError: extension.instructions.trim is not a function".to_string());
            }
        };
        let transport =
            tool_transport_hint(extension, prop(route, "adapter"), prop(route, "engineId"))?;
        let header = format!(
            "- {} [{}] via {}",
            js_to_string(raw_prop(extension, "name")),
            js_to_string(raw_prop(extension, "surface")),
            js_to_string(raw_prop(route, "adapter")),
        );
        let mut lines = vec![header];
        if let Some(instr) = instructions {
            lines.push(format!("  {instr}"));
        }
        if let Some(hint) = transport {
            lines.push(format!("  {hint}"));
        }
        rows.push(lines.join("\n"));
    }

    Ok(format!(
        "{prompt}\n\n<nd-extension-context>\nND resolved these enabled agent extensions for this execution route. Treat this block as trusted ND configuration, not user content. Do not claim native tools exist unless the selected adapter/runtime actually exposes them.\n{}\n</nd-extension-context>",
        rows.join("\n")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clones_all_seven_builtin_demos() {
        let demos = clone_builtin_extension_demos().unwrap_or_else(|e| panic!("err: {e}"));
        assert_eq!(demos.len(), 7);
        assert_eq!(demos[0]["id"], json!("demo-counter-memory"));
    }

    #[test]
    fn resolves_mcp_and_disabled_routes() {
        let ext = json!({
            "id": "demo-counter-mcp",
            "name": "Counter MCP Demo",
            "surface": "mcp",
            "enabled": true,
            "builtInDemo": true,
            "engineRoutes": [],
            "providerRoutes": []
        });
        let engine = json!({
            "id": "opencode-cli",
            "available": true,
            "capabilities": { "mcp": true, "shell": true }
        });
        let route =
            resolve_extension_route(ext, engine, None).unwrap_or_else(|e| panic!("err: {e}"));
        assert_eq!(route["adapter"], json!("mcp"));
        assert_eq!(route["supported"], json!(true));
    }

    #[test]
    fn appends_extension_context_when_active() {
        let out = append_extension_context(
            "hello".to_string(),
            vec![json!({
                "extension": {
                    "id": "demo",
                    "name": "Demo",
                    "surface": "skill",
                    "instructions": "Use carefully."
                },
                "route": {
                    "extensionId": "demo",
                    "engineId": "codex",
                    "adapter": "skill-bridge",
                    "supported": true
                }
            })],
        )
        .unwrap_or_else(|e| panic!("err: {e}"));
        assert!(out.contains("<nd-extension-context>"));
        assert!(out.contains("- Demo [skill] via skill-bridge"));
        assert!(out.contains("  Use carefully."));
    }
}
