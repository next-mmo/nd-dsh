//! The Rust port of `src/shared/skill-compose.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

/// Port of `prependSkillDraft` (`src/shared/skill-compose.ts:7`).
pub fn prepend_skill_draft(current: String, request: String) -> Result<String, String> {
    if current.trim_matches(is_js_whitespace).is_empty() {
        Ok(request)
    } else {
        Ok(format!("{request}\n\n{current}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepends_when_non_empty() {
        assert_eq!(
            prepend_skill_draft("".into(), "/fix".into()).unwrap(),
            "/fix"
        );
        assert_eq!(
            prepend_skill_draft("   \t\n".into(), "/fix".into()).unwrap(),
            "/fix"
        );
        assert_eq!(
            prepend_skill_draft("please check".into(), "/fix".into()).unwrap(),
            "/fix\n\nplease check"
        );
    }
}
