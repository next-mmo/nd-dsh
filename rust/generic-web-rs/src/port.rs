//! The Rust port of `src/main/engines/generic-web/`.

#![forbid(unsafe_code)]

/// Port of `isGenericWebEngineId` (`src/main/engines/generic-web/generic-web-configs.ts:144`).
///
/// Mirrors JS `id in GENERIC_WEB_CONFIGS` (including `Object.prototype` keys if any).
pub fn is_generic_web_engine_id(id: String) -> Result<bool, String> {
    Ok(matches!(
        id.as_str(),
        "aistudio-web"
            | "qwen-web"
            | "zai-web"
            | "mistral-web"
            | "perplexity-web"
            | "poe-web"
            | "arena-web"
            | "meta-web"
            | "duck-web"
            | "constructor"
            | "__defineGetter__"
            | "__defineSetter__"
            | "hasOwnProperty"
            | "__lookupGetter__"
            | "__lookupSetter__"
            | "isPrototypeOf"
            | "propertyIsEnumerable"
            | "toString"
            | "valueOf"
            | "__proto__"
            | "toLocaleString"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_generic_web_engine_ids() {
        assert!(is_generic_web_engine_id("aistudio-web".into()).unwrap());
        assert!(is_generic_web_engine_id("duck-web".into()).unwrap());
        assert!(!is_generic_web_engine_id("chatgpt-web".into()).unwrap());
        assert!(!is_generic_web_engine_id("unknown".into()).unwrap());
    }
}
