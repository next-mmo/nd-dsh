//! The Rust port of `src/shared/router.ts`.

#![forbid(unsafe_code)]

/// Port of `isRouterWebProviderKind` (`src/shared/router.ts:82`).
pub fn is_router_web_provider_kind(kind: String) -> Result<bool, String> {
    Ok(matches!(
        kind.as_str(),
        "chatgpt-web"
            | "gemini-web"
            | "aistudio-web"
            | "deepseek-web"
            | "grok-web"
            | "qwen-web"
            | "zai-web"
            | "mistral-web"
            | "perplexity-web"
            | "poe-web"
            | "arena-web"
            | "meta-web"
            | "duck-web"
    ))
}

/// Port of `isRouterCliProviderKind` (`src/shared/router.ts:117`).
pub fn is_router_cli_provider_kind(kind: String) -> Result<bool, String> {
    Ok(matches!(
        kind.as_str(),
        "antigravity"
            | "gemini-cli"
            | "qoder"
            | "codex-cli"
            | "claude-code-cli"
            | "pi-coding"
            | "zcode-cli"
            | "cursor-cli"
            | "opencode-cli"
            | "goose-cli"
            | "hermes-cli"
            | "jcode-cli"
            | "minimax-cli"
            | "trae-cli"
    ))
}

/// Port of `isRouterTtsProviderKind` (`src/shared/router.ts:203`).
pub fn is_router_tts_provider_kind(kind: String) -> Result<bool, String> {
    Ok(kind == "edge-tts")
}

/// Port of `isRouterFreeApiKind` (`src/shared/router.ts:207`).
pub fn is_router_free_api_kind(kind: String) -> Result<bool, String> {
    Ok(matches!(
        kind.as_str(),
        "pollinations" | "ovh-kepler" | "free-ai" | "kilo-gateway" | "free-gemini-api"
    ))
}

/// Port of `providerCategory` (`src/shared/router.ts:211`).
pub fn provider_category(kind: String) -> Result<String, String> {
    if is_router_tts_provider_kind(kind.clone())? {
        return Ok("tts".into());
    }
    if is_router_web_provider_kind(kind.clone())? {
        return Ok("web".into());
    }
    if is_router_cli_provider_kind(kind)? {
        return Ok("cli".into());
    }
    Ok("api".into())
}

/// Port of `providerAuthMode` (`src/shared/router.ts:218`).
pub fn provider_auth_mode(kind: String) -> Result<String, String> {
    if is_router_free_api_kind(kind.clone())? || is_router_tts_provider_kind(kind.clone())? {
        return Ok("none".into());
    }
    if is_router_web_provider_kind(kind.clone())? {
        return Ok("browser".into());
    }
    if is_router_cli_provider_kind(kind)? {
        return Ok("cli".into());
    }
    Ok("api-key".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_providers() {
        assert_eq!(provider_category("chatgpt-web".into()).unwrap(), "web");
        assert_eq!(provider_auth_mode("pollinations".into()).unwrap(), "none");
        assert_eq!(provider_auth_mode("codex-cli".into()).unwrap(), "cli");
        assert_eq!(provider_auth_mode("openai".into()).unwrap(), "api-key");
    }
}
