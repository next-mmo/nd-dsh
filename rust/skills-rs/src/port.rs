//! The Rust port of `src/main/skills/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Number, Value, json};
use std::collections::HashSet;

fn is_valid_skill_name(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 128
        && b[0].is_ascii_alphanumeric()
        && b[1..]
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b':' | b'_' | b'-'))
}

fn split_frontmatter(text: &str) -> Result<(&str, &str), String> {
    let s = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let rest = s
        .strip_prefix("---\r\n")
        .or_else(|| s.strip_prefix("---\n"))
        .ok_or_else(|| "Skill requires YAML frontmatter".to_string())?;
    let bytes = rest.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'\n' && bytes[idx + 1..].starts_with(b"---") {
            let after = &rest[idx + 4..];
            if let Some(body) = after
                .strip_prefix("\r\n")
                .or_else(|| after.strip_prefix('\n'))
                .or_else(|| after.is_empty().then_some(""))
            {
                let end = idx - usize::from(idx > 0 && bytes[idx - 1] == b'\r');
                return Ok((&rest[..end], body));
            }
        }
    }
    Err("Skill requires YAML frontmatter".into())
}

fn strip_comment(s: &str) -> &str {
    let b = s.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c == b'#' && (i == 0 || matches!(b[i - 1], b' ' | b'\t')) {
            return &s[..i];
        }
    }
    s
}

fn indent_of(line: &str) -> usize {
    line.bytes().take_while(|&b| b == b' ').count()
}

fn skip_ignorable(lines: &[&str], idx: &mut usize) {
    while *idx < lines.len()
        && (lines[*idx].trim().is_empty() || lines[*idx].trim().starts_with('#'))
    {
        *idx += 1;
    }
}

fn find_key_colon(line: &str) -> Option<(&str, &str)> {
    let b = line.as_bytes();
    if b.first().is_some_and(|&c| c == b'"' || c == b'\'') {
        let q = b[0];
        let mut i = 1;
        while i < b.len() {
            if (q == b'"' && b[i] == b'\\')
                || (q == b'\'' && b[i] == b'\'' && b.get(i + 1) == Some(&b'\''))
            {
                i += 2;
            } else if b[i] == q {
                i += 1;
                break;
            } else {
                i += 1;
            }
        }
        let rest = line[i..]
            .trim_start_matches([' ', '\t'])
            .strip_prefix(':')?;
        return (rest.is_empty() || rest.starts_with([' ', '\t'])).then_some((&line[..i], rest));
    }
    for (i, &c) in b.iter().enumerate() {
        if c == b'#' && (i == 0 || matches!(b[i - 1], b' ' | b'\t')) {
            return None;
        }
        if c == b':' && (i + 1 == b.len() || matches!(b[i + 1], b' ' | b'\t')) {
            return Some((line[..i].trim_end(), &line[i + 1..]));
        }
    }
    None
}

fn parse_quoted(s: &str) -> Result<String, String> {
    let (q, b, mut i, mut out) = (s.as_bytes()[0], s.as_bytes(), 1, String::new());
    while i < b.len() {
        if q == b'"' && b[i] == b'\\' {
            let esc = s[i + 1..]
                .chars()
                .next()
                .ok_or("Invalid skill frontmatter")?;
            i += 1 + esc.len_utf8();
            match esc {
                '\\' | '"' | '/' | ' ' => out.push(esc),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                '0' => out.push('\0'),
                'x' | 'u' | 'U' => {
                    let n = match esc {
                        'x' => 2,
                        'u' => 4,
                        _ => 8,
                    };
                    let hex = s.get(i..i + n).ok_or("Invalid skill frontmatter")?;
                    let code =
                        u32::from_str_radix(hex, 16).map_err(|_| "Invalid skill frontmatter")?;
                    out.push(char::from_u32(code).ok_or("Invalid skill frontmatter")?);
                    i += n;
                }
                _ => return Err("Invalid skill frontmatter".into()),
            }
            continue;
        }
        if b[i] == q {
            if q == b'\'' && b.get(i + 1) == Some(&b'\'') {
                out.push('\'');
                i += 2;
                continue;
            }
            if !strip_comment(s[i + 1..].trim_start()).trim().is_empty() {
                return Err("Invalid skill frontmatter".into());
            }
            return Ok(out);
        }
        let ch = s[i..].chars().next().ok_or("Invalid skill frontmatter")?;
        out.push(ch);
        i += ch.len_utf8();
    }
    Err("Invalid skill frontmatter".into())
}

fn parse_scalar(s: &str) -> Result<Value, String> {
    if s.starts_with('*') {
        return Err("Alias resolution is disabled".into());
    }
    Ok(match s {
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        "null" | "Null" | "NULL" | "~" | "" => Value::Null,
        _ => s
            .parse::<i64>()
            .map(|n| Value::Number(Number::from(n)))
            .ok()
            .or_else(|| {
                s.parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .and_then(Number::from_f64)
                    .map(Value::Number)
            })
            .unwrap_or_else(|| Value::String(s.to_string())),
    })
}

