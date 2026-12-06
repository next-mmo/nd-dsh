//! The Rust port of `src/shared/nd-translate.ts`.

#![forbid(unsafe_code)]

use crate::utf16;

/// Port of `isBrowserTranslateProvider` (`src/shared/nd-translate.ts:15`).
pub fn is_browser_translate_provider(provider: String) -> Result<bool, String> {
    Ok(matches!(provider.as_str(), "google" | "chatgpt" | "gemini"))
}

/// Port of `isLlmProvider` (`src/shared/nd-translate.ts:19`).
pub fn is_llm_provider(provider: String) -> Result<bool, String> {
    Ok(provider.starts_with("llm:") && provider.len() > 4)
}

/// Port of `llmProviderId` (`src/shared/nd-translate.ts:23`).
pub fn llm_provider_id(provider: String) -> Result<Vec<u16>, String> {
    let units = utf16::units(&provider);
    Ok(units[4.min(units.len())..].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_translate_providers() {
        assert!(is_browser_translate_provider("google".into()).unwrap());
        assert!(is_llm_provider("llm:openai".into()).unwrap());
        assert_eq!(
            llm_provider_id("llm:openai".into()).unwrap(),
            utf16::units("openai")
        );
    }
}
