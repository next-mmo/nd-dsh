//! The Rust port of `src/main/extensions/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const MAX_BODY_CHARS: usize = 20_000;
const URL_MAX: usize = 2_048;
const TITLE_MAX: usize = 300;
const ND_TRANSLATE_MAX_TEXT: usize = 5_000;
const ND_TRANSLATE_MAX_IMAGES: usize = 3;
const ND_TRANSLATE_MAX_IMAGE_BYTES: usize = 6_000_000;
const ND_TRANSLATE_MAX_IMAGE_LENGTH: usize = ND_TRANSLATE_MAX_IMAGE_BYTES * 4 / 3;
const SEMVER_PARTS: usize = 3;

// --- Shared JS-equivalence helpers -------------------------------------------

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn is_js_word_u16(u: u16) -> bool {
    u <= 0x7F && matches!(u as u8, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn utf16_slice(s: &str, max_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

fn js_num_from_value(v: &Value) -> f64 {
    if crate::js::is_undefined(v) {
        return f64::NAN;
    }
    if let Some(obj) = v.as_object() {
        if obj.len() == 1
            && let Some(tag) = obj.get("$num").and_then(|x| x.as_str())
        {
            return match tag {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                "-0" => -0.0,
                _ => f64::NAN,
            };
        }
        return f64::NAN;
    }
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_str_to_number(s),
        Value::Array(arr) => match arr.len() {
            0 => 0.0,
            1 => js_num_from_value(&arr[0]),
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

fn js_str_to_number(raw: &str) -> f64 {
    let s = trim_js(raw);
    if s.is_empty() {
        return 0.0;
    }
    if s == "Infinity" || s == "+Infinity" {
        return f64::INFINITY;
    }
    if s == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return f64::NAN;
        }
        return u128::from_str_radix(hex, 16)
            .map(|n| n as f64)
            .unwrap_or(f64::INFINITY);
    }
    if let Some(bin) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        if bin.is_empty() || !bin.bytes().all(|b| b == b'0' || b == b'1') {
            return f64::NAN;
        }
        return u128::from_str_radix(bin, 2)
            .map(|n| n as f64)
            .unwrap_or(f64::INFINITY);
    }
    if let Some(oct) = s.strip_prefix("0o").or_else(|| s.strip_prefix("0O")) {
        if oct.is_empty() || !oct.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
            return f64::NAN;
        }
        return u128::from_str_radix(oct, 8)
            .map(|n| n as f64)
            .unwrap_or(f64::INFINITY);
    }
    if s.eq_ignore_ascii_case("inf")
        || s.eq_ignore_ascii_case("+inf")
        || s.eq_ignore_ascii_case("-inf")
        || s.eq_ignore_ascii_case("infinity")
        || s.eq_ignore_ascii_case("nan")
        || s.eq_ignore_ascii_case("+nan")
        || s.eq_ignore_ascii_case("-nan")
    {
        return f64::NAN;
    }
    s.parse::<f64>().unwrap_or(f64::NAN)
}

fn js_number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    let abs = n.abs();
    if abs >= 1e21 || abs < 1e-6 {
        let sign = if n.is_sign_negative() { "-" } else { "" };
        let s = format!("{abs:e}");
        if let Some((mant, exp)) = s.split_once('e') {
            return if exp.starts_with('-') {
                format!("{sign}{mant}e{exp}")
            } else {
                format!("{sign}{mant}e+{exp}")
            };
        }
        return format!("{sign}{s}");
    }
    if n.fract() == 0.0 && abs < 9_007_199_254_740_992.0 {
        return format!("{}", n as i64);
    }
    n.to_string()
}

fn is_js_integer(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0
}

fn pad_start(s: &str, len: usize, ch: char) -> String {
    let cur = utf16_len(s);
    if cur >= len {
        return s.to_string();
    }
    let mut out = String::with_capacity(len);
    for _ in 0..(len - cur) {
        out.push(ch);
    }
    out.push_str(s);
    out
}

fn is_plain_object(v: &Value) -> bool {
    v.is_object() && !crate::js::is_undefined(v)
}

