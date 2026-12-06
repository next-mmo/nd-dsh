//! The Rust port of `src/shared/structured-output.ts`.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::{Map, Value, json};
use std::collections::HashSet;

fn is_js_ws(ch: char) -> bool {
    ch.is_whitespace() || ch == '\u{FEFF}'
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn is_truthy(v: Option<&Value>) -> bool {
    let Some(val) = v else {
        return false;
    };
    if js::is_undefined(val) {
        return false;
    }
    if let Some(n) = js::as_number(val) {
        return n != 0.0 && !n.is_nan();
    }
    match val {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

struct JsonMerger<'a> {
    src: &'a str,
    pos: usize,
    merge_keys: HashSet<String>,
    merged: usize,
}

impl<'a> JsonMerger<'a> {
    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn ws(&mut self) {
        while let Some(c) = self.peek() {
            if is_js_ws(c) {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, ch: char) -> Result<(), String> {
        self.ws();
        if self.peek() != Some(ch) {
            return Err(format!("Invalid structured JSON at position {}", self.pos));
        }
        self.pos += ch.len_utf8();
        Ok(())
    }

    fn string(&mut self) -> Result<String, String> {
        self.ws();
        let start = self.pos;
        self.expect('"')?;
        while let Some(c) = self.peek() {
            self.pos += c.len_utf8();
            if c == '\\' {
                if let Some(esc) = self.peek() {
                    self.pos += esc.len_utf8();
                }
            } else if c == '"' {
                return serde_json::from_str::<String>(&self.src[start..self.pos])
                    .map_err(|e| format!("SyntaxError: {e}"));
            }
        }
        Err("Unterminated string in structured JSON".to_string())
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > 128 {
            return Err("Structured JSON exceeds the nesting limit".to_string());
        }
        self.ws();
        match self.peek() {
            Some('"') => Ok(Value::String(self.string()?)),
            Some('[') => {
                self.pos += 1;
                let mut items = Vec::new();
                self.ws();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    if self.peek() == Some(']') {
                        self.pos += 1;
                        return Ok(Value::Array(items));
                    }
                    self.expect(',')?;
                }
            }
            Some('{') => {
                self.pos += 1;
                let mut obj: Map<String, Value> = Map::new();
                self.ws();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Ok(Value::Object(obj));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.expect(':')?;
                    let next = self.value(depth + 1)?;
                    if self.merge_keys.contains(&key)
                        && let Some(Value::Array(prev)) = obj.get_mut(&key)
                        && let Value::Array(next_arr) = next
                    {
                        prev.extend(next_arr);
                        self.merged += 1;
                    } else {
                        obj.insert(key, next);
                    }
                    self.ws();
                    if self.peek() == Some('}') {
                        self.pos += 1;
                        return Ok(Value::Object(obj));
                    }
                    self.expect(',')?;
                }
            }
            _ => {
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if is_js_ws(c) || matches!(c, ',' | '}' | ']') {
                        break;
                    }
                    self.pos += c.len_utf8();
                }
                if start == self.pos {
                    return Err(format!("Invalid structured JSON at position {}", self.pos));
                }
                serde_json::from_str::<Value>(&self.src[start..self.pos])
                    .map_err(|e| format!("SyntaxError: {e}"))
            }
        }
    }
}

/// Port of `mergeRepeatedArrayKeys` (`src/shared/structured-output.ts:25`).
pub fn merge_repeated_array_keys(json: String, keys: Vec<String>) -> Result<Value, String> {
    if json.encode_utf16().count() > 2_000_000 {
        return Err("Structured JSON exceeds the size limit".to_string());
    }
    let mut parser = JsonMerger {
        src: &json,
        pos: 0,
        merge_keys: keys.into_iter().collect(),
        merged: 0,
    };
    let result = parser.value(0)?;
    parser.ws();
    let pos = parser.pos;
    let merged = parser.merged;
    if pos != json.len() {
        return Err(format!("Invalid structured JSON at position {pos}"));
    }
    let out_json = if merged > 0 {
        serde_json::to_string(&result).map_err(|e| e.to_string())?
    } else {
        json
    };
    Ok(json!({ "json": out_json, "merged": merged }))
}

fn parse_tagged_body(raw: &str, repeated_keys: &[&str]) -> Option<Value> {
    let mut body = trim_js(raw);
    if body.starts_with("```") {
        let mut inner = &body[3..];
        if inner
            .get(..4)
            .is_some_and(|p| p.eq_ignore_ascii_case("json"))
        {
            inner = &inner[4..];
        }
        inner = inner.trim_start_matches(is_js_ws);
        if let Some(stripped) = inner.strip_suffix("```") {
            inner = stripped.trim_end_matches(is_js_ws);
        }
        body = trim_js(inner);
    }
    let keys = repeated_keys.iter().map(|s| (*s).to_string()).collect();
    let merged = merge_repeated_array_keys(body.to_string(), keys).ok()?;
    let merged_json = merged.get("json")?.as_str()?;
    serde_json::from_str::<Value>(merged_json).ok()
}

fn skip_js_ws(s: &str) -> &str {
    s.trim_start_matches(is_js_ws)
}

fn match_word_ci<'a>(s: &'a str, words: &[&str]) -> Option<&'a str> {
    for w in words {
        if s.get(..w.len()).is_some_and(|p| p.eq_ignore_ascii_case(w)) {
            return Some(&s[w.len()..]);
        }
    }
    None
}

