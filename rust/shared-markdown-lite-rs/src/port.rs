//! The Rust port of `src/shared/markdown-lite.ts`.

#![forbid(unsafe_code)]

use crate::utf16;

fn is_js_ws_char(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws_char)
}

fn is_ascii_word(u: u16) -> bool {
    let b = u as u8;
    u <= 0x7f && (b.is_ascii_alphanumeric() || b == b'_')
}

fn is_js_ws_unit(u: u16) -> bool {
    char::from_u32(u as u32).is_some_and(is_js_ws_char)
}

fn is_js_line_term(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn starts_with_units(haystack: &[u16], pos: usize, ascii: &str) -> bool {
    let bytes = ascii.as_bytes();
    if pos + bytes.len() > haystack.len() {
        return false;
    }
    haystack[pos..pos + bytes.len()]
        .iter()
        .zip(bytes)
        .all(|(&u, &b)| u == b as u16)
}

fn scan_url_scheme(units: &[u16], pos: usize, allow_data_blob: bool) -> Option<usize> {
    if starts_with_units(units, pos, "https://") {
        return Some(pos + 8);
    }
    if starts_with_units(units, pos, "http://") {
        return Some(pos + 7);
    }
    if allow_data_blob && starts_with_units(units, pos, "data:image/") {
        return Some(pos + 11);
    }
    if allow_data_blob && starts_with_units(units, pos, "blob:") {
        return Some(pos + 5);
    }
    None
}

fn scan_paren_url(units: &[u16], pos: usize, allow_data_blob: bool) -> Option<usize> {
    let mut cur = scan_url_scheme(units, pos, allow_data_blob)?;
    let start_body = cur;
    while cur < units.len() && !is_js_ws_unit(units[cur]) && units[cur] != b')' as u16 {
        cur += 1;
    }
    (cur > start_body).then_some(cur)
}

fn scan_bracket_text(units: &[u16], mut pos: usize, allow_empty: bool) -> Option<usize> {
    let start = pos;
    while pos < units.len() && units[pos] != b']' as u16 && units[pos] != b'\n' as u16 {
        pos += 1;
    }
    if pos >= units.len() || units[pos] != b']' as u16 {
        return None;
    }
    if !allow_empty && pos == start {
        return None;
    }
    Some(pos)
}

fn link_at(units: &[u16], cursor: usize) -> Option<(usize, serde_json::Value)> {
    let ch = units[cursor];
    if ch == b'[' as u16 {
        if starts_with_units(units, cursor, "[![")
            && let Some(alt_end) = scan_bracket_text(units, cursor + 3, true)
            && alt_end + 1 < units.len()
            && units[alt_end + 1] == b'(' as u16
            && let Some(img_end) = scan_paren_url(units, alt_end + 2, true)
            && starts_with_units(units, img_end, ")](")
            && let Some(link_end) = scan_paren_url(units, img_end + 3, false)
            && link_end < units.len()
            && units[link_end] == b')' as u16
        {
            return Some((
                link_end + 1,
                serde_json::json!({
                    "kind": "image",
                    "alt": utf16::slice(units, cursor + 3, alt_end),
                    "url": utf16::slice(units, alt_end + 2, img_end),
                    "linkUrl": utf16::slice(units, img_end + 3, link_end),
                }),
            ));
        }
        if let Some(label_end) = scan_bracket_text(units, cursor + 1, false)
            && label_end + 1 < units.len()
            && units[label_end + 1] == b'(' as u16
            && let Some(url_end) = scan_paren_url(units, label_end + 2, false)
            && url_end < units.len()
            && units[url_end] == b')' as u16
        {
            return Some((
                url_end + 1,
                serde_json::json!({
                    "kind": "link",
                    "text": utf16::slice(units, cursor + 1, label_end),
                    "url": utf16::slice(units, label_end + 2, url_end),
                }),
            ));
        }
    } else if ch == b'!' as u16
        && cursor + 1 < units.len()
        && units[cursor + 1] == b'[' as u16
        && let Some(alt_end) = scan_bracket_text(units, cursor + 2, true)
        && alt_end + 1 < units.len()
        && units[alt_end + 1] == b'(' as u16
        && let Some(url_end) = scan_paren_url(units, alt_end + 2, true)
        && url_end < units.len()
        && units[url_end] == b')' as u16
    {
        return Some((
            url_end + 1,
            serde_json::json!({
                "kind": "image",
                "alt": utf16::slice(units, cursor + 2, alt_end),
                "url": utf16::slice(units, alt_end + 2, url_end),
            }),
        ));
    } else if ch == b'h' as u16
        && let Some(mut cur) = scan_url_scheme(units, cursor, false)
    {
        let start_body = cur;
        while cur < units.len()
            && !is_js_ws_unit(units[cur])
            && !matches!(units[cur], 60 | 62 | 40 | 41)
        {
            cur += 1;
        }
        if cur > start_body {
            let mut end = cur;
            while end > cursor && matches!(units[end - 1], 46 | 44 | 33 | 63 | 59 | 58) {
                end -= 1;
            }
            if end > cursor {
                let url = utf16::slice(units, cursor, end);
                return Some((
                    end,
                    serde_json::json!({ "kind": "link", "text": url, "url": url }),
                ));
            }
        }
    }
    None
}

fn tokenize_emphasis(units: &[u16], out: &mut Vec<serde_json::Value>) {
    let mut cursor = 0;
    let mut i = 0;
    while i < units.len() {
        if starts_with_units(units, i, "**") && i + 2 < units.len() && units[i + 2] != b'*' as u16 {
            let mut end = i + 2;
            while end < units.len() && units[end] != b'*' as u16 {
                end += 1;
            }
            if starts_with_units(units, end, "**") {
                if i > cursor {
                    out.push(serde_json::json!({ "kind": "text", "text": utf16::slice(units, cursor, i) }));
                }
                out.push(
                    serde_json::json!({ "kind": "bold", "text": utf16::slice(units, i + 2, end) }),
                );
                cursor = end + 2;
                i = cursor;
                continue;
            }
        } else if units[i] == b'*' as u16
            && i + 1 < units.len()
            && units[i + 1] != b'*' as u16
            && !is_js_ws_unit(units[i + 1])
        {
            let mut end = i + 2;
            while end < units.len() && units[end] != b'*' as u16 {
                end += 1;
            }
            if end < units.len() && units[end] == b'*' as u16 {
                if i > cursor {
                    out.push(serde_json::json!({ "kind": "text", "text": utf16::slice(units, cursor, i) }));
                }
                out.push(serde_json::json!({ "kind": "italic", "text": utf16::slice(units, i + 1, end) }));
                cursor = end + 1;
                i = cursor;
                continue;
            }
        }
        i += 1;
    }
    if cursor < units.len() {
        out.push(
            serde_json::json!({ "kind": "text", "text": utf16::slice(units, cursor, units.len()) }),
        );
    }
}

/// Port of `tokenizeInline` (`src/shared/markdown-lite.ts:96`).
pub fn tokenize_inline(text: String) -> Result<Vec<serde_json::Value>, String> {
    let units = utf16::units(&text);
    let mut tokens = Vec::new();
    let mut cursor = 0;
    let mut text_start = 0;
    while cursor < units.len() {
        if units[cursor] == b'`' as u16
            && let Some(end) = utf16::index_of(&units, &[b'`' as u16], cursor + 1)
        {
            if text_start < cursor {
                tokenize_emphasis(&units[text_start..cursor], &mut tokens);
            }
            tokens.push(serde_json::json!({
                "kind": "code",
                "text": utf16::slice(&units, cursor + 1, end),
            }));
            cursor = end + 1;
            text_start = cursor;
            continue;
        }
        if let Some((end, tok)) = link_at(&units, cursor) {
            if text_start < cursor {
                tokenize_emphasis(&units[text_start..cursor], &mut tokens);
            }
            tokens.push(tok);
            cursor = end;
            text_start = cursor;
            continue;
        }
        cursor += 1;
    }
    if text_start < units.len() {
        tokenize_emphasis(&units[text_start..units.len()], &mut tokens);
    }
    if tokens.is_empty() {
        tokens.push(serde_json::json!({ "kind": "text", "text": text }));
    }
    Ok(tokens)
}

fn match_fence_open(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix("```")?;
    let lang_end = rest
        .char_indices()
        .find(|&(_, c)| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(rest.len(), |(idx, _)| idx);
    let (lang, tail) = rest.split_at(lang_end);
    tail.chars().all(is_js_ws_char).then_some(lang)
}

fn match_heading(trimmed: &str) -> Option<(usize, &str)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if !(1..=3).contains(&hashes) {
        return None;
    }
    let after_hashes = &trimmed[hashes..];
    let ws_len = after_hashes
        .char_indices()
        .take_while(|&(_, c)| is_js_ws_char(c))
        .last()
        .map(|(i, c)| i + c.len_utf8())?;
    let body = &after_hashes[ws_len..];
    (!body.chars().any(is_js_line_term)).then_some((hashes, body))
}

fn match_bullet(trimmed: &str) -> Option<&str> {
    let rest = trimmed
        .strip_prefix('-')
        .or_else(|| trimmed.strip_prefix('*'))?;
    let ws_len = rest
        .char_indices()
        .take_while(|&(_, c)| is_js_ws_char(c))
        .last()
        .map(|(i, c)| i + c.len_utf8())?;
    let body = &rest[ws_len..];
    (!body.chars().any(is_js_line_term)).then_some(body)
}

fn match_ordered(trimmed: &str) -> Option<&str> {
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || digits >= trimmed.len() {
        return None;
    }
    let sep = trimmed.as_bytes()[digits];
    if sep != b'.' && sep != b')' {
        return None;
    }
    let rest = &trimmed[digits + 1..];
    let ws_len = rest
        .char_indices()
        .take_while(|&(_, c)| is_js_ws_char(c))
        .last()
        .map(|(i, c)| i + c.len_utf8())?;
    let body = &rest[ws_len..];
    (!body.chars().any(is_js_line_term)).then_some(body)
}

fn match_quote(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix('>')?;
    let after_opt_ws = match rest.chars().next() {
        Some(c) if is_js_ws_char(c) => &rest[c.len_utf8()..],
        _ => rest,
    };
    (!after_opt_ws.chars().any(is_js_line_term)).then_some(after_opt_ws)
}

fn is_table_separator(line: &str) -> bool {
    let mut s = js_trim(line);
    if s.is_empty() {
        return false;
    }
    if let Some(x) = s.strip_prefix('|') {
        s = js_trim(x);
    }
    if let Some(x) = s.strip_suffix('|') {
        s = js_trim(x);
    }
    if s.is_empty() {
        return false;
    }
    s.split('|').all(|seg| {
        let seg = js_trim(seg);
        let seg = seg.strip_prefix(':').unwrap_or(seg);
        let seg = seg.strip_suffix(':').unwrap_or(seg);
        !seg.is_empty() && seg.bytes().all(|b| b == b'-')
    })
}

fn table_cells(line: &str) -> Vec<String> {
    let trimmed = js_trim(line);
    let without_open = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let content = without_open.strip_suffix('|').unwrap_or(without_open);
    content.split('|').map(|c| js_trim(c).to_string()).collect()
}

fn is_table_start(lines: &[&str], idx: usize) -> bool {
    if idx + 1 >= lines.len() {
        return false;
    }
    let header_line = lines[idx];
    let sep_line = js_trim(lines[idx + 1]);
    if !header_line.contains('|') || !is_table_separator(sep_line) {
        return false;
    }
    let headers = table_cells(header_line);
    let sep_cells = table_cells(sep_line);
    !headers.is_empty() && headers.len() == sep_cells.len()
}

/// Port of `parseMarkdownBlocks` (`src/shared/markdown-lite.ts:144`).
pub fn parse_markdown_blocks(source: String) -> Result<Vec<serde_json::Value>, String> {
    let normalized = source.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = js_trim(line);
        if let Some(language) = match_fence_open(trimmed) {
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && !js_trim(lines[i]).starts_with("```") {
                body.push(lines[i]);
                i += 1;
            }
            i += 1;
            blocks.push(serde_json::json!({
                "kind": "code",
                "language": language,
                "text": body.join("\n"),
            }));
            continue;
        }
        if let Some((level, text)) = match_heading(trimmed) {
            blocks.push(serde_json::json!({
                "kind": "heading",
                "level": level,
                "text": js_trim(text),
            }));
            i += 1;
            continue;
        }
        if match_bullet(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                let Some(item) = match_bullet(js_trim(lines[i])) else {
                    break;
                };
                items.push(js_trim(item).to_string());
                i += 1;
            }
            blocks.push(serde_json::json!({ "kind": "bullet-list", "items": items }));
            continue;
        }
        if match_ordered(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                let Some(item) = match_ordered(js_trim(lines[i])) else {
                    break;
                };
                items.push(js_trim(item).to_string());
                i += 1;
            }
            blocks.push(serde_json::json!({ "kind": "ordered-list", "items": items }));
            continue;
        }
        if match_quote(trimmed).is_some() {
            let mut body = Vec::new();
            while i < lines.len() {
                let Some(q) = match_quote(js_trim(lines[i])) else {
                    break;
                };
                body.push(js_trim(q));
                i += 1;
            }
            blocks.push(serde_json::json!({ "kind": "quote", "text": body.join(" ") }));
            continue;
        }
        if is_table_start(&lines, i) {
            let headers = table_cells(line);
            let mut rows = Vec::new();
            i += 2;
            while i < lines.len() {
                let cur = lines[i];
                if js_trim(cur).is_empty() || !cur.contains('|') {
                    break;
                }
                let mut cells = table_cells(cur);
                cells.resize(headers.len(), String::new());
                rows.push(cells);
                i += 1;
            }
            blocks.push(serde_json::json!({ "kind": "table", "headers": headers, "rows": rows }));
            continue;
        }
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        let mut paragraph = Vec::new();
        while i < lines.len() {
            let cur = lines[i];
            let t = js_trim(cur);
            if t.is_empty()
                || match_fence_open(t).is_some()
                || match_heading(t).is_some()
                || match_bullet(t).is_some()
                || match_ordered(t).is_some()
                || match_quote(t).is_some()
                || is_table_start(&lines, i)
            {
                break;
            }
            paragraph.push(t);
            i += 1;
        }
        let has_pipes = paragraph.iter().any(|l| l.contains('|'));
        let joined = if has_pipes {
            paragraph.join("\n")
        } else {
            paragraph.join(" ")
        };
        blocks.push(serde_json::json!({ "kind": "paragraph", "text": joined }));
    }
    let _ = is_ascii_word;
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_inline_markdown() {
        let tokens =
            tokenize_inline("See **bold** `code` and https://example.com.".into()).unwrap();
        assert_eq!(tokens[1]["kind"], "bold");
        assert_eq!(tokens[3]["kind"], "code");
        assert_eq!(tokens[5]["kind"], "link");
        assert_eq!(tokens[5]["url"], "https://example.com");
    }

    #[test]
    fn parses_blocks() {
        let md =
            "# Hi\n\n- a\n- b\n\n```rs\nfn main() {}\n```\n\n| A | B |\n| --- | --- |\n| 1 | 2 |";
        let blocks = parse_markdown_blocks(md.into()).unwrap();
        assert_eq!(blocks[0]["kind"], "heading");
        assert_eq!(blocks[1]["kind"], "bullet-list");
        assert_eq!(blocks[2]["kind"], "code");
        assert_eq!(blocks[3]["kind"], "table");
    }
}