fn is_js_truthy(v: &Value) -> bool {
    if crate::js::is_undefined(v) {
        return false;
    }
    if let Some(obj) = v.as_object() {
        if obj.len() == 1
            && let Some(tag) = obj.get("$num").and_then(|x| x.as_str())
        {
            return !matches!(tag, "NaN" | "-0");
        }
        return true;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(
                *b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn encode_form_url_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        if *b == b' ' {
            out.push('+');
        } else if b.is_ascii_alphanumeric() || matches!(*b, b'*' | b'-' | b'.' | b'_') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn decode_percent_bytes(s: &str, plus_as_space: bool) -> Result<Vec<u8>, ()> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if plus_as_space && bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(());
            }
            let h1 = (bytes[i + 1] as char).to_digit(16).ok_or(())?;
            let h2 = (bytes[i + 2] as char).to_digit(16).ok_or(())?;
            out.push(((h1 << 4) | h2) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    Ok(out)
}

fn decode_uri_component(s: &str) -> Result<String, String> {
    let bytes = decode_percent_bytes(s, false).map_err(|_| "URI malformed".to_string())?;
    String::from_utf8(bytes).map_err(|_| "URI malformed".to_string())
}

fn decode_base64_forgiving(input: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ => continue,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    out
}

fn latin1_bytes_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

fn decode_quoted_printable_bytes(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 2;
                continue;
            }
            if i + 2 < bytes.len() && bytes[i + 1] == b'\r' && bytes[i + 2] == b'\n' {
                i += 3;
                continue;
            }
            if i + 2 < bytes.len()
                && let (Some(h1), Some(h2)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                )
            {
                out.push(((h1 << 4) | h2) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

// --- access-imap.ts ----------------------------------------------------------

/// Port of `extractQuotedBody` (`src/main/extensions/access-imap.ts:296`).
pub fn extract_quoted_body(events: Vec<Value>) -> Result<Option<String>, String> {
    for event in events {
        let Some(line) = event.get("line").and_then(|v| v.as_str()) else {
            return Err("TypeError: Cannot read properties of undefined".to_string());
        };
        if let Some(found) = match_body_text_line(line) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn match_body_text_line(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let needle = b"BODY[TEXT]";
    for start in 0..bytes.len() {
        if start + needle.len() > bytes.len() {
            break;
        }
        if !bytes[start..start + needle.len()].eq_ignore_ascii_case(needle) {
            continue;
        }
        let mut pos = start + needle.len();
        if pos < bytes.len() && bytes[pos] == b'<' {
            let dstart = pos + 1;
            let mut dend = dstart;
            while dend < bytes.len() && bytes[dend].is_ascii_digit() {
                dend += 1;
            }
            if dend > dstart && dend < bytes.len() && bytes[dend] == b'>' {
                pos = dend + 1;
            }
        }
        let chars_after: Vec<(usize, char)> = line[pos..].char_indices().collect();
        let mut ci = 0;
        while ci < chars_after.len() && is_js_whitespace(chars_after[ci].1) {
            ci += 1;
        }
        if ci == 0 || ci >= chars_after.len() {
            continue;
        }
        let rest = &line[pos + chars_after[ci].0..];
        if rest.len() >= 3 && rest.as_bytes()[..3].eq_ignore_ascii_case(b"NIL") {
            return Some(String::new());
        }
        if let Some(after_open) = rest.strip_prefix('"') {
            let mut out = String::new();
            let mut iter = after_open.chars();
            while let Some(c) = iter.next() {
                if c == '"' {
                    return Some(out);
                }
                if c == '\\' {
                    if let Some(esc) = iter.next() {
                        if esc == '\n' || esc == '\r' {
                            break;
                        }
                        out.push(esc);
                        continue;
                    }
                    break;
                }
                out.push(c);
            }
        }
    }
    None
}

/// Port of `mimeToText` (`src/main/extensions/access-imap.ts:307`).
pub fn mime_to_text(raw: String) -> Result<String, String> {
    if let Some(boundary) = parse_leading_boundary(&raw) {
        let sections = split_mime_sections(&raw, &boundary);
        let mut plain: Vec<String> = Vec::new();
        let mut html: Vec<String> = Vec::new();
        for section in sections {
            let Some(part) = parse_mime_part(&section) else {
                continue;
            };
            if part.attachment {
                continue;
            }
            if part.part_type == "text/plain" {
                plain.push(part.text);
            } else if part.part_type == "text/html" {
                html.push(part.text);
            }
        }
        if let Some(text) = plain.into_iter().find(|v| !trim_js(v).is_empty()) {
            return Ok(limit_text(&text));
        }
        if let Some(text) = html.into_iter().find(|v| !trim_js(v).is_empty()) {
            return html_to_text(text);
        }
    }
    if let Some(single) = parse_mime_part(&raw)
        && !single.attachment
    {
        if single.part_type == "text/html" {
            return html_to_text(single.text);
        }
        if single.part_type == "text/plain" {
            return Ok(limit_text(&single.text));
        }
    }
    html_to_text(raw)
}

fn parse_leading_boundary(raw: &str) -> Option<String> {
    let rest = raw.strip_prefix("--")?;
    let end = rest.find(['\r', '\n'])?;
    if end == 0 {
        return None;
    }
    let after = &rest[end..];
    if after.starts_with("\r\n") || after.starts_with('\n') {
        Some(rest[..end].to_string())
    } else {
        None
    }
}

fn split_mime_sections(raw: &str, boundary: &str) -> Vec<String> {
    let marker = format!("--{boundary}");
    let mut out = Vec::new();
    let mut cur = 0;
    while let Some(rel) = raw[cur..].find(&marker) {
        let idx = cur + rel;
        let mut after = idx + marker.len();
        if raw[after..].starts_with("--") {
            after += 2;
        }
        if raw[after..].starts_with("\r\n") {
            after += 2;
        } else if raw[after..].starts_with('\n') {
            after += 1;
        }
        out.push(raw[cur..idx].to_string());
        cur = after;
    }
    out.push(raw[cur..].to_string());
    out
}

struct MimePart {
    part_type: &'static str,
    text: String,
    attachment: bool,
}

fn strip_leading_eol(s: &str) -> &str {
    s.strip_prefix("\r\n")
        .or_else(|| s.strip_prefix('\n'))
        .unwrap_or(s)
}

fn strip_trailing_eol(s: &str) -> &str {
    s.strip_suffix("\r\n")
        .or_else(|| s.strip_suffix('\n'))
        .unwrap_or(s)
}

fn parse_mime_part(section: &str) -> Option<MimePart> {
    let normalized = strip_leading_eol(section);
    if trim_js(normalized).is_empty() || normalized.starts_with("--") {
        return None;
    }
    let Some(separator) = normalized.find("\r\n\r\n") else {
        let text = decode_transfer(strip_trailing_eol(normalized), "", "");
        return Some(MimePart {
            part_type: "text/plain",
            text,
            attachment: false,
        });
    };
    let headers = parse_headers_map(&normalized[..separator]);
    let body = strip_trailing_eol(&normalized[separator + 4..]);
    let content_type = headers
        .get("content-type")
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "text/plain".to_string());
    let mime_type = trim_js(content_type.split(';').next().unwrap_or("")).to_string();
    let attachment = headers
        .get("content-disposition")
        .is_some_and(|s| s.to_ascii_lowercase().contains("attachment"));
    if !mime_type.starts_with("text/") {
        return None;
    }
    let encoding = headers
        .get("content-transfer-encoding")
        .map(String::as_str)
        .unwrap_or("");
    Some(MimePart {
        part_type: if mime_type == "text/html" {
            "text/html"
        } else {
            "text/plain"
        },
        text: decode_transfer(body, encoding, &content_type),
        attachment,
    })
}

fn decode_transfer(body: &str, encoding: &str, content_type: &str) -> String {
    let normalized = trim_js(encoding).to_lowercase();
    let bytes = if normalized == "base64" {
        decode_base64_forgiving(body)
    } else if normalized == "quoted-printable" {
        decode_quoted_printable_bytes(body)
    } else {
        body.as_bytes().to_vec()
    };
    let charset = extract_charset(content_type).unwrap_or_else(|| "utf-8".to_string());
    if charset.contains("iso-8859") || charset.contains("latin1") {
        latin1_bytes_to_string(&bytes)
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

fn extract_charset(content_type: &str) -> Option<String> {
    let lower = content_type.to_ascii_lowercase();
    let idx = lower.find("charset=")?;
    let mut rest = &content_type[idx + "charset=".len()..];
    if let Some(stripped) = rest.strip_prefix('"') {
        rest = stripped;
    }
    let end = rest.find(['"', ';']).unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    Some(rest[..end].to_lowercase())
}

fn limit_text(text: &str) -> String {
    let lf = text.replace("\r\n", "\n");
    utf16_slice(trim_js(&lf), MAX_BODY_CHARS)
}

fn parse_headers_map(block: &str) -> std::collections::BTreeMap<String, String> {
    let mut headers = std::collections::BTreeMap::<String, String>::new();
    let mut order: Vec<String> = Vec::new();
    let mut current = String::new();
    let lf = block.replace("\r\n", "\n");
    for raw_line in lf.split('\n') {
        if raw_line.starts_with(' ') || raw_line.starts_with('\t') {
            if !current.is_empty()
                && let Some(prev) = headers.get_mut(&current)
            {
                prev.push(' ');
                prev.push_str(trim_js(raw_line));
            }
            continue;
        }
        let Some(sep) = raw_line.find(':') else {
            current.clear();
            continue;
        };
        if sep == 0 {
            current.clear();
            continue;
        }
        current = trim_js(&raw_line[..sep]).to_lowercase();
        let val = trim_js(&raw_line[sep + 1..]).to_string();
        if !headers.contains_key(&current) {
            order.push(current.clone());
        }
        headers.insert(current.clone(), val);
    }
    headers
}

/// Port of `parseHeaders` (`src/main/extensions/access-imap.ts:390`).
pub fn parse_headers(block: String) -> Result<Value, String> {
    let mut map = Map::new();
    let mut current = String::new();
    let lf = block.replace("\r\n", "\n");
    for raw_line in lf.split('\n') {
        if raw_line.starts_with(' ') || raw_line.starts_with('\t') {
            if !current.is_empty()
                && let Some(Value::String(prev)) = map.get_mut(&current)
            {
                prev.push(' ');
                prev.push_str(trim_js(raw_line));
            }
            continue;
        }
        let Some(sep) = raw_line.find(':') else {
            current.clear();
            continue;
        };
        if sep == 0 {
            current.clear();
            continue;
        }
        current = trim_js(&raw_line[..sep]).to_lowercase();
        let val = trim_js(&raw_line[sep + 1..]).to_string();
        map.insert(current.clone(), Value::String(val));
    }
    Ok(Value::Object(map))
}

/// Port of `decodeHeader` (`src/main/extensions/access-imap.ts:409`).
pub fn decode_header(value: String) -> Result<String, String> {
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if let Some(rel) = value[i..].find("=?") {
            let start = i + rel;
            out.push_str(&value[i..start]);
            let after = &value[start + 2..];
            if let Some((consumed, decoded)) = try_decode_rfc2047(after) {
                out.push_str(&decoded);
                i = start + 2 + consumed;
                continue;
            }
            out.push_str("=?");
            i = start + 2;
        } else {
            out.push_str(&value[i..]);
            break;
        }
    }
    Ok(out)
}

fn try_decode_rfc2047(after: &str) -> Option<(usize, String)> {
    let q1 = after.find('?')?;
    if q1 == 0 {
        return None;
    }
    let charset = &after[..q1];
    let rest1 = &after[q1 + 1..];
    let enc_char = rest1.chars().next()?;
    if !matches!(enc_char, 'B' | 'b' | 'Q' | 'q') {
        return None;
    }
    let rest2 = &rest1[1..];
    if !rest2.starts_with('?') {
        return None;
    }
    let data_start = &rest2[1..];
    let q3 = data_start.find('?')?;
    let data = &data_start[..q3];
    if !data_start[q3 + 1..].starts_with('=') {
        return None;
    }
    let consumed = (q1 + 1) + 1 + 1 + q3 + 2;
    let decoded = if enc_char.eq_ignore_ascii_case(&'B') {
        let bytes = decode_base64_forgiving(data);
        if charset.eq_ignore_ascii_case("utf-8") {
            String::from_utf8_lossy(&bytes).into_owned()
        } else {
            latin1_bytes_to_string(&bytes)
        }
    } else {
        let q_bytes = decode_q_header_bytes(data);
        String::from_utf8_lossy(&q_bytes).into_owned()
    };
    Some((consumed, decoded))
}

fn decode_q_header_bytes(data: &str) -> Vec<u8> {
    let bytes = data.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'_' {
            out.push(b' ');
            i += 1;
            continue;
        }
        if bytes[i] == b'='
            && i + 2 < bytes.len()
            && let (Some(h1), Some(h2)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            out.push(((h1 << 4) | h2) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// Port of `htmlToText` (`src/main/extensions/access-imap.ts:423`).
pub fn html_to_text(value: String) -> Result<String, String> {
    let without_blocks = strip_script_style_blocks(&value);
    let mut with_breaks = String::with_capacity(without_blocks.len());
    let mut i = 0;
    let bytes = without_blocks.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(len) = match_br_tag(&without_blocks[i..]) {
                with_breaks.push('\n');
                i += len;
                continue;
            }
            if let Some(len) = match_block_close_tag(&without_blocks[i..]) {
                with_breaks.push_str("\n\n");
                i += len;
                continue;
            }
            if let Some(gt) = without_blocks[i + 1..].find('>')
                && gt > 0
            {
                with_breaks.push(' ');
                i += 1 + gt + 1;
                continue;
            }
        }
        let ch = without_blocks[i..].chars().next().unwrap();
        with_breaks.push(ch);
        i += ch.len_utf8();
    }

    let decoded = decode_html_entities(&with_breaks);
    let collapsed = collapse_html_whitespace(&decoded);
    Ok(utf16_slice(trim_js(&collapsed), MAX_BODY_CHARS))
}

fn strip_script_style_blocks(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if input.as_bytes()[i] == b'<' {
            let rest = &input[i + 1..];
            let tag = if rest.len() >= 6 && rest.as_bytes()[..6].eq_ignore_ascii_case(b"script") {
                Some("script")
            } else if rest.len() >= 5 && rest.as_bytes()[..5].eq_ignore_ascii_case(b"style") {
                Some("style")
            } else {
                None
            };
            if let Some(name) = tag {
                let after_name = &rest[name.len()..];
                if let Some(gt) = after_name.find('>') {
                    let close = format!("</{name}>");
                    let body_start = i + 1 + name.len() + gt + 1;
                    if let Some(close_rel) = find_ascii_ignore_case(&input[body_start..], &close) {
                        out.push(' ');
                        i = body_start + close_rel + close.len();
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn find_ascii_ignore_case(haystack: &str, needle: &str) -> Option<usize> {
    let hb = haystack.as_bytes();
    let nb = needle.as_bytes();
    if nb.len() > hb.len() {
        return None;
    }
    for i in 0..=hb.len() - nb.len() {
        if hb[i..i + nb.len()].eq_ignore_ascii_case(nb) && haystack.is_char_boundary(i) {
            return Some(i);
        }
    }
    None
}

fn match_br_tag(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.len() < 4 || !bytes[..3].eq_ignore_ascii_case(b"<br") {
        return None;
    }
    let mut ci = 3;
    while ci < s.len() {
        let ch = s[ci..].chars().next()?;
        if is_js_whitespace(ch) {
            ci += ch.len_utf8();
            continue;
        }
        if ch == '/' {
            ci += 1;
            if s.as_bytes().get(ci) == Some(&b'>') {
                return Some(ci + 1);
            }
            return None;
        }
        if ch == '>' {
            return Some(ci + 1);
        }
        return None;
    }
    None
}

fn match_block_close_tag(s: &str) -> Option<usize> {
    if !s.starts_with("</") {
        return None;
    }
    let rest = &s[2..];
    let tags = ["blockquote>", "div>", "tr>", "li>", "p>"];
    for t in tags {
        if rest.len() >= t.len() && rest.as_bytes()[..t.len()].eq_ignore_ascii_case(t.as_bytes()) {
            return Some(2 + t.len());
        }
    }
    let b = rest.as_bytes();
    if b.len() >= 3
        && b[0].eq_ignore_ascii_case(&b'h')
        && matches!(b[1], b'1'..=b'6')
        && b[2] == b'>'
    {
        return Some(5);
    }
    None
}

fn decode_html_entities(s: &str) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(s.len());
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'&' {
            let rest = &s[i..];
            if let Some((len, unit)) = match_named_entity(rest) {
                units.push(unit);
                i += len;
                continue;
            }
            if let Some((len, unit)) = match_numeric_entity(rest) {
                units.push(unit);
                i += len;
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap();
        let mut buf = [0u16; 2];
        units.extend_from_slice(ch.encode_utf16(&mut buf));
        i += ch.len_utf8();
    }
    String::from_utf16_lossy(&units)
}

fn match_named_entity(s: &str) -> Option<(usize, u16)> {
    let table: &[(&[u8], u16)] = &[
        (b"&nbsp;", b' ' as u16),
        (b"&amp;", b'&' as u16),
        (b"&lt;", b'<' as u16),
        (b"&gt;", b'>' as u16),
        (b"&quot;", b'"' as u16),
    ];
    for &(pat, ch) in table {
        if s.len() >= pat.len() && s.as_bytes()[..pat.len()].eq_ignore_ascii_case(pat) {
            return Some((pat.len(), ch));
        }
    }
    None
}

fn match_numeric_entity(s: &str) -> Option<(usize, u16)> {
    let bytes = s.as_bytes();
    if bytes.len() < 4 || bytes[0] != b'&' || bytes[1] != b'#' {
        return None;
    }
    if bytes[2].eq_ignore_ascii_case(&b'x') {
        let mut end = 3;
        while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
            end += 1;
        }
        if end > 3 && end < bytes.len() && bytes[end] == b';' {
            let hex = &s[3..end];
            let val = u64::from_str_radix(hex, 16).unwrap_or(0);
            return Some((end + 1, (val & 0xFFFF) as u16));
        }
        return None;
    }
    let mut end = 2;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end > 2 && end < bytes.len() && bytes[end] == b';' {
        let dec = &s[2..end];
        let val = dec.parse::<f64>().unwrap_or(0.0);
        let u = if val.is_finite() {
            (val as i64 as u64 & 0xFFFF) as u16
        } else {
            0
        };
        return Some((end + 1, u));
    }
    None
}

fn collapse_html_whitespace(s: &str) -> String {
    let mut step1 = String::with_capacity(s.len());
    let mut in_horiz = false;
    for ch in s.chars() {
        if matches!(ch, ' ' | '\t' | '\u{000C}' | '\u{000B}') {
            if !in_horiz {
                step1.push(' ');
                in_horiz = true;
            }
        } else {
            in_horiz = false;
            step1.push(ch);
        }
    }
    let mut step2 = String::with_capacity(step1.len());
    let lines: Vec<&str> = step1.split('\n').collect();
    for (idx, line) in lines.iter().enumerate() {
        let mut t = *line;
        if idx > 0 {
            t = t.trim_start_matches([' ', '\t']);
        }
        if idx + 1 < lines.len() {
            t = t.trim_end_matches([' ', '\t']);
        }
        if idx > 0 {
            step2.push('\n');
        }
        step2.push_str(t);
    }
    let mut step3 = String::with_capacity(step2.len());
    let mut nl_run = 0usize;
    for ch in step2.chars() {
        if ch == '\n' {
            nl_run += 1;
            if nl_run <= 2 {
                step3.push('\n');
            }
        } else {
            nl_run = 0;
            step3.push(ch);
        }
    }
    step3
}

// --- access-totp.ts ----------------------------------------------------------

/// Port of `normalizeTotpSecret` (`src/main/extensions/access-totp.ts:18`).
pub fn normalize_totp_secret(input: String) -> Result<String, String> {
    let raw = trim_js(&input);
    let mut seed = raw.to_string();
    if raw.len() >= 10 && raw.as_bytes()[..10].eq_ignore_ascii_case(b"otpauth://") {
        let parsed =
            parse_basic_url(raw).ok_or_else(|| "That otpauth link is not valid".to_string())?;
        if parsed.host.to_lowercase() != "totp" {
            return Err("Only TOTP otpauth links are supported".to_string());
        }
        let params = parse_query_params(parsed.query.as_deref().unwrap_or(""));
        let algorithm = params
            .get("algorithm")
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "SHA1".to_string());
        if algorithm != "SHA1" {
            return Err("Only SHA-1 TOTP secrets are supported".to_string());
        }
        let digits = params
            .get("digits")
            .map(|s| js_str_to_number(s))
            .unwrap_or(6.0);
        if digits != 6.0 {
            return Err("Only 6-digit TOTP secrets are supported".to_string());
        }
        let period = params
            .get("period")
            .map(|s| js_str_to_number(s))
            .unwrap_or(30.0);
        if period != 30.0 {
            return Err("Only 30-second TOTP secrets are supported".to_string());
        }
        seed = params.get("secret").cloned().unwrap_or_default();
    }
    let mut no_ws_dash = String::with_capacity(seed.len());
    for ch in seed.chars() {
        if !is_js_whitespace(ch) && ch != '-' {
            no_ws_dash.push(ch);
        }
    }
    let normalized = no_ws_dash.trim_end_matches('=').to_uppercase();
    if normalized.is_empty()
        || !normalized
            .bytes()
            .all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b))
    {
        return Err("2FA secret must be a Base32 code or an otpauth:// link".to_string());
    }
    if normalized.len() < 16 {
        return Err("2FA secret is too short".to_string());
    }
    Ok(normalized)
}

// --- Minimal URL parser ------------------------------------------------------

struct ParsedUrl {
    scheme: String,
    host: String,
    port: Option<String>,
    path: String,
    query: Option<String>,
    fragment: Option<String>,
}

fn parse_basic_url(raw: &str) -> Option<ParsedUrl> {
    let cleaned: String = trim_js(raw)
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let colon = cleaned.find(':')?;
    let scheme_raw = &cleaned[..colon];
    if scheme_raw.is_empty()
        || !scheme_raw.as_bytes()[0].is_ascii_alphabetic()
        || !scheme_raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return None;
    }
    let scheme = scheme_raw.to_ascii_lowercase();
    let after_colon = &cleaned[colon + 1..];
    let after_slashes = after_colon.strip_prefix("//")?;
    let is_special = matches!(scheme.as_str(), "http" | "https" | "ws" | "wss" | "ftp");
    let auth_end = after_slashes
        .find(|c| c == '/' || c == '?' || c == '#' || (is_special && c == '\\'))
        .unwrap_or(after_slashes.len());
    let authority = &after_slashes[..auth_end];
    if is_special && authority.is_empty() {
        return None;
    }
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, hp)| hp)
        .unwrap_or(authority);
    let (host_raw, port_raw) = if host_port.starts_with('[') {
        let close = host_port.find(']')?;
        let h = &host_port[..=close];
        let rest = &host_port[close + 1..];
        let p = if let Some(after_c) = rest.strip_prefix(':') {
            Some(after_c)
        } else if rest.is_empty() {
            None
        } else {
            return None;
        };
        (h, p)
    } else if let Some((h, p)) = host_port.rsplit_once(':') {
        (h, Some(p))
    } else {
        (host_port, None)
    };
    let port = match port_raw {
        Some("") | None => None,
        Some(p) => {
            if !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let num: u32 = p.parse().ok()?;
            if num > 65535 {
                return None;
            }
            let is_default = (scheme == "http" && num == 80) || (scheme == "https" && num == 443);
            if is_default {
                None
            } else {
                Some(num.to_string())
            }
        }
    };
    let host = if is_special {
        let lower = host_raw.to_ascii_lowercase();
        if lower.is_empty()
            || lower.contains(' ')
            || lower.contains('\t')
            || lower.chars().any(|c| matches!(c, '\0'..='\x1f' | '\x7f'))
        {
            return None;
        }
        lower
    } else {
        host_raw.to_ascii_lowercase()
    };

    let mut rest = &after_slashes[auth_end..];
    let fragment = if let Some(idx) = rest.find('#') {
        let f = &rest[idx + 1..];
        rest = &rest[..idx];
        Some(f.to_string())
    } else {
        None
    };
    let query = if let Some(idx) = rest.find('?') {
        let q = &rest[idx + 1..];
        rest = &rest[..idx];
        Some(q.to_string())
    } else {
        None
    };
    let path = if rest.is_empty() {
        if is_special {
            "/".to_string()
        } else {
            String::new()
        }
    } else if is_special {
        rest.replace('\\', "/")
    } else {
        rest.to_string()
    };
    Some(ParsedUrl {
        scheme,
        host,
        port,
        path,
        query,
        fragment,
    })
}

fn parse_query_params(query: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let q = query.strip_prefix('?').unwrap_or(query);
    if q.is_empty() {
        return map;
    }
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let dk = String::from_utf8_lossy(&decode_percent_bytes(k, true).unwrap_or_default())
            .into_owned();
        let dv = String::from_utf8_lossy(&decode_percent_bytes(v, true).unwrap_or_default())
            .into_owned();
        map.entry(dk).or_insert(dv);
    }
    map
}

// --- account-mgt-store.ts ----------------------------------------------------

/// Port of `asAccountStatus` (`src/main/extensions/account-mgt-store.ts:49`).
pub fn as_account_status(value: Value) -> Result<Value, String> {
    if let Some(s) = value.as_str()
        && matches!(s, "planned" | "awaiting-code" | "active" | "disabled")
    {
        return Ok(Value::String(s.to_string()));
    }
    Err("Status must be one of: planned, awaiting-code, active, disabled".to_string())
}

/// Port of `asAccountId` (`src/main/extensions/account-mgt-store.ts:56`).
pub fn as_account_id(value: Value) -> Result<String, String> {
    let Some(s) = value.as_str() else {
        return Err("Account id must be text".to_string());
    };
    let trimmed = trim_js(s);
    if utf16_len(trimmed) > 128 {
        return Err("Account id must be at most 128 characters".to_string());
    }
    if trimmed
        .chars()
        .any(|c| matches!(c, '\u{0000}'..='\u{001F}' | '\u{007F}'))
    {
        return Err("Account id must not contain control characters".to_string());
    }
    if trimmed.is_empty() {
        return Err("Account id is required".to_string());
    }
    Ok(trimmed.to_string())
}

// --- api-studio-store.ts -----------------------------------------------------

const SENSITIVE_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
    "x-api-key",
    "x-auth-token",
    "api-key",
];

/// Port of `redactRequestForHistory` (`src/main/extensions/api-studio-store.ts:123`).
pub fn redact_request_for_history(request: Value) -> Result<Value, String> {
    let Some(req_obj) = request.as_object() else {
        return Err("TypeError: Cannot read properties of null/non-object".to_string());
    };
    let Some(auth_val) = req_obj.get("auth") else {
        return Err("TypeError: Cannot read properties of undefined".to_string());
    };
    let Some(auth_obj) = auth_val.as_object() else {
        return Err("TypeError: Cannot spread non-object".to_string());
    };
    let Some(headers_arr) = req_obj.get("headers").and_then(|v| v.as_array()) else {
        return Err("TypeError: request.headers.filter is not a function".to_string());
    };

    let mut next_auth = auth_obj.clone();
    next_auth.insert("token".to_string(), Value::String(String::new()));
    next_auth.insert("password".to_string(), Value::String(String::new()));
    next_auth.insert("value".to_string(), Value::String(String::new()));

    let mut next_headers = Vec::new();
    for h in headers_arr {
        let Some(key) = h.get("key").and_then(|v| v.as_str()) else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'trim')".to_string(),
            );
        };
        let lower = trim_js(key).to_lowercase();
        if !SENSITIVE_HEADERS.contains(&lower.as_str()) {
            next_headers.push(h.clone());
        }
    }

    let is_query_apikey = auth_obj.get("type").and_then(|v| v.as_str()) == Some("apikey")
        && auth_obj.get("addTo").and_then(|v| v.as_str()) == Some("query");
    let next_params = if is_query_apikey {
        let Some(params_arr) = req_obj.get("params").and_then(|v| v.as_array()) else {
            return Err("TypeError: request.params.map is not a function".to_string());
        };
        let auth_key = auth_obj.get("key");
        let mut out = Vec::with_capacity(params_arr.len());
        for p in params_arr {
            let Some(p_obj) = p.as_object() else {
                return Err("TypeError: param is not an object".to_string());
            };
            if p_obj.get("key") == auth_key {
                let mut cloned = p_obj.clone();
                cloned.insert("value".to_string(), Value::String(String::new()));
                out.push(Value::Object(cloned));
            } else {
                out.push(p.clone());
            }
        }
        Value::Array(out)
    } else {
        req_obj
            .get("params")
            .cloned()
            .unwrap_or_else(crate::js::undefined)
    };

    let mut next_req = req_obj.clone();
    next_req.insert("auth".to_string(), Value::Object(next_auth));
    next_req.insert("headers".to_string(), Value::Array(next_headers));
    next_req.insert("params".to_string(), next_params);
    Ok(Value::Object(next_req))
}