fn is_label_punct(c: char) -> bool {
    matches!(c, ':' | '.' | '\u{2014}' | '\u{2013}' | '-')
}

fn match_reasoning_label(text: &str) -> Option<usize> {
    // Variant 1: ^(\*\*|__)\s*(reasoning|thinking)\s*[:.\u2014\u2013-]?\s*(\*\*|__)\s*[:.\u2014\u2013-]?\s*
    if let Some(after_open) = text.strip_prefix("**").or_else(|| text.strip_prefix("__")) {
        let s = skip_js_ws(after_open);
        if let Some(after_word) = match_word_ci(s, &["reasoning", "thinking"]) {
            let mut s = skip_js_ws(after_word);
            if let Some(first) = s.chars().next()
                && is_label_punct(first)
            {
                s = &s[first.len_utf8()..];
            }
            s = skip_js_ws(s);
            if let Some(after_close) = s.strip_prefix("**").or_else(|| s.strip_prefix("__")) {
                let mut s = skip_js_ws(after_close);
                if let Some(first) = s.chars().next()
                    && is_label_punct(first)
                {
                    s = &s[first.len_utf8()..];
                }
                let s = skip_js_ws(s);
                return Some(text.len() - s.len());
            }
        }
    }
    // Variant 2: ^#{1,6}\s+(reasoning|thinking)\s*[:.\u2014\u2013-]?\s*
    let hashes = text.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) {
        let after_hashes = &text[hashes..];
        let s = skip_js_ws(after_hashes);
        if s.len() < after_hashes.len()
            && let Some(after_word) = match_word_ci(s, &["reasoning", "thinking"])
        {
            let mut s = skip_js_ws(after_word);
            if let Some(first) = s.chars().next()
                && is_label_punct(first)
            {
                s = &s[first.len_utf8()..];
            }
            let s = skip_js_ws(s);
            return Some(text.len() - s.len());
        }
    }
    // Variant 3: ^(reasoning|thinking)\s*[:.\u2014\u2013-]\s*
    if let Some(after_word) = match_word_ci(text, &["reasoning", "thinking"]) {
        let s = skip_js_ws(after_word);
        if let Some(first) = s.chars().next()
            && is_label_punct(first)
        {
            let s = skip_js_ws(&s[first.len_utf8()..]);
            return Some(text.len() - s.len());
        }
    }
    None
}

fn find_blank_line_break(body: &str) -> Option<usize> {
    let bytes = body.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            let mut j = i + 1;
            while j < bytes.len() && matches!(bytes[j], b' ' | b'\t') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'\n' {
                return Some(i);
            }
        }
    }
    None
}

fn split_reasoning_lead(text: &str, preamble: bool) -> (Option<String>, String) {
    let Some(match_len) = match_reasoning_label(text) else {
        return (None, text.to_string());
    };
    let body = &text[match_len..];
    if preamble {
        return (Some(trim_js(body).to_string()), String::new());
    }
    match find_blank_line_break(body) {
        None => (Some(trim_js(body).to_string()), String::new()),
        Some(idx) => (
            Some(trim_js(&body[..idx]).to_string()),
            trim_js(&body[idx..]).to_string(),
        ),
    }
}

