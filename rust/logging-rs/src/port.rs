//! The Rust port of `src/main/logging/`.

#![forbid(unsafe_code)]

use std::borrow::Cow;

fn is_js_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_word_boundary(bytes: &[u8], pos: usize) -> bool {
    let before = pos > 0 && is_js_word_byte(bytes[pos - 1]);
    let after = pos < bytes.len() && is_js_word_byte(bytes[pos]);
    before != after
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

fn skip_js_whitespace(s: &str, mut idx: usize) -> usize {
    while let Some(ch) = s[idx..].chars().next() {
        if !is_js_whitespace(ch) {
            break;
        }
        idx += ch.len_utf8();
    }
    idx
}

fn rewrite_matches<'a>(
    input: &'a str,
    mut try_match: impl FnMut(&'a str, usize) -> Option<(usize, &'a str, &'static str)>,
) -> Cow<'a, str> {
    let mut out: Option<String> = None;
    let mut last_emit = 0;
    let mut i = 0;
    while i < input.len() {
        if let Some((end, keep_prefix, replacement)) = try_match(input, i) {
            let buf = out.get_or_insert_with(|| String::with_capacity(input.len()));
            buf.push_str(&input[last_emit..i]);
            buf.push_str(keep_prefix);
            buf.push_str(replacement);
            last_emit = end;
            i = end;
            continue;
        }
        let Some(ch) = input[i..].chars().next() else {
            break;
        };
        i += ch.len_utf8();
    }
    match out {
        Some(mut buf) => {
            buf.push_str(&input[last_emit..]);
            Cow::Owned(buf)
        }
        None => Cow::Borrowed(input),
    }
}

fn is_sk_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn match_sk_key(input: &str, i: usize) -> Option<(usize, &str, &'static str)> {
    let bytes = input.as_bytes();
    if !is_word_boundary(bytes, i) || !bytes[i..].starts_with(b"sk-") || i + 19 > bytes.len() {
        return None;
    }
    if !bytes[i + 3..i + 11].iter().all(|&b| is_sk_byte(b)) {
        return None;
    }
    let mut end = i + 11;
    while end < bytes.len() && is_sk_byte(bytes[end]) {
        end += 1;
    }
    while end >= i + 19 && !is_word_boundary(bytes, end) {
        end -= 1;
    }
    (end >= i + 19 && is_word_boundary(bytes, end)).then_some((end, &input[i..i + 11], "…"))
}

fn is_bearer_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'+' | b'/' | b'=' | b'-')
}

fn match_bearer_token(input: &str, i: usize) -> Option<(usize, &str, &'static str)> {
    let bytes = input.as_bytes();
    if !is_word_boundary(bytes, i)
        || !bytes
            .get(i..i + 6)
            .is_some_and(|w| w.eq_ignore_ascii_case(b"Bearer"))
    {
        return None;
    }
    let ws_end = skip_js_whitespace(input, i + 6);
    if ws_end == i + 6 {
        return None;
    }
    let mut tok_end = ws_end;
    while tok_end < bytes.len() && is_bearer_token_byte(bytes[tok_end]) {
        tok_end += 1;
    }
    (tok_end - ws_end >= 12).then_some((tok_end, &input[i..ws_end], "[redacted]"))
}

fn has_env_secret_suffix(prefix: &[u8]) -> bool {
    prefix.ends_with(b"API_KEY")
        || prefix.ends_with(b"TOKEN")
        || prefix.ends_with(b"SECRET")
        || prefix.ends_with(b"PASSWORD")
}

fn scan_env_value(s: &str, start: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let quoted = bytes.get(start) == Some(&b'"');
    let mut idx = if quoted { start + 1 } else { start };
    let mut utf16_len = 0usize;
    while let Some(ch) = s[idx..].chars().next() {
        if is_js_whitespace(ch) || matches!(ch, '"' | '\'' | ',') {
            break;
        }
        utf16_len += ch.len_utf16();
        idx += ch.len_utf8();
    }
    if utf16_len < 6 {
        return None;
    }
    if !quoted {
        Some(idx)
    } else if bytes.get(idx) == Some(&b'"') {
        Some(idx + 1)
    } else {
        None
    }
}

fn match_env_assignment(input: &str, i: usize) -> Option<(usize, &str, &'static str)> {
    let bytes = input.as_bytes();
    if !is_word_boundary(bytes, i) {
        return None;
    }
    let mut key_end = i;
    while key_end < bytes.len()
        && (bytes[key_end].is_ascii_uppercase()
            || bytes[key_end].is_ascii_digit()
            || bytes[key_end] == b'_')
    {
        key_end += 1;
    }
    if key_end == i || !has_env_secret_suffix(&bytes[i..key_end]) {
        return None;
    }
    let eq_pos = skip_js_whitespace(input, key_end);
    if !matches!(bytes.get(eq_pos), Some(b'=' | b':')) {
        return None;
    }
    let val_start = skip_js_whitespace(input, eq_pos + 1);
    let end = scan_env_value(input, val_start)?;
    Some((end, &input[i..val_start], "[redacted]"))
}