fn parse_flow(s: &str) -> Result<Value, String> {
    let t = strip_comment(s).trim();
    match t {
        "{}" => Ok(Value::Object(Map::new())),
        "[]" => Ok(Value::Array(Vec::new())),
        _ => serde_json::from_str(t).map_err(|_| "Invalid skill frontmatter".to_string()),
    }
}

fn parse_block(
    lines: &[&str],
    idx: &mut usize,
    parent_indent: usize,
    spec: &str,
) -> Result<String, String> {
    let folded = spec.starts_with('>');
    let (mut chomp, mut exp_indent, mut pos) = (b'c', None, 1);
    for ch in spec[1..].chars() {
        match ch {
            '-' | '+' if chomp == b'c' => chomp = ch as u8,
            '1'..='9' if exp_indent.is_none() => exp_indent = Some((ch as u8 - b'0') as usize),
            ' ' | '\t' | '#' => break,
            _ => return Err("Invalid skill frontmatter".into()),
        }
        pos += ch.len_utf8();
    }
    if !strip_comment(&spec[pos..]).trim().is_empty() {
        return Err("Invalid skill frontmatter".into());
    }
    let (mut block_indent, mut rows) = (exp_indent.map(|d| parent_indent + d), Vec::new());
    while *idx < lines.len() {
        let l = lines[*idx];
        if l.trim().is_empty() {
            rows.push(None);
        } else {
            let ind = indent_of(l);
            let target = *block_indent.get_or_insert(ind);
            if ind <= parent_indent || ind < target {
                break;
            }
            rows.push(Some(l[target..].to_string()));
        }
        *idx += 1;
    }
    let mut trailing = 0usize;
    while matches!(rows.last(), Some(None)) {
        rows.pop();
        trailing += 1;
    }
    if rows.is_empty() {
        return Ok(if chomp == b'+' {
            "\n".repeat(trailing)
        } else {
            String::new()
        });
    }
    let mut out = String::new();
    let (mut prev, mut blanks) = (false, 0usize);
    for (i, row) in rows.into_iter().enumerate() {
        match (folded, row) {
            (true, None) => blanks += 1,
            (true, Some(t)) => {
                out.push_str(if prev && blanks == 0 { " " } else { "" });
                out.push_str(&"\n".repeat(blanks));
                out.push_str(&t);
                prev = true;
                blanks = 0;
            }
            (false, item) => {
                if i > 0 {
                    out.push('\n');
                }
                if let Some(t) = item {
                    out.push_str(&t);
                }
            }
        }
    }
    if chomp != b'-' {
        out.push('\n');
        if chomp == b'+' {
            out.push_str(&"\n".repeat(trailing));
        }
    }
    Ok(out)
}

fn parse_mapping(
    lines: &[&str],
    idx: &mut usize,
    min_indent: usize,
) -> Result<Map<String, Value>, String> {
    let (mut map, mut seen, mut base) = (Map::new(), HashSet::new(), None);
    loop {
        skip_ignorable(lines, idx);
        let Some(&l) = lines.get(*idx) else { break };
        let ind = indent_of(l);
        if ind < min_indent {
            break;
        }
        let target = *base.get_or_insert(ind);
        if ind < target {
            break;
        }
        if ind > target {
            return Err("Invalid skill frontmatter".into());
        }
        let Some((raw_k, raw_v)) = find_key_colon(&l[ind..]) else {
            return Err(if map.is_empty() && min_indent == 0 {
                "Invalid skill metadata"
            } else {
                "Invalid skill frontmatter"
            }
            .into());
        };
        let key = if raw_k.starts_with('"') || raw_k.starts_with('\'') {
            parse_quoted(raw_k)?
        } else {
            raw_k.to_string()
        };
        if !seen.insert(key.clone()) {
            return Err("Invalid skill frontmatter".into());
        }
        *idx += 1;
        map.insert(key, parse_value(lines, idx, target, raw_v)?);
    }
    Ok(map)
}

