//! The Rust port of `src/shared/superagent-prototype.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Port of `toDshPosixPath` (`src/shared/superagent-prototype.ts:48`).
pub fn to_dsh_posix_path(value: String) -> Result<String, String> {
    let normalized = js_trim(&value).replace('\\', "/");
    let b = normalized.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        if b.len() == 2 {
            let trimmed = normalized.trim_end_matches('/');
            return Ok(if trimmed.is_empty() {
                "/".into()
            } else {
                trimmed.into()
            });
        }
        if b[2] == b'/' {
            let trimmed = normalized[2..].trim_end_matches('/');
            return Ok(if trimmed.is_empty() {
                "/".into()
            } else {
                trimmed.into()
            });
        }
    }
    let without_trailing = normalized.trim_end_matches('/');
    if without_trailing.starts_with('/') {
        return Ok(if without_trailing.is_empty() {
            "/".into()
        } else {
            without_trailing.into()
        });
    }
    if normalized.starts_with('/') {
        return Ok("/".into());
    }
    let quoted = serde_json::to_string(&value).unwrap_or_else(|_| "\"\"".into());
    Err(format!(
        "The DSH profile requires an absolute state directory, received {quoted}."
    ))
}

/// Port of `buildSuperagentProfilePatch` (`src/shared/superagent-prototype.ts:58`).
pub fn build_superagent_profile_patch(options: serde_json::Value) -> Result<String, String> {
    if options.is_null() || js::is_undefined(&options) {
        return Err("TypeError: Cannot read properties of null (reading 'stateDir')".to_string());
    }
    let o = options.as_object();
    let Some(sd_str) = o
        .and_then(|m| m.get("stateDir"))
        .and_then(serde_json::Value::as_str)
    else {
        return Err("TypeError: Cannot read properties of undefined (reading 'trim')".to_string());
    };
    let state_dir = serde_json::to_string(&to_dsh_posix_path(sd_str.to_string())?)
        .map_err(|e| e.to_string())?;
    let port = match o.and_then(|m| m.get("port")) {
        None => "undefined".to_string(),
        Some(v) if js::is_undefined(v) => "undefined".to_string(),
        Some(serde_json::Value::Null) => "null".to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Object(m)) if m.len() == 1 && m.contains_key("$num") => {
            m["$num"].as_str().unwrap_or("NaN").to_string()
        }
        Some(v) => v.to_string(),
    };
    Ok([
        "# Managed by ND-DSH for the Superagent prototype. Install/Repair rewrites this file.".to_string(),
        "- id: webserver".into(), "  config:".into(), "    host: 127.0.0.1".into(),
        format!("    port: {port}"), "- id: dsh-superagent".into(), "  config:".into(),
        format!("    stateDir: {state_dir}"),
        "# ND routes models through Harness pi-ai and keeps the native DeepSeek adapter opt-in.".into(),
        "- id: llm-pi-ai".into(), "  config:".into(),
        "    providers: !!js JSON.parse(process.env.ND_DSH_LLM_PROVIDERS_JSON ?? '{}')".into(),
        "- id: agent-default-model".into(), "  config:".into(),
        "    provider: !!js process.env.ND_DSH_DEFAULT_PROVIDER ?? ''".into(),
        "    model: !!js process.env.ND_DSH_DEFAULT_MODEL ?? ''".into(),
        "- id: llm-deepseek".into(),
        "  disabled: !!js process.env.ND_DSH_DEEPSEEK_ENABLED !== '1'".into(),
        "# The prototype has no ND settings surface, so the native DeepSeek account stack stays off.".into(),
        "- id: llm-deepseek-account".into(), "  disabled: true".into(),
        "- id: ui-settings-account".into(), "  disabled: true".into(),
        "- id: account-controller".into(), "  disabled: true".into(), String::new(),
    ].join("\n"))
}

/// Port of `parseSuperagentPanelUrl` (`src/shared/superagent-prototype.ts:91`).
pub fn parse_superagent_panel_url(output: String) -> Result<Option<String>, String> {
    let Some(idx) = output.find("dsh web:") else {
        return Ok(None);
    };
    let mut rest = &output[idx + 8..];
    rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let token: String = rest
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '\u{FEFF}')
        .collect();
    let lower = token.to_ascii_lowercase();
    let after_scheme = if let Some(r) = lower.strip_prefix("http://") {
        r
    } else if let Some(r) = lower.strip_prefix("https://") {
        r
    } else {
        return Ok(None);
    };
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        host_port
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if !matches!(host, "127.0.0.1" | "localhost" | "::1" | "0:0:0:0:0:0:0:1") {
        return Ok(None);
    }
    let path_idx = token.find("://").map(|p| p + 3).unwrap_or(0);
    let has_slash = token[path_idx..].contains('/');
    Ok(Some(if has_slash {
        token
    } else {
        format!("{token}/")
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_paths_and_parses_panel_url() {
        assert_eq!(
            to_dsh_posix_path("C:\\Users\\nd\\state\\".into()).unwrap(),
            "/Users/nd/state"
        );
        assert_eq!(to_dsh_posix_path("C:\\".into()).unwrap(), "/");
        assert!(to_dsh_posix_path("relative".into()).is_err());
        assert_eq!(
            parse_superagent_panel_url("dsh web: http://127.0.0.1:3082/ui".into()).unwrap(),
            Some("http://127.0.0.1:3082/ui".into())
        );
    }
}