/// Port of `sanitizeApiStudioRequest` (`src/main/extensions/api-studio-store.ts:215`).
pub fn sanitize_api_studio_request(value: Value) -> Result<Value, String> {
    sanitize_request(&value, "Request")
}

fn require_record<'a>(v: &'a Value, label: &str) -> Result<&'a Map<String, Value>, String> {
    if crate::js::is_undefined(v) {
        return Err(format!("{label} must be an object"));
    }
    v.as_object()
        .ok_or_else(|| format!("{label} must be an object"))
}

fn require_list<'a>(v: Option<&'a Value>, label: &str, max: usize) -> Result<&'a [Value], String> {
    let Some(val) = v else {
        return Ok(&[]);
    };
    if crate::js::is_undefined(val) {
        return Ok(&[]);
    }
    let arr = val
        .as_array()
        .ok_or_else(|| format!("{label} must be an array"))?;
    if arr.len() > max {
        return Err(format!("{label} must contain at most {max} items"));
    }
    Ok(arr)
}

fn require_text(
    v: Option<&Value>,
    label: &str,
    max: usize,
    fallback: &str,
) -> Result<String, String> {
    let Some(val) = v else {
        return Ok(fallback.to_string());
    };
    if val.is_null() || crate::js::is_undefined(val) {
        return Ok(fallback.to_string());
    }
    let s = val
        .as_str()
        .ok_or_else(|| format!("{label} must be a string"))?;
    if utf16_len(s) > max {
        return Err(format!("{label} must be at most {max} characters"));
    }
    Ok(s.to_string())
}