const JSON_SECRET_KEYS: [&[u8]; 5] = [
    b"apiKey",
    b"api_key",
    b"accessToken",
    b"refreshToken",
    b"clientSecret",
];

fn match_json_secret(input: &str, i: usize) -> Option<(usize, &str, &'static str)> {
    let bytes = input.as_bytes();
    if !is_word_boundary(bytes, i) {
        return None;
    }
    let matched_key = JSON_SECRET_KEYS.iter().find(|key| {
        bytes
            .get(i..i + key.len())
            .is_some_and(|w| w.eq_ignore_ascii_case(key))
    })?;
    let after_key = i + matched_key.len();
    if bytes.get(after_key) != Some(&b'"') {
        return None;
    }
    let colon_pos = skip_js_whitespace(input, after_key + 1);
    if bytes.get(colon_pos) != Some(&b':') {
        return None;
    }
    let open_quote = skip_js_whitespace(input, colon_pos + 1);
    if bytes.get(open_quote) != Some(&b'"') {
        return None;
    }
    let val_start = open_quote + 1;
    let mut idx = val_start;
    let mut utf16_len = 0usize;
    while let Some(ch) = input[idx..].chars().next() {
        if ch == '"' {
            break;
        }
        utf16_len += ch.len_utf16();
        idx += ch.len_utf8();
    }
    (utf16_len >= 6 && bytes.get(idx) == Some(&b'"')).then_some((
        idx + 1,
        &input[i..val_start],
        "[redacted]\"",
    ))
}

/// Port of `redactLogText` (`src/main/logging/log-file.ts:30`).
pub fn redact_log_text(value: String) -> Result<String, String> {
    let s1 = if value.contains("sk-") {
        rewrite_matches(&value, match_sk_key)
    } else {
        Cow::Borrowed(value.as_str())
    };
    let s2 = if s1
        .as_bytes()
        .windows(6)
        .any(|w| w.eq_ignore_ascii_case(b"bearer"))
    {
        rewrite_matches(&s1, match_bearer_token)
    } else {
        Cow::Borrowed(s1.as_ref())
    };
    let s3 = if s2.contains(['=', ':']) {
        rewrite_matches(&s2, match_env_assignment)
    } else {
        Cow::Borrowed(s2.as_ref())
    };
    let s4 = if s3.contains('"') && s3.contains(':') {
        rewrite_matches(&s3, match_json_secret)
    } else {
        Cow::Borrowed(s3.as_ref())
    };
    Ok(match s4 {
        Cow::Owned(owned) => owned,
        Cow::Borrowed(_) => match s3 {
            Cow::Owned(owned) => owned,
            Cow::Borrowed(_) => match s2 {
                Cow::Owned(owned) => owned,
                Cow::Borrowed(_) => match s1 {
                    Cow::Owned(owned) => owned,
                    Cow::Borrowed(_) => value,
                },
            },
        },
    })
}

fn is_win_sep(b: u8) -> bool {
    b == b'\\' || b == b'/'
}

fn win32_normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let bytes = path.as_bytes();
    let len = bytes.len();
    let mut device = String::new();
    let mut is_absolute = false;
    let mut root_end = 0usize;

    if is_win_sep(bytes[0]) {
        is_absolute = true;
        if len > 1 && is_win_sep(bytes[1]) {
            let mut j = 2;
            let mut last = j;
            while j < len && !is_win_sep(bytes[j]) {
                j += 1;
            }
            if j < len && j != last {
                let first_part = &path[last..j];
                while j < len && is_win_sep(bytes[j]) {
                    j += 1;
                }
                last = j;
                while j < len && !is_win_sep(bytes[j]) {
                    j += 1;
                }
                if j == len || j != last {
                    device = format!("\\\\{first_part}\\{}", &path[last..j]);
                    root_end = j;
                }
            }
        } else {
            root_end = 1;
        }
    } else if len > 1 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        device = path[..2].to_string();
        root_end = 2;
        if len > 2 && is_win_sep(bytes[2]) {
            is_absolute = true;
            root_end = 3;
        }
    }

    let mut stack: Vec<&str> = Vec::new();
    for seg in path[root_end..].split(['\\', '/']) {
        match seg {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|&s| s != "..") {
                    stack.pop();
                } else if !is_absolute {
                    stack.push("..");
                }
            }
            other => stack.push(other),
        }
    }
    let mut tail = stack.join("\\");

    if tail.is_empty() && !is_absolute {
        tail = ".".to_string();
    }
    if !is_absolute && device.is_empty() && (tail == ":" || tail.contains(":\\")) {
        tail = format!(".\\{tail}");
    }
    if !device.is_empty() {
        if is_absolute {
            format!("{device}\\{tail}")
        } else {
            format!("{device}{tail}")
        }
    } else if is_absolute {
        format!("\\{tail}")
    } else {
        tail
    }
}

