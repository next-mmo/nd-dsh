//! The Rust port of `src/shared/session-worktree.ts`.

#![forbid(unsafe_code)]

use crate::js;

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

/// Port of `sanitizeWorktreeSlug` (`src/shared/session-worktree.ts:62`).
pub fn sanitize_worktree_slug(input: String, max_length: Option<f64>) -> Result<String, String> {
    let max_len = max_length.unwrap_or(28.0);
    if max_len.is_nan() {
        return Ok("thread".to_string());
    }
    let limit = if max_len >= 4.0 {
        if max_len.is_infinite() {
            usize::MAX
        } else {
            max_len.floor() as usize
        }
    } else {
        4
    };
    let lower = input.to_lowercase();
    let mut normalized = String::new();
    let mut prev_dash = false;
    for ch in lower.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            normalized.push(ch);
            prev_dash = false;
        } else if !prev_dash && !normalized.is_empty() {
            normalized.push('-');
            prev_dash = true;
        }
    }
    let trimmed = normalized.trim_matches('-');
    let end = trimmed.len().min(limit);
    let sliced = trimmed[..end].trim_end_matches('-');
    Ok(if sliced.is_empty() {
        "thread".to_string()
    } else {
        sliced.to_string()
    })
}

/// Port of `formatSessionWorktreeBranch` (`src/shared/session-worktree.ts:73`).
pub fn format_session_worktree_branch(slug: String) -> Result<String, String> {
    let prefix = "nd-dsh/chat-";
    let trimmed = js_trim(&slug);
    let raw = trimmed.strip_prefix(prefix).unwrap_or(trimmed);
    let clean = sanitize_worktree_slug(raw.to_string(), Some(48.0))?;
    Ok(format!("{prefix}{clean}"))
}

/// Port of `shortWorktreeBranchLabel` (`src/shared/session-worktree.ts:81`).
pub fn short_worktree_branch_label(branch: String) -> Result<String, String> {
    let trimmed = js_trim(&branch);
    Ok(trimmed
        .strip_prefix("nd-dsh/")
        .unwrap_or(trimmed)
        .to_string())
}

fn js_parse_int_10(s: &str) -> Option<i64> {
    let s = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    let val: i64 = digits.parse().ok()?;
    Some(if neg { -val } else { val })
}

/// Port of `parseAheadBehind` (`src/shared/session-worktree.ts:89`).
pub fn parse_ahead_behind(stdout: String) -> Result<serde_json::Value, String> {
    let mut parts = js_trim(&stdout)
        .split(|c: char| c.is_whitespace() || c == '\u{FEFF}')
        .filter(|s| !s.is_empty());
    let behind = parts
        .next()
        .and_then(js_parse_int_10)
        .filter(|&n| n > 0)
        .unwrap_or(0);
    let ahead = parts
        .next()
        .and_then(js_parse_int_10)
        .filter(|&n| n > 0)
        .unwrap_or(0);
    Ok(serde_json::json!({ "behind": behind, "ahead": ahead }))
}

/// Port of `parsePorcelainCounts` (`src/shared/session-worktree.ts:99`).
pub fn parse_porcelain_counts(stdout: String) -> Result<serde_json::Value, String> {
    let mut dirty_count = 0_u64;
    let mut staged_count = 0_u64;
    let mut unstaged_count = 0_u64;
    let mut untracked_count = 0_u64;
    for raw_line in stdout.split('\n') {
        let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let mut units = raw_line.encode_utf16();
        let Some(x) = units.next() else {
            continue;
        };
        let Some(y) = units.next() else {
            continue;
        };
        dirty_count += 1;
        if x == b'?' as u16 && y == b'?' as u16 {
            untracked_count += 1;
            continue;
        }
        if x != b' ' as u16 && x != b'?' as u16 {
            staged_count += 1;
        }
        if y != b' ' as u16 && y != b'?' as u16 {
            unstaged_count += 1;
        }
    }
    let _ = js::number;
    Ok(serde_json::json!({
        "dirtyCount": dirty_count,
        "stagedCount": staged_count,
        "unstagedCount": unstaged_count,
        "untrackedCount": untracked_count,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_sanitizes_branches() {
        assert_eq!(
            sanitize_worktree_slug("Fix Bug #123!".into(), None).unwrap(),
            "fix-bug-123"
        );
        assert_eq!(
            sanitize_worktree_slug("___".into(), None).unwrap(),
            "thread"
        );
        assert_eq!(
            format_session_worktree_branch("nd-dsh/chat-My Feature".into()).unwrap(),
            "nd-dsh/chat-my-feature"
        );
        assert_eq!(
            short_worktree_branch_label("nd-dsh/chat-a".into()).unwrap(),
            "chat-a"
        );
    }

    #[test]
    fn parses_git_counts() {
        assert_eq!(
            parse_ahead_behind("2\t5\n".into()).unwrap(),
            serde_json::json!({ "behind": 2, "ahead": 5 })
        );
        assert_eq!(
            parse_porcelain_counts("M  a\n M b\n?? c\n".into()).unwrap(),
            serde_json::json!({ "dirtyCount": 3, "stagedCount": 1, "unstagedCount": 1, "untrackedCount": 1 })
        );
    }
}