fn require_identifier(v: Option<&Value>, label: &str) -> Result<String, String> {
    let id = require_text(v, label, 64, "")?;
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(format!("{label} must be a simple identifier"));
    }
    Ok(id)
}

fn opt_bool(v: Option<&Value>, fallback: bool) -> bool {
    v.and_then(|x| x.as_bool()).unwrap_or(fallback)
}

fn sanitize_method(v: Option<&Value>) -> Result<String, String> {
    let candidate = require_text(v, "Request method", 16, "GET")?.to_uppercase();
    if !matches!(
        candidate.as_str(),
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS"
    ) {
        return Err(format!("Unsupported request method: {candidate}"));
    }
    Ok(candidate)
}

fn sanitize_rows(v: Option<&Value>, label: &str, max: usize) -> Result<Vec<Value>, String> {
    let items = require_list(v, label, max)?;
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let row = require_record(item, &format!("{label}[{idx}]"))?;
        out.push(json!({
            "id": require_identifier(row.get("id"), &format!("{label}[{idx}].id"))?,
            "key": require_text(row.get("key"), &format!("{label}[{idx}].key"), 256, "")?,
            "value": require_text(row.get("value"), &format!("{label}[{idx}].value"), 8192, "")?,
            "enabled": opt_bool(row.get("enabled"), true),
        }));
    }
    Ok(out)
}

fn sanitize_auth(v: Option<&Value>) -> Result<Value, String> {
    let empty = Map::new();
    let input = match v {
        None => &empty,
        Some(val) if crate::js::is_undefined(val) => &empty,
        Some(val) => require_record(val, "Request auth")?,
    };
    let auth_type = require_text(input.get("type"), "Auth type", 16, "none")?;
    if !matches!(auth_type.as_str(), "none" | "bearer" | "basic" | "apikey") {
        return Err(format!("Unsupported auth type: {auth_type}"));
    }
    let add_to = if input.get("addTo").and_then(|x| x.as_str()) == Some("query") {
        "query"
    } else {
        "header"
    };
    Ok(json!({
        "type": auth_type,
        "token": require_text(input.get("token"), "Auth token", 8192, "")?,
        "username": require_text(input.get("username"), "Auth username", 1024, "")?,
        "password": require_text(input.get("password"), "Auth password", 8192, "")?,
        "key": require_text(input.get("key"), "Auth key", 256, "")?,
        "value": require_text(input.get("value"), "Auth value", 8192, "")?,
        "addTo": add_to,
    }))
}

fn sanitize_body(v: Option<&Value>) -> Result<Value, String> {
    let empty = Map::new();
    let input = match v {
        None => &empty,
        Some(val) if crate::js::is_undefined(val) => &empty,
        Some(val) => require_record(val, "Request body")?,
    };
    let mode = require_text(input.get("mode"), "Body mode", 16, "none")?;
    if !matches!(
        mode.as_str(),
        "none" | "json" | "text" | "form" | "multipart"
    ) {
        return Err(format!("Unsupported body mode: {mode}"));
    }
    Ok(json!({
        "mode": mode,
        "text": require_text(input.get("text"), "Body text", 120_000, "")?,
        "fields": sanitize_rows(input.get("fields"), "Body fields", 100)?,
    }))
}

fn sanitize_request(v: &Value, label: &str) -> Result<Value, String> {
    let input = require_record(v, label)?;
    let spec_id = require_text(input.get("specId"), &format!("{label}.specId"), 64, "")?;
    let op_id = require_text(
        input.get("operationId"),
        &format!("{label}.operationId"),
        256,
        "",
    )?;
    let mut out = Map::new();
    out.insert(
        "id".to_string(),
        Value::String(require_identifier(input.get("id"), &format!("{label}.id"))?),
    );
    out.insert(
        "name".to_string(),
        Value::String(require_text(
            input.get("name"),
            &format!("{label}.name"),
            160,
            "Untitled request",
        )?),
    );
    out.insert(
        "method".to_string(),
        Value::String(sanitize_method(input.get("method"))?),
    );
    out.insert(
        "url".to_string(),
        Value::String(require_text(
            input.get("url"),
            &format!("{label}.url"),
            4096,
            "",
        )?),
    );
    out.insert(
        "pathVars".to_string(),
        Value::Array(sanitize_rows(
            input.get("pathVars"),
            &format!("{label}.pathVars"),
            50,
        )?),
    );
    out.insert(
        "params".to_string(),
        Value::Array(sanitize_rows(
            input.get("params"),
            &format!("{label}.params"),
            100,
        )?),
    );
    out.insert(
        "headers".to_string(),
        Value::Array(sanitize_rows(
            input.get("headers"),
            &format!("{label}.headers"),
            100,
        )?),
    );
    out.insert("body".to_string(), sanitize_body(input.get("body"))?);
    out.insert("auth".to_string(), sanitize_auth(input.get("auth"))?);
    if !spec_id.is_empty() {
        out.insert("specId".to_string(), Value::String(spec_id));
    }
    if !op_id.is_empty() {
        out.insert("operationId".to_string(), Value::String(op_id));
    }
    Ok(Value::Object(out))
}

// --- clipboard-history.ts ----------------------------------------------------

fn clamp_cap(v: Option<&Value>, fallback: i64, min: i64, max: i64) -> i64 {
    let Some(val) = v else {
        return fallback;
    };
    if !val.is_number() {
        return fallback;
    }
    let n = val.as_f64().unwrap_or(f64::NAN);
    if !n.is_finite() {
        return fallback;
    }
    let floored = n.floor() as i64;
    floored.clamp(min, max)
}

/// Port of `capsFromSettings` (`src/main/extensions/clipboard-history.ts:72`).
pub fn caps_from_settings(settings: Option<Value>) -> Result<Value, String> {
    let obj = settings.as_ref().and_then(|v| v.as_object());
    Ok(json!({
        "text": clamp_cap(obj.and_then(|m| m.get("textCap")), 300, 1, 1_000),
        "image": clamp_cap(obj.and_then(|m| m.get("imageCap")), 30, 1, 100),
        "pinned": clamp_cap(obj.and_then(|m| m.get("pinnedCap")), 25, 1, 100),
    }))
}

