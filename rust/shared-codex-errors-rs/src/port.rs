//! The Rust port of `src/shared/codex-errors.ts`.

#![forbid(unsafe_code)]

const SUFFIX: &str = "model is not supported when using Codex with a ChatGPT account";
const PHRASE: &str = "not available with a ChatGPT account";

fn ci_eq(c: char, b: u8) -> bool {
    if c.is_ascii() {
        (c as u8).eq_ignore_ascii_case(&b)
    } else {
        b.eq_ignore_ascii_case(&b's') && c == '\u{017F}'
    }
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    let chars: Vec<char> = haystack.chars().collect();
    let target: Vec<u8> = needle.bytes().collect();
    chars
        .windows(target.len())
        .any(|w| w.iter().zip(&target).all(|(&c, &b)| ci_eq(c, b)))
}

fn starts_ci(s: &str, needle: &str) -> bool {
    let mut it = s.chars();
    needle
        .bytes()
        .all(|b| it.next().is_some_and(|c| ci_eq(c, b)))
}

fn find_mismatch(msg: &str) -> Option<&str> {
    let is_q = |c: char| matches!(c, '\'' | '"' | '`');
    let pos: Vec<(usize, char)> = msg.char_indices().collect();
    for (i, &(bp, ch)) in pos.iter().enumerate() {
        if !is_q(ch) {
            continue;
        }
        let mut j = i + 1;
        while j < pos.len() && !is_q(pos[j].1) {
            j += 1;
        }
        if j <= i + 1 || j >= pos.len() {
            continue;
        }
        let mut k = j + 1;
        while k < pos.len() && (pos[k].1.is_whitespace() || pos[k].1 == '\u{FEFF}') {
            k += 1;
        }
        if k > j + 1 && k < pos.len() && starts_ci(&msg[pos[k].0..], SUFFIX) {
            return Some(&msg[bp + ch.len_utf8()..pos[j].0]);
        }
    }
    None
}

/// Port of `codexChatGptModelMismatch` (`src/shared/codex-errors.ts:15`).
pub fn codex_chat_gpt_model_mismatch(message: String) -> Result<Option<serde_json::Value>, String> {
    Ok(find_mismatch(&message).map(|model| serde_json::json!({ "model": model })))
}

/// Port of `isCodexChatGptModelMismatch` (`src/shared/codex-errors.ts:22`).
pub fn is_codex_chat_gpt_model_mismatch(message: String) -> Result<bool, String> {
    Ok(find_mismatch(&message).is_some() || contains_ci(&message, PHRASE))
}

/// Port of `normalizeCodexFailure` (`src/shared/codex-errors.ts:30`).
pub fn normalize_codex_failure(message: String) -> Result<String, String> {
    let Some(m) = find_mismatch(&message) else {
        return Ok(message);
    };
    Ok(if m.is_empty() {
        "The selected Codex model is not available with a ChatGPT account. Choose a supported Codex model, or use API-key authentication.".into()
    } else {
        format!(
            "Codex model “{m}” is not available with a ChatGPT account. Choose a supported Codex model, or use API-key authentication."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_codex_mismatch() {
        let raw =
            "Error: 'gpt-5-codex'  model is not supported when using Codex with a ChatGPT account.";
        assert_eq!(
            codex_chat_gpt_model_mismatch(raw.into()).unwrap(),
            Some(serde_json::json!({ "model": "gpt-5-codex" }))
        );
        let norm = normalize_codex_failure(raw.into()).unwrap();
        assert!(is_codex_chat_gpt_model_mismatch(norm).unwrap());
    }
}