fn push_text(segments: &mut Vec<Value>, chunk: &str, preamble: bool) {
    let trimmed = trim_js(chunk);
    if trimmed.is_empty() {
        return;
    }
    let (reasoning, rest) = split_reasoning_lead(trimmed, preamble);
    if let Some(r) = reasoning {
        segments.push(json!({ "kind": "reasoning", "text": r }));
        if !rest.is_empty() {
            segments.push(json!({ "kind": "text", "text": rest }));
        }
        return;
    }
    segments.push(json!({ "kind": "text", "text": trimmed }));
}

fn find_next_tagged_block(
    text: &str,
    mut from: usize,
) -> Option<(usize, usize, usize, usize, bool)> {
    const OPEN_REVIEW: &str = "<nd-dsh-review>";
    const CLOSE_REVIEW: &str = "</nd-dsh-review>";
    const OPEN_PLAN: &str = "<nd-dsh-plan>";
    const CLOSE_PLAN: &str = "</nd-dsh-plan>";

    while from < text.len() {
        let nr = text[from..].find(OPEN_REVIEW).map(|i| (from + i, true));
        let np = text[from..].find(OPEN_PLAN).map(|i| (from + i, false));
        let next = match (nr, np) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
            (a, b) => a.or(b),
        };
        let (open_idx, is_review) = next?;
        let (open_len, close_tag) = if is_review {
            (OPEN_REVIEW.len(), CLOSE_REVIEW)
        } else {
            (OPEN_PLAN.len(), CLOSE_PLAN)
        };
        let body_start = open_idx + open_len;
        if let Some(rel_close) = text[body_start..].find(close_tag) {
            let close_start = body_start + rel_close;
            return Some((
                open_idx,
                body_start,
                close_start,
                close_start + close_tag.len(),
                is_review,
            ));
        }
        from = body_start;
    }
    None
}

fn push_tagged_block(segments: &mut Vec<Value>, raw_body: &str, is_review: bool) {
    let body = trim_js(raw_body);
    if is_review {
        if let Some(rev) = parse_tagged_body(body, &[])
            && matches!(
                rev.get("verdict").and_then(Value::as_str),
                Some("pass" | "fail")
            )
            && rev.get("summary").is_some_and(Value::is_string)
        {
            segments.push(json!({ "kind": "review", "review": rev }));
            return;
        }
    } else if let Some(plan) = parse_tagged_body(body, &["milestones", "tasks"])
        && is_truthy(plan.get("goal").and_then(|g| g.get("title")))
        && plan
            .get("milestones")
            .and_then(Value::as_array)
            .is_some_and(|m| !m.is_empty())
    {
        segments.push(json!({ "kind": "plan", "plan": plan }));
        return;
    }
    push_text(segments, body, false);
}

/// Port of `splitAssistantSegments` (`src/shared/structured-output.ts:148`).
pub fn split_assistant_segments(text: String) -> Result<Vec<Value>, String> {
    let mut segments = Vec::new();
    let mut cursor = 0usize;

    while let Some((open_idx, body_start, close_start, close_end, is_review)) =
        find_next_tagged_block(&text, cursor)
    {
        push_text(&mut segments, &text[cursor..open_idx], true);
        cursor = close_end;
        push_tagged_block(&mut segments, &text[body_start..close_start], is_review);
    }

    push_text(&mut segments, &text[cursor..], false);
    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_repeated_array_keys_and_splits_segments() {
        let out = merge_repeated_array_keys(
            r#"{"milestones":[{"id":1}],"x":2,"milestones":[{"id":3}]}"#.into(),
            vec!["milestones".into()],
        )
        .unwrap();
        assert_eq!(out["merged"], 1);
        assert!(
            out["json"]
                .as_str()
                .unwrap()
                .contains("[{\"id\":1},{\"id\":3}]")
        );

        let segs = split_assistant_segments(
            "Reasoning: concise check\n<nd-dsh-review>\n```json\n{\"verdict\":\"pass\",\"summary\":\"ok\"}\n```\n</nd-dsh-review>\nDone.".into(),
        )
        .unwrap();
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0]["kind"], "reasoning");
        assert_eq!(segs[1]["kind"], "review");
        assert_eq!(segs[2]["kind"], "text");
    }
}