// --- emulator-service.ts -----------------------------------------------------

/// Port of `parseDisplaySize` (`src/main/extensions/emulator-service.ts:19`).
pub fn parse_display_size(output: String) -> Result<Option<Value>, String> {
    if let Some((w, h)) = match_cur_size(&output) {
        return Ok(Some(json!({ "width": w, "height": h })));
    }
    if let Some((w, h)) = match_physical_size(&output) {
        return Ok(Some(json!({ "width": w, "height": h })));
    }
    Ok(None)
}

fn match_cur_size(output: &str) -> Option<(f64, f64)> {
    let bytes = output.as_bytes();
    let units: Vec<u16> = output.encode_utf16().collect();
    let mut byte_idx = 0usize;
    let mut u16_idx = 0usize;
    while byte_idx < bytes.len() {
        if (u16_idx == 0 || !is_js_word_u16(units[u16_idx - 1]))
            && output[byte_idx..].starts_with("cur=")
            && let Some((w, h)) = parse_w_x_h(&output[byte_idx + 4..])
        {
            return Some((w, h));
        }
        let ch = output[byte_idx..].chars().next()?;
        byte_idx += ch.len_utf8();
        u16_idx += ch.len_utf16();
    }
    None
}

fn match_physical_size(output: &str) -> Option<(f64, f64)> {
    for prefix in ["Physical size:", "Override size:"] {
        let mut start = 0;
        while let Some(rel) = output[start..].find(prefix) {
            let mut pos = start + rel + prefix.len();
            while pos < output.len() {
                let ch = output[pos..].chars().next()?;
                if is_js_whitespace(ch) {
                    pos += ch.len_utf8();
                } else {
                    break;
                }
            }
            if let Some((w, h)) = parse_w_x_h(&output[pos..]) {
                return Some((w, h));
            }
            start = start + rel + prefix.len();
        }
    }
    None
}

fn parse_w_x_h(s: &str) -> Option<(f64, f64)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= b.len() || b[i] != b'x' {
        return None;
    }
    let w: f64 = s[..i].parse().ok()?;
    let j_start = i + 1;
    let mut j = j_start;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j == j_start {
        return None;
    }
    let h: f64 = s[j_start..j].parse().ok()?;
    Some((w, h))
}

// --- mini-browser-store.ts ---------------------------------------------------

/// Port of `browserTabUrl` (`src/main/extensions/mini-browser-store.ts:38`).
pub fn browser_tab_url(text: String) -> Result<Option<String>, String> {
    let Some(parsed) = parse_basic_url(&text) else {
        return Ok(None);
    };
    if parsed.scheme != "https" && parsed.scheme != "http" {
        return Ok(None);
    }
    if parsed.host.is_empty() || parsed.host.contains(' ') || parsed.host.len() > 253 {
        return Ok(None);
    }
    let mut normalized = format!("{}://{}", parsed.scheme, parsed.host);
    if let Some(p) = &parsed.port {
        normalized.push(':');
        normalized.push_str(p);
    }
    normalized.push_str(&parsed.path);
    if let Some(q) = &parsed.query {
        normalized.push('?');
        normalized.push_str(q);
    }
    if let Some(f) = &parsed.fragment {
        normalized.push('#');
        normalized.push_str(f);
    }
    if utf16_len(&normalized) <= URL_MAX {
        Ok(Some(normalized))
    } else {
        Ok(None)
    }
}

/// Port of `miniTabTitle` (`src/main/extensions/mini-browser-store.ts:52`).
pub fn mini_tab_title(text: String, url: String) -> Result<String, String> {
    let mut trimmed = String::new();
    let mut in_ws = false;
    for ch in trim_js(&text).chars() {
        if is_js_whitespace(ch) {
            if !in_ws {
                trimmed.push(' ');
                in_ws = true;
            }
        } else {
            in_ws = false;
            trimmed.push(ch);
        }
    }
    let starts_http = (trimmed.len() >= 7
        && trimmed.as_bytes()[..7].eq_ignore_ascii_case(b"http://"))
        || (trimmed.len() >= 8 && trimmed.as_bytes()[..8].eq_ignore_ascii_case(b"https://"));
    if !trimmed.is_empty() && !starts_http {
        return Ok(utf16_slice(&trimmed, TITLE_MAX));
    }
    if let Some(parsed) = parse_basic_url(&url) {
        return Ok(parsed
            .host
            .strip_prefix("www.")
            .unwrap_or(&parsed.host)
            .to_string());
    }
    Ok(url)
}

/// Port of `asMiniEntryId` (`src/main/extensions/mini-browser-store.ts:63`).
pub fn as_mini_entry_id(value: Value) -> Result<String, String> {
    let Some(s) = value.as_str() else {
        return Err("Entry id must be a non-empty string".to_string());
    };
    let len = utf16_len(s);
    if len == 0 || len > 200 {
        return Err("Entry id must be a non-empty string".to_string());
    }
    Ok(s.to_string())
}

// --- package-store.ts --------------------------------------------------------

fn compare_versions(left: &str, right: &str) -> f64 {
    let lp: Vec<f64> = left
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(js_str_to_number)
        .collect();
    let rp: Vec<f64> = right
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(js_str_to_number)
        .collect();
    for idx in 0..SEMVER_PARTS {
        let l = lp.get(idx).copied().unwrap_or(0.0);
        let r = rp.get(idx).copied().unwrap_or(0.0);
        let diff = l - r;
        if diff != 0.0 {
            return diff;
        }
    }
    0.0
}

/// Port of `sortPackageViews` (`src/main/extensions/package-store.ts:423`).
/// Port of `sortPackageViews` (`src/main/extensions/package-store.ts:423`).
pub fn sort_package_views(views: Value) -> Result<Vec<Value>, String> {
    let mut items = match views {
        Value::Array(arr) => arr,
        Value::String(s) => s
            .encode_utf16()
            .map(|u| crate::js::utf16_string(&[u]))
            .collect(),
        _ => return Err("TypeError: views is not iterable".to_string()),
    };
    let mut err: Option<String> = None;
    crate::js::sort(&mut items, |left, right| {
        if err.is_some() {
            return 0.0;
        }
        if !is_plain_object(left) || !is_plain_object(right) {
            err = Some("TypeError: Cannot read properties of non-object".to_string());
            return 0.0;
        }
        let r_upd = right
            .get("updatedAt")
            .map(js_num_from_value)
            .unwrap_or(f64::NAN);
        let l_upd = left
            .get("updatedAt")
            .map(js_num_from_value)
            .unwrap_or(f64::NAN);
        let diff = r_upd - l_upd;
        let res = if diff != 0.0 && !diff.is_nan() {
            diff
        } else {
            let rv = right.get("version").and_then(|x| x.as_str());
            let lv = left.get("version").and_then(|x| x.as_str());
            match (rv, lv) {
                (Some(r), Some(l)) => compare_versions(r, l),
                _ => {
                    err = Some(
                        "TypeError: Cannot read properties of undefined (reading 'split')"
                            .to_string(),
                    );
                    0.0
                }
            }
        };
        if res.is_nan() { 0.0 } else { res }
    });
    if let Some(e) = err {
        return Err(e);
    }
    Ok(items)
}

// --- pay-guard-store.ts ------------------------------------------------------

/// Port of `isLeapYear` (`src/main/extensions/pay-guard-store.ts:95`).
pub fn is_leap_year(year: f64) -> Result<bool, String> {
    Ok((year % 4.0 == 0.0 && year % 100.0 != 0.0) || (year % 400.0 == 0.0))
}

/// Port of `daysInMonth` (`src/main/extensions/pay-guard-store.ts:99`).
pub fn days_in_month(year: f64, month: f64) -> Result<f64, String> {
    if month == 2.0 {
        return Ok(if is_leap_year(year)? { 29.0 } else { 28.0 });
    }
    if month == 4.0 || month == 6.0 || month == 9.0 || month == 11.0 {
        return Ok(30.0);
    }
    Ok(31.0)
}

fn parse_iso_date_parts(date_str: &str) -> Result<(i64, i64, i64), String> {
    let trimmed = trim_js(date_str);
    let b = trimmed.as_bytes();
    if b.len() != 10
        || !b[0..4].iter().all(u8::is_ascii_digit)
        || b[4] != b'-'
        || !b[5..7].iter().all(u8::is_ascii_digit)
        || b[7] != b'-'
        || !b[8..10].iter().all(u8::is_ascii_digit)
    {
        return Err(format!(
            "Invalid ISO date format (expected YYYY-MM-DD): \"{date_str}\""
        ));
    }
    let year: i64 = trimmed[0..4].parse().unwrap_or(0);
    let month: i64 = trimmed[5..7].parse().unwrap_or(0);
    let day: i64 = trimmed[8..10].parse().unwrap_or(0);
    if !(1..=12).contains(&month) {
        return Err(format!("Invalid month in date: {month}"));
    }
    let max_day = days_in_month(year as f64, month as f64)? as i64;
    if day < 1 || day > max_day {
        return Err(format!(
            "Invalid day in date: {day} for year {year}, month {month}"
        ));
    }
    Ok((year, month, day))
}

/// Port of `parseIsoDate` (`src/main/extensions/pay-guard-store.ts:107`).
pub fn parse_iso_date(date_str: String) -> Result<Value, String> {
    let (year, month, day) = parse_iso_date_parts(&date_str)?;
    Ok(json!({ "year": year, "month": month, "day": day }))
}

/// Port of `formatIsoDate` (`src/main/extensions/pay-guard-store.ts:119`).
pub fn format_iso_date(year: f64, month: f64, day: f64) -> Result<String, String> {
    let y = pad_start(&js_number_to_string(year), 4, '0');
    let m = pad_start(&js_number_to_string(month), 2, '0');
    let d = pad_start(&js_number_to_string(day), 2, '0');
    Ok(format!("{y}-{m}-{d}"))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if (0..=99).contains(&year) {
        year + 1900
    } else {
        year
    };
    let y = y - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2), m, d)
}