fn posix_join_log_path(user_data: &str) -> String {
    let joined = if user_data.is_empty() {
        "logs/nd-dsh.log".to_string()
    } else {
        format!("{user_data}/logs/nd-dsh.log")
    };
    let is_absolute = joined.starts_with('/');
    let mut stack: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|&s| s != "..") {
                    stack.pop();
                } else if !is_absolute {
                    stack.push("..");
                }
            }
            other => stack.push(other),
        }
    }
    let tail = stack.join("/");
    if is_absolute {
        format!("/{tail}")
    } else if tail.is_empty() {
        ".".to_string()
    } else {
        tail
    }
}

/// Port of `logFilePathFor` (`src/main/logging/log-file.ts:197`).
pub fn log_file_path_for(user_data: String) -> Result<String, String> {
    if cfg!(windows) {
        let mut joined = if user_data.is_empty() {
            "logs\\nd-dsh.log".to_string()
        } else {
            format!("{user_data}\\logs\\nd-dsh.log")
        };
        let bytes = user_data.as_bytes();
        let is_unc_start = bytes.len() >= 3
            && is_win_sep(bytes[0])
            && is_win_sep(bytes[1])
            && !is_win_sep(bytes[2]);
        if !user_data.is_empty() && !is_unc_start {
            let leading_seps = joined.bytes().take_while(|&b| is_win_sep(b)).count();
            if leading_seps >= 2 {
                joined = format!("\\{}", &joined[leading_seps..]);
            }
        }
        Ok(win32_normalize(&joined))
    } else {
        Ok(posix_join_log_path(&user_data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_sk_bearer_env_and_json_secrets() {
        assert_eq!(
            redact_log_text("using sk-abc12345XYZ9876543210 for the request".to_string()),
            Ok("using sk-abc12345… for the request".to_string())
        );
        assert_eq!(
            redact_log_text("Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6".to_string()),
            Ok("Authorization: Bearer [redacted]".to_string())
        );
        assert_eq!(
            redact_log_text("DEEPSEEK_API_KEY=dummysecretvalue".to_string()),
            Ok("DEEPSEEK_API_KEY=[redacted]".to_string())
        );
        assert_eq!(
            redact_log_text("{\"apiKey\":\"dummy-secret-value\",\"model\":\"m\"}".to_string()),
            Ok("{\"apiKey\":\"[redacted]\",\"model\":\"m\"}".to_string())
        );
    }

    #[test]
    fn leaves_unmatched_or_non_ascii_word_boundaries_alone() {
        assert_eq!(
            redact_log_text("MY_SECRET=\"unclosed".to_string()),
            Ok("MY_SECRET=\"unclosed".to_string())
        );
        assert_eq!(
            redact_log_text("sk-short12_abc".to_string()),
            Ok("sk-short12_abc".to_string())
        );
        assert_eq!(
            redact_log_text("bearer \u{212a}earer".to_string()),
            Ok("bearer \u{212a}earer".to_string())
        );
    }

    #[test]
    fn builds_log_file_paths() {
        if cfg!(windows) {
            assert_eq!(
                log_file_path_for(String::new()),
                Ok("logs\\nd-dsh.log".to_string())
            );
            assert_eq!(
                log_file_path_for(":".to_string()),
                Ok(".\\:\\logs\\nd-dsh.log".to_string())
            );
            assert_eq!(
                log_file_path_for("foo:".to_string()),
                Ok(".\\foo:\\logs\\nd-dsh.log".to_string())
            );
            assert_eq!(
                log_file_path_for("./x/**/*.json:".to_string()),
                Ok(".\\x\\**\\*.json:\\logs\\nd-dsh.log".to_string())
            );
            assert_eq!(
                log_file_path_for("C:\\Users\\demo".to_string()),
                Ok("C:\\Users\\demo\\logs\\nd-dsh.log".to_string())
            );
            assert_eq!(
                log_file_path_for("//server/share/dir".to_string()),
                Ok("\\\\server\\share\\dir\\logs\\nd-dsh.log".to_string())
            );
        }
    }
}