fn parse_value(
    lines: &[&str],
    idx: &mut usize,
    parent_indent: usize,
    inline: &str,
) -> Result<Value, String> {
    let mut s = inline.trim_start_matches([' ', '\t']);
    if let Some(after) = s.strip_prefix('&') {
        s = after
            .split_once([' ', '\t'])
            .map_or("", |x| x.1)
            .trim_start_matches([' ', '\t']);
    }
    if s.starts_with('*') {
        return Err("Alias resolution is disabled".into());
    }
    if s.starts_with('|') || s.starts_with('>') {
        return Ok(Value::String(parse_block(lines, idx, parent_indent, s)?));
    }
    if s.starts_with('"') || s.starts_with('\'') {
        return Ok(Value::String(parse_quoted(s)?));
    }
    if s.starts_with('{') || s.starts_with('[') {
        return parse_flow(s);
    }
    let plain = strip_comment(s).trim_end();
    if !plain.is_empty() {
        return parse_scalar(plain);
    }
    skip_ignorable(lines, idx);
    if *idx >= lines.len() || indent_of(lines[*idx]) <= parent_indent {
        return Ok(Value::Null);
    }
    let ind = indent_of(lines[*idx]);
    let content = &lines[*idx][ind..];
    if content.starts_with("- ") || content == "-" {
        let (mut items, mut base) = (Vec::new(), None);
        loop {
            skip_ignorable(lines, idx);
            let Some(&l) = lines.get(*idx) else { break };
            let li = indent_of(l);
            let target = *base.get_or_insert(li);
            if li < target || li < ind {
                break;
            }
            let c = &l[li..];
            let Some(rest) = c.strip_prefix("- ").or_else(|| (c == "-").then_some("")) else {
                break;
            };
            *idx += 1;
            items.push(parse_value(lines, idx, target, rest)?);
        }
        return Ok(Value::Array(items));
    }
    if find_key_colon(content).is_some() {
        return Ok(Value::Object(parse_mapping(lines, idx, ind)?));
    }
    let mut parts = Vec::new();
    loop {
        skip_ignorable(lines, idx);
        let Some(&l) = lines.get(*idx) else { break };
        if indent_of(l) <= parent_indent {
            break;
        }
        parts.push(strip_comment(l.trim()).trim().to_string());
        *idx += 1;
    }
    parse_scalar(&parts.join(" "))
}

fn parse_frontmatter_map(fm: &str) -> Result<Map<String, Value>, String> {
    let norm = fm.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.split('\n').collect();
    let mut idx = 0;
    skip_ignorable(&lines, &mut idx);
    let first = lines
        .get(idx)
        .map(|l| l.trim_start())
        .ok_or("Invalid skill metadata")?;
    if first.starts_with('{') {
        return match parse_flow(first)? {
            Value::Object(m) => Ok(m),
            _ => Err("Invalid skill metadata".into()),
        };
    }
    if first.starts_with('[') {
        let _ = parse_flow(first)?;
        return Err("Invalid skill metadata".into());
    }
    let map = parse_mapping(&lines, &mut idx, 0)?;
    if map.is_empty() {
        Err("Invalid skill metadata".into())
    } else {
        Ok(map)
    }
}

fn js_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => "null".into(),
        Value::Object(_) => "[object Object]".into(),
        Value::Array(a) => a.iter().map(js_str).collect::<Vec<_>>().join(","),
    }
}

fn flag(data: &Map<String, Value>, key: &str, fallback: bool) -> Result<bool, String> {
    let Some(val) = data.get(key) else {
        return Ok(fallback);
    };
    match js_str(val).to_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Ok(true),
        "false" | "no" | "off" | "0" => Ok(false),
        _ => Err(format!("Invalid {key}")),
    }
}

/// Port of `parseNdSkill` (`src/main/skills/nd-skill-service.ts:29`).
pub fn parse_nd_skill(text: String) -> Result<serde_json::Value, String> {
    let (fm, body) = split_frontmatter(&text)?;
    let data = parse_frontmatter_map(fm)?;
    for key in ["disableModelInvocation", "modelInvocable", "userInvocable"] {
        if data.contains_key(key) {
            return Err("Unsupported invocation metadata".into());
        }
    }
    let name = data
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| is_valid_skill_name(s))
        .ok_or("Invalid skill name or description")?;
    let description = data
        .get("description")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or("Invalid skill name or description")?;
    let _ = flag(&data, "disable-model-invocation", false)?;
    let user_invocable = flag(&data, "user-invocable", true)?;
    Ok(
        json!({ "name": name, "description": description, "instructions": body, "userInvocable": user_invocable }),
    )
}

#[cfg(test)]
mod tests {
    use super::parse_nd_skill;

    #[test]
    fn parses_multiline_folded_and_preserves_body() {
        let out = parse_nd_skill("---\nname: sample\ndescription: >-\n  First\n  second\ndisable-model-invocation: true\n---\n  exact body\n".into()).expect("valid");
        assert_eq!(out["name"], "sample");
        assert_eq!(out["description"], "First second");
        assert_eq!(out["instructions"], "  exact body\n");
        assert_eq!(out["userInvocable"], true);
    }

    #[test]
    fn rejects_invalid_flags_and_aliases() {
        assert_eq!(
            parse_nd_skill("---\nname: s\ndescription: d\nuser-invocable: maybe\n---\n".into())
                .unwrap_err(),
            "Invalid user-invocable"
        );
        assert_eq!(
            parse_nd_skill("---\nname: s\ndescription: d\nuserInvocable: true\n---\n".into())
                .unwrap_err(),
            "Unsupported invocation metadata"
        );
        assert_eq!(
            parse_nd_skill("---\nname: a\ndescription: b\na: &x 1\nb: *x\n---\n".into())
                .unwrap_err(),
            "Alias resolution is disabled"
        );
    }
}