/// Port of `differenceInDays` (`src/main/extensions/pay-guard-store.ts:133`).
pub fn difference_in_days(from_date_iso: String, to_date_iso: String) -> Result<f64, String> {
    let (fy, fm, fd) = parse_iso_date_parts(&from_date_iso)?;
    let (ty, tm, td) = parse_iso_date_parts(&to_date_iso)?;
    let from_days = days_from_civil(fy, fm, fd);
    let to_days = days_from_civil(ty, tm, td);
    Ok((to_days - from_days) as f64)
}

/// Port of `advanceRenewalDate` (`src/main/extensions/pay-guard-store.ts:150`).
pub fn advance_renewal_date(
    current_date_str: String,
    cycle: String,
    billing_day: Option<f64>,
) -> Result<Option<Value>, String> {
    if cycle == "one-time" {
        return Ok(None);
    }
    let (year, month, day) = parse_iso_date_parts(&current_date_str)?;
    let target_billing_day = match billing_day {
        Some(bd) if (1.0..=31.0).contains(&bd) => bd,
        _ => day as f64,
    };

    if cycle == "weekly" {
        let next_days = days_from_civil(year, month, day) + 7;
        let (ny, nm, nd) = civil_from_days(next_days);
        let next_renewal_date = format_iso_date(ny as f64, nm as f64, nd as f64)?;
        return Ok(Some(json!({
            "nextRenewalDate": next_renewal_date,
            "billingDay": crate::js::number(target_billing_day),
        })));
    }
    if cycle == "monthly" {
        let next_year = if month == 12 { year + 1 } else { year };
        let next_month = if month == 12 { 1 } else { month + 1 };
        let max_days = days_in_month(next_year as f64, next_month as f64)?;
        let next_day = target_billing_day.min(max_days);
        let next_renewal_date = format_iso_date(next_year as f64, next_month as f64, next_day)?;
        return Ok(Some(json!({
            "nextRenewalDate": next_renewal_date,
            "billingDay": crate::js::number(target_billing_day),
        })));
    }
    if cycle == "yearly" {
        let next_year = year + 1;
        let max_days = days_in_month(next_year as f64, month as f64)?;
        let next_day = target_billing_day.min(max_days);
        let next_renewal_date = format_iso_date(next_year as f64, month as f64, next_day)?;
        return Ok(Some(json!({
            "nextRenewalDate": next_renewal_date,
            "billingDay": crate::js::number(target_billing_day),
        })));
    }
    Ok(None)
}

/// Port of `validateSubscriptionInput` (`src/main/extensions/pay-guard-store.ts:189`).
pub fn validate_subscription_input(input: Value) -> Result<Value, String> {
    if !is_js_truthy(&input) {
        return Err("Subscription input must be an object".to_string());
    }
    let Some(record) = input.as_object() else {
        return Err("Subscription input must be an object".to_string());
    };

    let raw_name = record
        .get("name")
        .and_then(|v| v.as_str())
        .map(trim_js)
        .unwrap_or("");
    if raw_name.is_empty() {
        return Err("Subscription name is required".to_string());
    }
    if utf16_len(raw_name) > 100 {
        return Err("Subscription name must be 100 characters or fewer".to_string());
    }

    let raw_amount = record
        .get("amount")
        .map(js_num_from_value)
        .unwrap_or(f64::NAN);
    if raw_amount.is_nan() || !raw_amount.is_finite() || raw_amount < 0.0 {
        return Err("Subscription amount must be a positive number".to_string());
    }
    let amount = (raw_amount * 100.0).round() / 100.0;

    let raw_currency = record
        .get("currency")
        .and_then(|v| v.as_str())
        .map(|s| trim_js(s).to_uppercase())
        .unwrap_or_else(|| "USD".to_string());
    let currency = if (2..=5).contains(&utf16_len(&raw_currency)) {
        raw_currency
    } else {
        "USD".to_string()
    };

    let raw_date = record
        .get("nextRenewalDate")
        .and_then(|v| v.as_str())
        .map(trim_js)
        .unwrap_or("");
    if raw_date.is_empty() {
        return Err("Next renewal date is required".to_string());
    }
    let (_, _, parsed_day) = parse_iso_date_parts(raw_date)?;

    let raw_cycle = record
        .get("cycle")
        .and_then(|v| v.as_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "monthly".to_string());
    if !matches!(
        raw_cycle.as_str(),
        "weekly" | "monthly" | "yearly" | "one-time"
    ) {
        return Err("Cycle must be weekly, monthly, yearly, or one-time".to_string());
    }

    let raw_reminder = match record.get("reminderDays") {
        None => 3.0,
        Some(v) if crate::js::is_undefined(v) => 3.0,
        Some(v) => js_num_from_value(v),
    };
    let reminder_days = if is_js_integer(raw_reminder) && (0.0..=30.0).contains(&raw_reminder) {
        raw_reminder
    } else {
        3.0
    };

    let raw_status = record
        .get("status")
        .and_then(|v| v.as_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "active".to_string());
    if !matches!(raw_status.as_str(), "active" | "paused" | "cancelled") {
        return Err("Status must be active, paused, or cancelled".to_string());
    }

    let notes = record
        .get("notes")
        .and_then(|v| v.as_str())
        .map(|s| utf16_slice(trim_js(s), 500))
        .unwrap_or_default();
    let url = record
        .get("url")
        .and_then(|v| v.as_str())
        .map(|s| utf16_slice(trim_js(s), 1000))
        .unwrap_or_default();

    let billing_day = match record.get("billingDay") {
        Some(v) if v.is_number() => {
            let n = v.as_f64().unwrap_or(f64::NAN);
            if (1.0..=31.0).contains(&n) {
                n
            } else {
                parsed_day as f64
            }
        }
        _ => parsed_day as f64,
    };

    Ok(json!({
        "name": raw_name,
        "amount": crate::js::number(amount),
        "currency": currency,
        "nextRenewalDate": raw_date,
        "billingDay": crate::js::number(billing_day),
        "cycle": raw_cycle,
        "reminderDays": crate::js::number(reminder_days),
        "status": raw_status,
        "notes": notes,
        "url": url,
    }))
}

// --- phone-audio-network.ts --------------------------------------------------

fn contains_word_ascii_ci(haystack: &str, word: &[u8]) -> bool {
    let units: Vec<u16> = haystack.encode_utf16().collect();
    let lower = haystack.to_ascii_lowercase();
    let mut byte_idx = 0usize;
    let mut u16_idx = 0usize;
    while byte_idx < lower.len() {
        if (u16_idx == 0 || !is_js_word_u16(units[u16_idx - 1]))
            && lower.as_bytes()[byte_idx..].starts_with(word)
        {
            let after_u16 = u16_idx + word.len();
            if after_u16 >= units.len() || !is_js_word_u16(units[after_u16]) {
                return true;
            }
        }
        let ch = lower[byte_idx..].chars().next().unwrap();
        byte_idx += ch.len_utf8();
        u16_idx += ch.len_utf16();
    }
    false
}

/// Port of `isVirtualAdapterName` (`src/main/extensions/phone-audio-network.ts:31`).
pub fn is_virtual_adapter_name(name: String) -> Result<bool, String> {
    let lower = name.to_ascii_lowercase();
    let substrings = [
        "vethernet",
        "hyper-v",
        "default switch",
        "vmware",
        "vmnet",
        "virtualbox",
        "vboxnet",
        "docker",
        "tailscale",
        "wireguard",
        "zerotier",
        "tap-windows",
        "hamachi",
        "npcap",
        "bluetooth",
        "teredo",
        "isatap",
        "loopback",
        "km-test",
        "miniport",
    ];
    if substrings.iter().any(|p| lower.contains(p)) {
        return Ok(true);
    }
    Ok(contains_word_ascii_ci(&name, b"wsl"))
}

/// Port of `isVirtualMac` (`src/main/extensions/phone-audio-network.ts:35`).
pub fn is_virtual_mac(mac: Option<String>) -> Result<bool, String> {
    let Some(m) = mac else {
        return Ok(false);
    };
    if m.is_empty() {
        return Ok(false);
    }
    let lower = m.to_lowercase();
    Ok([
        "00:15:5d:",
        "00:50:56:",
        "00:0c:29:",
        "00:05:69:",
        "08:00:27:",
        "0a:00:27:",
    ]
    .iter()
    .any(|p| lower.starts_with(p)))
}

fn parse_ipv4_octets(ip: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0u8; 4];
    for (idx, part) in parts.iter().enumerate() {
        let n = js_str_to_number(part);
        if !is_js_integer(n) || !(0.0..=255.0).contains(&n) {
            return None;
        }
        out[idx] = n as u8;
    }
    Some(out)
}

/// Port of `isUsableLocalIpv4` (`src/main/extensions/phone-audio-network.ts:41`).
pub fn is_usable_local_ipv4(address: String) -> Result<bool, String> {
    let Some([a, b, _, _]) = parse_ipv4_octets(&address) else {
        return Ok(false);
    };
    if a == 127 || (a == 169 && b == 254) || a == 0 {
        return Ok(false);
    }
    Ok(a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168))
}

/// Port of `classifyTransportKind` (`src/main/extensions/phone-audio-network.ts:55`).
pub fn classify_transport_kind(name: String, address: String) -> Result<String, String> {
    let lower = name.to_ascii_lowercase();
    let usb_substr = [
        "rndis",
        "remote ndis",
        "android",
        "tether",
        "mobile",
        "cellular",
        "pixel",
        "galaxy",
        "xiaomi",
        "oneplus",
    ];
    let usb_words: &[&[u8]] = &[b"usb", b"ncm", b"ecm"];
    if usb_substr.iter().any(|p| lower.contains(p))
        || usb_words.iter().any(|w| contains_word_ascii_ci(&name, w))
    {
        return Ok("usb".to_string());
    }
    if address.starts_with("192.168.42.") || address.starts_with("192.168.137.") {
        return Ok("usb".to_string());
    }
    if lower.contains("wifi")
        || lower.contains("wi-fi")
        || lower.contains("wlan")
        || lower.contains("wireless")
        || lower.contains("802.11")
    {
        return Ok("wifi".to_string());
    }
    Ok("ethernet".to_string())
}

/// Port of `buildConnectionUrl` (`src/main/extensions/phone-audio-network.ts:116`).
pub fn build_connection_url(address: String, port: f64, token: String) -> Result<String, String> {
    Ok(format!(
        "http://{}:{}/?token={}",
        address,
        js_number_to_string(port),
        encode_uri_component(&token)
    ))
}

/// Port of `normalizeRemoteIp` (`src/main/extensions/phone-audio-network.ts:136`).
pub fn normalize_remote_ip(raw_ip: Option<String>) -> Result<String, String> {
    let Some(raw) = raw_ip else {
        return Ok(String::new());
    };
    if raw.is_empty() {
        return Ok(String::new());
    }
    let trimmed = trim_js(&raw);
    Ok(trimmed
        .strip_prefix("::ffff:")
        .unwrap_or(trimmed)
        .to_string())
}

/// Port of `isAllowedLocalRemoteIp` (`src/main/extensions/phone-audio-network.ts:147`).
pub fn is_allowed_local_remote_ip(raw_ip: Option<String>) -> Result<bool, String> {
    let ip = normalize_remote_ip(raw_ip)?;
    if ip.is_empty() {
        return Ok(false);
    }
    if ip == "::1" {
        return Ok(true);
    }
    let lower = ip.to_lowercase();
    if lower.starts_with("fc") || lower.starts_with("fd") || lower.starts_with("fe80:") {
        return Ok(true);
    }
    let Some([a, b, _, _]) = parse_ipv4_octets(&ip) else {
        return Ok(false);
    };
    Ok(a == 127
        || a == 10
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 169 && b == 254))
}

fn ipv4_to_int(ip: &str) -> Option<u32> {
    let [a, b, c, d] = parse_ipv4_octets(ip)?;
    Some((u32::from(a) << 24) | (u32::from(b) << 16) | (u32::from(c) << 8) | u32::from(d))
}

/// Port of `classifyRemoteTransport` (`src/main/extensions/phone-audio-network.ts:172`).
pub fn classify_remote_transport(
    raw_ip: Option<String>,
    interfaces: Value,
) -> Result<Value, String> {
    let ip = normalize_remote_ip(raw_ip)?;
    let Some(ip_int) = ipv4_to_int(&ip) else {
        return Ok(Value::String("unknown".to_string()));
    };
    let list = match interfaces {
        Value::Array(arr) => arr,
        Value::String(s) => s
            .encode_utf16()
            .map(|u| crate::js::utf16_string(&[u]))
            .collect(),
        _ => return Err("TypeError: interfaces is not iterable".to_string()),
    };
    for iface in list {
        let Some(addr) = iface.get("address").and_then(|v| v.as_str()) else {
            return Err("TypeError: Cannot read properties of non-string address".to_string());
        };
        let Some(netmask) = iface.get("netmask").and_then(|v| v.as_str()) else {
            return Err("TypeError: Cannot read properties of non-string netmask".to_string());
        };
        let Some(iface_int) = ipv4_to_int(addr) else {
            continue;
        };
        let Some(mask_int) = ipv4_to_int(netmask) else {
            continue;
        };
        if (ip_int & mask_int) == (iface_int & mask_int) {
            return Ok(iface
                .get("kind")
                .cloned()
                .unwrap_or_else(crate::js::undefined));
        }
    }
    Ok(Value::String("unknown".to_string()))
}

// --- starter-kit.ts ----------------------------------------------------------

const STARTER_KIT_ROOT: &str = "nd-extension-starter";

const STARTER_MANIFEST: &str = r#"{
  "protocol": "nd.extension/1",
  "id": "dev.my-first-extension",
  "name": "My First Extension",
  "description": "My own ND extension, started from the downloadable starter kit: one launcher command that saves a note, a schema-driven list view over those notes, and an instruction-only skill. Rename the id, make it yours, and ship it.",
  "version": "0.1.0",
  "apiVersion": 1,
  "contexts": ["personal", "company", "project"],
  "permissions": ["notes.read", "notes.write"],
  "contributions": {
    "commands": [
      {
        "id": "save-note",
        "title": "Save a note",
        "description": "Save the launcher text as a note in the selected context.",
        "keywords": ["note", "save", "memo"],
        "host": "note.create",
        "contexts": ["personal", "company", "project"]
      },
      {
        "id": "open-notes",
        "title": "Open my notes",
        "description": "Open the notes list view.",
        "keywords": ["notes", "list", "open"],
        "host": "note.search",
        "openViewId": "my-notes",
        "contexts": ["personal", "company", "project"]
      }
    ],
    "views": [
      {
        "id": "my-notes",
        "title": "My notes",
        "description": "No notes yet. Run Save a note from the launcher.",
        "kind": "list",
        "host": "note.search",
        "itemTitleKey": "title",
        "itemBodyKey": "body",
        "contexts": ["personal", "company", "project"],
        "actions": [
          { "id": "note-open", "title": "Open note", "host": "note.open" }
        ]
      }
    ],
    "skills": [
      {
        "id": "my-extension-walkthrough",
        "title": "My Extension walkthrough",
        "description": "Instruction-only skill describing this package. No code runs.",
        "instructions": "My First Extension is a starter nd.extension/1 package. It saves notes with note.create, lists them in a view backed by note.search, and opens one with note.open. Every contribution calls an allowlisted ND host method through the invocation broker, which enforces the declared permissions and grants. Extend it by adding contributions that reference other host methods from the authoring guide, declaring each method's permission in the manifest.",
        "contexts": ["personal", "company", "project"]
      }
    ]
  }
}
"#;

const STARTER_README: &str = concat!(
    "# My First Extension\n\n",
    "This folder is a **complete, installable ND extension** (`nd.extension/1`). There is\n",
    "nothing to build and nothing to configure \u{2014} the manifest below is the whole\n",
    "package. Unzip it anywhere, install it, then make it yours.\n\n",
    "## What is inside\n\n",
    "| File | What it is |\n",
    "| --- | --- |\n",
    "| `nd-extension.json` | The manifest: identity, permissions, and every contribution (commands, views, skills) |\n",
    "| `README.md` | This file |\n",
    "| `.gitignore` | Sensible defaults for a repo that may grow an executable tool later |\n\n",
    "The starter ships three declarative contributions:\n\n",
    "1. **Save a note** \u{2014} a launcher command backed by ND's `note.create` host method.\n",
    "2. **My notes** \u{2014} a schema-driven list view over `note.search`; ND renders the rows, no UI code.\n",
    "3. **A walkthrough skill** \u{2014} instruction-only context for ND Agent.\n\n",
    "## Install it right now\n\n",
    "1. Open ND, go to **Extensions**, and choose **Install local\u{2026}**\n",
    "2. Select **this folder** (the one containing `nd-extension.json`).\n",
    "3. Open the launcher and type \"Save a note\" \u{2014} that is your extension running.\n\n",
    "## Make it yours\n\n",
    "- Open `nd-extension.json` and change `id`, `name`, `description`, and `version`.\n",
    "  The `id` is the package's identity \u{2014} keep the `yourname.something` shape.\n",
    "- Add commands, views, and skills that reference other ND host methods. Every\n",
    "  host method maps to one permission; declare each in `permissions` or ND will\n",
    "  refuse to install the manifest.\n",
    "- Later, tools can attach an executable runtime (a local command ND spawns and\n",
    "  supervises). The authoring guide covers the contract.\n\n",
    "## Iterate\n\n",
    "- Edit the manifest, then reinstall: **Extensions \u{2192} Install local\u{2026}** again, or\n",
    "  use the package's update action. ND re-validates everything on install.\n",
    "- No build step, no watcher \u{2014} save the file and reinstall.\n\n",
    "## Own it with git\n\n",
    "```sh\ngit init\ngit add -A\ngit commit -m \"Start my ND extension\"\n```\n\n",
    "From here it is a normal repository: branch, tag releases, host it anywhere.\n",
    "The folder layout is the distribution format, so what you commit is what you\n",
    "install.\n\n",
    "## Learn more\n\n",
    "- In-app: **Extensions \u{2192} Extension developer guide** (Overview and the full\n",
    "  authoring guide ship with every ND build).\n",
    "- The host-method table in the authoring guide lists every capability an\n",
    "  extension can call, with the permission each one requires.\n"
);

const STARTER_GITIGNORE: &str = "# OS noise
.DS_Store
Thumbs.db

# Tool runtimes you may add later (local installs, logs)
node_modules/
*.log

# Local scratch \u{2014} never commit real API keys or tokens
.env
.env.*
";

/// Port of `starterKitFiles` (`src/main/extensions/starter-kit.ts:143`).
pub fn starter_kit_files() -> Result<Vec<Value>, String> {
    Ok(vec![
        json!({ "path": format!("{STARTER_KIT_ROOT}/nd-extension.json"), "data": STARTER_MANIFEST }),
        json!({ "path": format!("{STARTER_KIT_ROOT}/README.md"), "data": STARTER_README }),
        json!({ "path": format!("{STARTER_KIT_ROOT}/.gitignore"), "data": STARTER_GITIGNORE }),
    ])
}

// --- tic-tac-toe-store.ts / tutor-store.ts / wizard-chess-store.ts -----------

/// Port of `asTicTacToeOutcome` (`src/main/extensions/tic-tac-toe-store.ts:9`).
pub fn as_tic_tac_toe_outcome(value: Value) -> Result<String, String> {
    match value.as_str() {
        Some(s @ ("win" | "loss" | "draw")) => Ok(s.to_string()),
        _ => Err("Outcome must be win, loss, or draw".to_string()),
    }
}

/// Port of `asTutorLessonStatus` (`src/main/extensions/tutor-store.ts:79`).
pub fn as_tutor_lesson_status(value: Value) -> Result<String, String> {
    match value.as_str() {
        Some(s @ ("pending" | "in_progress" | "completed" | "needs_retry")) => Ok(s.to_string()),
        _ => Ok("in_progress".to_string()),
    }
}

/// Port of `asWizardChessOutcome` (`src/main/extensions/wizard-chess-store.ts:9`).
pub fn as_wizard_chess_outcome(value: Value) -> Result<String, String> {
    match value.as_str() {
        Some(s @ ("win" | "loss" | "draw")) => Ok(s.to_string()),
        _ => Err("Outcome must be win, loss, or draw".to_string()),
    }
}

// --- translate-service.ts ----------------------------------------------------

const LANGUAGE_CODES: &[&str] = &[
    "auto", "en", "km", "zh-CN", "zh-TW", "ja", "ko", "es", "fr", "de", "it", "pt", "ru", "ar",
    "hi", "vi", "id", "nl", "tr", "uk",
];

fn is_browser_translate_provider(p: &str) -> bool {
    matches!(p, "google" | "chatgpt" | "gemini")
}

fn is_llm_provider(p: &str) -> bool {
    p.starts_with("llm:") && p.len() > 4
}

fn is_image_data_url(value: &str) -> bool {
    if utf16_len(value) > ND_TRANSLATE_MAX_IMAGE_LENGTH {
        return false;
    }
    let Some(rest) = value.strip_prefix("data:image/") else {
        return false;
    };
    let rest = rest
        .strip_prefix("png;base64,")
        .or_else(|| rest.strip_prefix("jpeg;base64,"))
        .or_else(|| rest.strip_prefix("jpg;base64,"))
        .or_else(|| rest.strip_prefix("gif;base64,"))
        .or_else(|| rest.strip_prefix("webp;base64,"));
    let Some(b64) = rest else {
        return false;
    };
    let b = b64.as_bytes();
    let eq_count = b.iter().rev().take_while(|&&c| c == b'=').count();
    if eq_count > 2 || b.len() <= eq_count {
        return false;
    }
    b[..b.len() - eq_count]
        .iter()
        .all(|c| c.is_ascii_alphanumeric() || *c == b'+' || *c == b'/')
}

/// Port of `translateRequest` (`src/main/extensions/translate-service.ts:16`).
pub fn translate_request(input: Value) -> Result<Value, String> {
    if input.is_null() || crate::js::is_undefined(&input) {
        return Err("TypeError: Cannot read properties of null/undefined".to_string());
    }
    let empty = Map::new();
    let obj = input.as_object().unwrap_or(&empty);
    let provider_val = obj
        .get("provider")
        .filter(|v| !v.is_null() && !crate::js::is_undefined(v));
    let raw_provider = match provider_val {
        None => "google",
        Some(v) => v.as_str().ok_or_else(|| {
            "Choose Google Translate, ChatGPT, Gemini, or an LLM provider from Settings".to_string()
        })?,
    };
    if !is_browser_translate_provider(raw_provider) && !is_llm_provider(raw_provider) {
        return Err(
            "Choose Google Translate, ChatGPT, Gemini, or an LLM provider from Settings"
                .to_string(),
        );
    }

    let text_val = obj
        .get("text")
        .filter(|v| !v.is_null() && !crate::js::is_undefined(v));
    let text = match text_val {
        None => "",
        Some(v) => v.as_str().ok_or_else(|| {
            format!("Translation text must be at most {ND_TRANSLATE_MAX_TEXT} characters")
        })?,
    };
    if utf16_len(text) > ND_TRANSLATE_MAX_TEXT {
        return Err(format!(
            "Translation text must be at most {ND_TRANSLATE_MAX_TEXT} characters"
        ));
    }

    let src_val = obj
        .get("sourceLanguage")
        .filter(|v| !v.is_null() && !crate::js::is_undefined(v));
    let source_language = match src_val {
        None => "auto",
        Some(v) => v
            .as_str()
            .ok_or_else(|| "Choose a supported source language".to_string())?,
    };
    if !LANGUAGE_CODES.contains(&source_language) {
        return Err("Choose a supported source language".to_string());
    }

    let tgt_val = obj
        .get("targetLanguage")
        .filter(|v| !v.is_null() && !crate::js::is_undefined(v));
    let target_language = match tgt_val {
        None => "km",
        Some(v) => v
            .as_str()
            .ok_or_else(|| "Choose a supported target language".to_string())?,
    };
    if target_language == "auto" || !LANGUAGE_CODES.contains(&target_language) {
        return Err("Choose a supported target language".to_string());
    }

    let model = obj
        .get("model")
        .and_then(|v| v.as_str())
        .map(trim_js)
        .filter(|s| !s.is_empty());
    if let Some(m) = model
        && utf16_len(m) > 128
    {
        return Err("Model id is too long".to_string());
    }

    let images = match obj.get("images") {
        Some(v) if !crate::js::is_undefined(v) => {
            let arr = v
                .as_array()
                .ok_or_else(|| format!("Attach at most {ND_TRANSLATE_MAX_IMAGES} images"))?;
            if arr.len() > ND_TRANSLATE_MAX_IMAGES {
                return Err(format!("Attach at most {ND_TRANSLATE_MAX_IMAGES} images"));
            }
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let Some(s) = item.as_str() else {
                    return Err(format!(
                        "Images must be pasted screenshots or photos under {} MB each",
                        ND_TRANSLATE_MAX_IMAGE_BYTES / 1024 / 1024
                    ));
                };
                if !is_image_data_url(s) {
                    return Err(format!(
                        "Images must be pasted screenshots or photos under {} MB each",
                        ND_TRANSLATE_MAX_IMAGE_BYTES / 1024 / 1024
                    ));
                }
                out.push(s.to_string());
            }
            Some(out)
        }
        _ => None,
    };

    let mut out = Map::new();
    out.insert("text".to_string(), Value::String(text.to_string()));
    out.insert(
        "provider".to_string(),
        Value::String(raw_provider.to_string()),
    );
    out.insert(
        "sourceLanguage".to_string(),
        Value::String(source_language.to_string()),
    );
    out.insert(
        "targetLanguage".to_string(),
        Value::String(target_language.to_string()),
    );
    if let Some(m) = model {
        out.insert("model".to_string(), Value::String(m.to_string()));
    }
    if let Some(imgs) = images {
        out.insert(
            "images".to_string(),
            Value::Array(imgs.into_iter().map(Value::String).collect()),
        );
    }
    Ok(Value::Object(out))
}

/// Port of `translationUrl` (`src/main/extensions/translate-service.ts:44`).
pub fn translation_url(request: Value) -> Result<String, String> {
    let provider = request
        .get("provider")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "TypeError: invalid provider".to_string())?;
    if is_llm_provider(provider) {
        return Err(
            "LLM providers are handled directly by ND, not through the ND browser".to_string(),
        );
    }
    match provider {
        "google" => {
            let sl = js_value_to_string(request.get("sourceLanguage"));
            let tl = js_value_to_string(request.get("targetLanguage"));
            let text = js_value_to_string(request.get("text"));
            Ok(format!(
                "https://translate.google.com/?sl={}&tl={}&text={}&op=translate",
                encode_form_url_component(&sl),
                encode_form_url_component(&tl),
                encode_form_url_component(&text),
            ))
        }
        "chatgpt" => Ok("https://chatgpt.com/".to_string()),
        "gemini" => Ok("https://gemini.google.com/app".to_string()),
        _ => Err("TypeError: Failed to construct 'URL': Invalid URL".to_string()),
    }
}

fn js_value_to_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(val) if crate::js::is_undefined(val) => "undefined".to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => js_number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

// --- webview-assets.ts -------------------------------------------------------

/// Port of `parseWebviewAssetUrl` (`src/main/extensions/webview-assets.ts:165`).
pub fn parse_webview_asset_url(raw_url: String) -> Result<Option<Value>, String> {
    let Some(parsed) = parse_basic_url(&raw_url) else {
        return Ok(None);
    };
    if parsed.scheme != "nd-extension-ui" {
        return Ok(None);
    }
    let token = parsed.host.to_lowercase();
    if token.len() != 48
        || !token
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Ok(None);
    }
    let trimmed_path = parsed.path.trim_start_matches('/');
    let raw_segments: Vec<&str> = trimmed_path.split('/').collect();
    let mut segments = Vec::with_capacity(raw_segments.len());
    for seg in raw_segments {
        segments.push(decode_uri_component(seg)?);
    }
    if segments.len() < 2 {
        return Ok(None);
    }
    let package_id = &segments[0];
    let rest = &segments[1..];
    let package_path = rest.join("/");
    if package_id.is_empty() || package_path.is_empty() {
        return Ok(None);
    }
    if rest
        .iter()
        .any(|seg| seg.is_empty() || seg == "." || seg == ".." || seg.contains('\\'))
    {
        return Ok(None);
    }
    Ok(Some(json!({
        "token": token,
        "packageId": package_id,
        "packagePath": package_path,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_webview_asset_and_tab_urls() {
        let tok = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let ok = parse_webview_asset_url(format!("nd-extension-ui://{tok}/dev.pkg/a%20b.js"))
            .unwrap()
            .unwrap();
        assert_eq!(ok["packageId"], "dev.pkg");
        assert_eq!(ok["packagePath"], "a b.js");
        assert!(
            parse_webview_asset_url(format!("nd-extension-ui://{tok}/dev.pkg/../x"))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            browser_tab_url("  HTTP://Example.COM:80/Watch?v=1  ".into()).unwrap(),
            Some("http://example.com/Watch?v=1".to_string())
        );
        assert!(
            browser_tab_url("ftp://example.com".into())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn pay_guard_date_math_and_validation() {
        assert!(is_leap_year(2024.0).unwrap());
        assert!(!is_leap_year(1900.0).unwrap());
        assert_eq!(days_in_month(2024.0, 2.0).unwrap(), 29.0);
        assert_eq!(
            difference_in_days("2024-02-28".into(), "2024-03-01".into()).unwrap(),
            2.0
        );
        let next = advance_renewal_date("2024-01-31".into(), "monthly".into(), Some(31.0))
            .unwrap()
            .unwrap();
        assert_eq!(next["nextRenewalDate"], "2024-02-29");
        let valid = validate_subscription_input(json!({
            "name": "Pro",
            "amount": 12.345,
            "nextRenewalDate": "2026-02-28"
        }))
        .unwrap();
        assert_eq!(valid["amount"], 12.35);
    }

    #[test]
    fn imap_mime_and_totp_helpers() {
        assert_eq!(
            normalize_totp_secret("otpauth://totp/Ex?secret=jbsw-y3dp-ehpk-3pxp".into()).unwrap(),
            "JBSWY3DPEHPK3PXP"
        );
        assert_eq!(
            decode_header("=?UTF-8?B?SGVsbG8=?= =?UTF-8?Q?World_1=21?=".into()).unwrap(),
            "Hello World 1!"
        );
        assert_eq!(
            html_to_text("<style>x{}</style><p>A &amp; B</p><br>C".into()).unwrap(),
            "A & B\n\nC"
        );
    }
}
