//! The Rust port of `src/main/os/`.

#![forbid(unsafe_code)]

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use url::Url;

const LIGHT_SWITCH_CLI: &str = "PowerToys.LightSwitch.CLI.exe";
const WALLPAPER_LINKS_SCHEMA: &str = "nd.wallpaper-links/1";
const WALLPAPER_LINK_TITLE_MAX: usize = 200;
const WALLPAPER_LINK_CATEGORY_MAX: usize = 40;
const COLLECTION_NAME_MAX: usize = 80;
const COLLECTION_DESCRIPTION_MAX: usize = 300;
const COLLECTIONS_MAX: usize = 50;
const COLLECTION_ENTRIES_MAX: usize = 500;

const EXTENSION_BY_CONTENT_TYPE: &[&str] = &[".png", ".jpg", ".webp", ".bmp"];
const SUPPORTED_WALLPAPER_EXTENSIONS: &[&str] = &[".png", ".jpg", ".jpeg", ".bmp", ".webp"];
const BLOCKED_HOSTNAME_SUFFIXES: &[&str] =
    &[".localhost", ".local", ".internal", ".lan", ".home.arpa"];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn mtime_ms(meta: &std::fs::Metadata) -> f64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| (d.as_secs() as f64) * 1000.0 + (d.subsec_nanos() as f64) / 1_000_000.0)
        .unwrap_or(0.0)
}

fn sha256_hex_16(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    hex::encode(&digest[..8])
}

/// Slice a string by UTF-16 code units, matching JS `String.prototype.slice(0, max_units)`.
fn slice_utf16_prefix(s: &str, max_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

/// Join path segments matching Node's `path.win32.join` on Windows (or `posix.join` elsewhere).
fn path_join(parts: &[&str]) -> String {
    if cfg!(windows) {
        win32_join(parts)
    } else {
        posix_join(parts)
    }
}

fn win32_join(parts: &[&str]) -> String {
    let mut joined = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if joined.is_empty() {
            joined.push_str(part);
        } else {
            joined.push('\\');
            joined.push_str(part);
        }
    }
    if joined.is_empty() {
        return ".".to_string();
    }
    win32_normalize(&joined)
}

fn win32_normalize(path: &str) -> String {
    let replaced: String = path
        .chars()
        .map(|c| if c == '/' { '\\' } else { c })
        .collect();
    if replaced.is_empty() {
        return ".".to_string();
    }
    let bytes = replaced.as_bytes();
    let len = bytes.len();
    let mut root_end = 0usize;
    let mut device = String::new();
    let mut is_absolute = false;

    if len >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        device = replaced[..2].to_string();
        root_end = 2;
        if len > 2 && bytes[2] == b'\\' {
            is_absolute = true;
            root_end = 3;
        }
    } else if let Some(rest) = replaced.strip_prefix("\\\\") {
        let trimmed = rest.trim_start_matches('\\');
        let sep_count = rest.len() - trimmed.len();
        if sep_count == 0 {
            // UNC or device path: \\server\share
            if let Some(first_slash) = trimmed.find('\\') {
                let server = &trimmed[..first_slash];
                let after_server = &trimmed[first_slash + 1..];
                let after_trimmed = after_server.trim_start_matches('\\');
                if !after_trimmed.is_empty() {
                    let share_len = after_trimmed.find('\\').unwrap_or(after_trimmed.len());
                    let share = &after_trimmed[..share_len];
                    device = format!("\\\\{server}\\{share}");
                    is_absolute = true;
                    root_end = replaced.len() - (after_trimmed.len() - share_len);
                    if root_end < replaced.len() && replaced.as_bytes()[root_end] == b'\\' {
                        root_end += 1;
                    }
                } else {
                    device = "\\\\".to_string();
                    is_absolute = true;
                    root_end = 2;
                }
            } else {
                device = "\\\\".to_string();
                is_absolute = true;
                root_end = 2;
            }
        } else {
            device = "\\".to_string();
            is_absolute = true;
            root_end = 2 + sep_count;
        }
    } else if replaced.starts_with('\\') {
        device = "\\".to_string();
        is_absolute = true;
        root_end = 1;
    }

    let trailing_sep = replaced.ends_with('\\');
    let tail = &replaced[root_end..];
    let mut stack: Vec<&str> = Vec::new();
    for seg in tail.split('\\') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if let Some(&last) = stack.last()
                && last != ".."
            {
                stack.pop();
                continue;
            }
            if !is_absolute {
                stack.push("..");
            }
        } else {
            stack.push(seg);
        }
    }

    let mut out = String::new();
    if !device.is_empty() {
        out.push_str(&device);
        if is_absolute && !device.ends_with('\\') {
            out.push('\\');
        }
    }
    if !is_absolute && device.is_empty() && replaced.contains(':') {
        let joined_tail = if stack.is_empty() {
            if trailing_sep {
                ".\\".to_string()
            } else {
                ".".to_string()
            }
        } else {
            let mut t = stack.join("\\");
            if trailing_sep && !t.ends_with('\\') {
                t.push('\\');
            }
            t
        };
        let jb = joined_tail.as_bytes();
        let tail_looks_drive = jb.len() >= 2 && jb[0].is_ascii_alphabetic() && jb[1] == b':';
        let colon_at_end_or_sep = replaced
            .match_indices(':')
            .any(|(idx, _)| idx + 1 == replaced.len() || replaced.as_bytes()[idx + 1] == b'\\');
        if tail_looks_drive || colon_at_end_or_sep {
            return format!(".\\{joined_tail}");
        }
    }
    if stack.is_empty() {
        if out.is_empty() {
            return if trailing_sep {
                ".\\".to_string()
            } else {
                ".".to_string()
            };
        }
        if !is_absolute && trailing_sep && !out.ends_with('\\') {
            out.push('\\');
        }
        return out;
    }
    out.push_str(&stack.join("\\"));
    if trailing_sep && !out.ends_with('\\') {
        out.push('\\');
    }
    out
}

fn posix_join(parts: &[&str]) -> String {
    let mut joined = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if joined.is_empty() {
            joined.push_str(part);
        } else {
            joined.push('/');
            joined.push_str(part);
        }
    }
    if joined.is_empty() {
        return ".".to_string();
    }
    let is_abs = joined.starts_with('/');
    let trailing = joined.ends_with('/');
    let mut stack: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if let Some(&last) = stack.last()
                && last != ".."
            {
                stack.pop();
                continue;
            }
            if !is_abs {
                stack.push("..");
            }
        } else {
            stack.push(seg);
        }
    }
    let mut out = if is_abs {
        "/".to_string()
    } else {
        String::new()
    };
    out.push_str(&stack.join("/"));
    if out.is_empty() {
        return if trailing {
            "./".to_string()
        } else {
            ".".to_string()
        };
    }
    if trailing && !out.ends_with('/') {
        out.push('/');
    }
    out
}

fn is_win32_absolute(p: &str) -> bool {
    let b = p.as_bytes();
    if p.starts_with('/') || p.starts_with('\\') {
        return true;
    }
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'/' || b[2] == b'\\')
}

fn path_basename(p: &str) -> &str {
    let trimmed = if cfg!(windows) {
        p.trim_end_matches(['/', '\\'])
    } else {
        p.trim_end_matches('/')
    };
    if trimmed.is_empty() {
        return "";
    }
    if cfg!(windows) {
        let b = trimmed.as_bytes();
        if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
            return "";
        }
        trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed)
    } else {
        trimmed.rsplit('/').next().unwrap_or(trimmed)
    }
}

fn path_dirname(p: &str) -> String {
    if cfg!(windows) {
        let b = p.as_bytes();
        if p.is_empty() {
            return ".".to_string();
        }
        let mut root_end = None;
        if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
            root_end = Some(if b.len() > 2 && (b[2] == b'/' || b[2] == b'\\') {
                3
            } else {
                2
            });
        } else if p.starts_with('/') || p.starts_with('\\') {
            root_end = Some(1);
        }
        let trimmed = p.trim_end_matches(['/', '\\']);
        if trimmed.is_empty() {
            return p[..1].to_string();
        }
        if let Some(re) = root_end
            && trimmed.len() <= re
        {
            return p[..re].to_string();
        }
        if let Some(pos) = trimmed.rfind(['/', '\\']) {
            if let Some(re) = root_end
                && pos < re
            {
                return p[..re].to_string();
            }
            if pos == 0 {
                return p[..1].to_string();
            }
            return trimmed[..pos].to_string();
        }
        root_end.map_or_else(|| ".".to_string(), |re| p[..re].to_string())
    } else {
        let trimmed = p.trim_end_matches('/');
        if trimmed.is_empty() {
            return if p.starts_with('/') {
                "/".to_string()
            } else {
                ".".to_string()
            };
        }
        match trimmed.rfind('/') {
            Some(0) => "/".to_string(),
            Some(pos) => trimmed[..pos].to_string(),
            None => ".".to_string(),
        }
    }
}

fn path_extname(name: &str) -> &str {
    // Match Node's path.extname on a filename
    let base = path_basename(name);
    let mut last_dot = None;
    let mut non_dot_seen = false;
    for (idx, ch) in base.char_indices() {
        if ch == '.' {
            if non_dot_seen {
                last_dot = Some(idx);
            }
        } else {
            non_dot_seen = true;
        }
    }
    match last_dot {
        Some(idx) => &base[idx..],
        None => "",
    }
}

fn js_to_string(v: &Value) -> String {
    if crate::js::is_undefined(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr.iter().map(js_to_string).collect::<Vec<_>>().join(","),
        Value::Object(obj) => {
            if let Some(n) = crate::js::as_number(v) {
                if n.is_nan() {
                    return "NaN".to_string();
                }
                if n.is_infinite() {
                    return if n.is_sign_positive() {
                        "Infinity".to_string()
                    } else {
                        "-Infinity".to_string()
                    };
                }
                return "0".to_string();
            }
            let _ = obj;
            "[object Object]".to_string()
        }
    }
}

fn normalize_wallpaper_category(raw: Option<&Value>) -> Option<String> {
    let raw = raw?;
    let s = raw.as_str()?;
    let collapsed: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    Some(slice_utf16_prefix(&collapsed, WALLPAPER_LINK_CATEGORY_MAX))
}

fn is_private_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() != 4
        || parts
            .iter()
            .any(|p| p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let mut octets = [0u16; 4];
    for (i, part) in parts.iter().enumerate() {
        let Ok(v) = part.parse::<u16>() else {
            return false;
        };
        if v > 255 {
            return false;
        }
        octets[i] = v;
    }
    let [a, b, _, _] = octets;
    if a == 0 || a == 10 || a == 127 {
        return true;
    }
    if a == 169 && b == 254 {
        return true;
    }
    if a == 172 && (16..=31).contains(&b) {
        return true;
    }
    if a == 192 && b == 168 {
        return true;
    }
    if a == 100 && (64..=127).contains(&b) {
        return true;
    }
    false
}

fn ipv4_from_mapped_hex_tail(tail: &str) -> Option<String> {
    let groups: Vec<&str> = tail.split(':').collect();
    if groups.is_empty() || groups.len() > 3 {
        return None;
    }
    let mut bytes = Vec::with_capacity(6);
    for group in groups {
        if group.is_empty()
            || group.len() > 4
            || !group
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return None;
        }
        let val = u16::from_str_radix(group, 16).ok()?;
        bytes.push((val >> 8) as u8);
        bytes.push((val & 0xff) as u8);
    }
    if bytes.len() != 4 {
        return None;
    }
    Some(format!(
        "{}.{}.{}.{}",
        bytes[0], bytes[1], bytes[2], bytes[3]
    ))
}

fn is_private_ipv6(host: &str) -> bool {
    let addr = host
        .strip_prefix('[')
        .unwrap_or(host)
        .strip_suffix(']')
        .unwrap_or(host)
        .to_ascii_lowercase();
    if addr == "::" || addr == "::1" {
        return true;
    }
    if addr.starts_with("fc") || addr.starts_with("fd") {
        return true;
    }
    if addr.starts_with("fe8")
        || addr.starts_with("fe9")
        || addr.starts_with("fea")
        || addr.starts_with("feb")
    {
        return true;
    }
    if let Some(tail) = addr.strip_prefix("::ffff:") {
        if tail.contains('.') {
            return is_private_ipv4(tail);
        }
        return ipv4_from_mapped_hex_tail(tail).is_some_and(|mapped| is_private_ipv4(&mapped));
    }
    false
}

fn is_private_hostname(hostname: &str) -> bool {
    let lower = hostname.to_ascii_lowercase();
    let host = lower.strip_suffix('.').unwrap_or(&lower);
    if host.is_empty() {
        return true;
    }
    if host == "localhost"
        || BLOCKED_HOSTNAME_SUFFIXES
            .iter()
            .any(|suffix| host.ends_with(suffix))
    {
        return true;
    }
    if host.contains(':') {
        return is_private_ipv6(host);
    }
    let dot_parts: Vec<&str> = host.split('.').collect();
    if dot_parts.len() == 4
        && dot_parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return is_private_ipv4(host);
    }
    false
}

fn parse_wallpaper_link_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter an image URL".to_string());
    }
    let url = Url::parse(trimmed).map_err(|_| "That is not a valid URL".to_string())?;
    if url.scheme() != "https" {
        return Err("Only https:// image links are supported".to_string());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Links with embedded credentials are not allowed".to_string());
    }
    let hostname = url.host_str().unwrap_or("");
    if is_private_hostname(hostname) {
        return Err("Links to local or private network addresses are not allowed".to_string());
    }
    if let Some(port) = url.port()
        && port != 443
    {
        return Err("Only the standard HTTPS port (443) is supported".to_string());
    }
    Ok(url)
}

fn parse_optional_https_url(raw: Option<&Value>) -> Option<String> {
    let s = raw?.as_str()?;
    if s.trim().is_empty() {
        return None;
    }
    parse_wallpaper_link_url(s).ok().map(|u| u.to_string())
}

fn title_for_url(url: &Url) -> String {
    let segments: Vec<&str> = url.path().split('/').filter(|s| !s.is_empty()).collect();
    if let Some(&last) = segments.last()
        && last.contains('.')
        && let Ok(decoded) = urlencoding_decode(last)
    {
        return slice_utf16_prefix(&decoded, 200);
    }
    url.host_str().unwrap_or("").to_string()
}

fn urlencoding_decode(s: &str) -> Result<String, ()> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(());
            }
            let hi = (bytes[i + 1] as char).to_digit(16).ok_or(())?;
            let lo = (bytes[i + 2] as char).to_digit(16).ok_or(())?;
            out.push(((hi << 4) | lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| ())
}

fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(
                char::from_digit((b >> 4) as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
            out.push(
                char::from_digit((b & 0xf) as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
        }
    }
    out
}

fn gnome_file_uri(path: &str) -> String {
    let absolute = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    let encoded: Vec<String> = absolute.split('/').map(encode_uri_component).collect();
    format!("file://{}", encoded.join("/"))
}

fn parse_wallpaper_links_bundle(raw: &Value) -> Result<Value, String> {
    let Some(record) = raw.as_object() else {
        return Err("Not a wallpaper links file".to_string());
    };
    if record.get("schema").and_then(|v| v.as_str()) != Some(WALLPAPER_LINKS_SCHEMA) {
        return Err(format!(
            "Unsupported links file format (expected {WALLPAPER_LINKS_SCHEMA})"
        ));
    }
    let name = match record.get("name").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => slice_utf16_prefix(s.trim(), 200),
        _ => "Wallpaper links".to_string(),
    };
    let description = record
        .get("description")
        .and_then(|v| v.as_str())
        .map(|s| slice_utf16_prefix(s, 500));
    let Some(raw_links) = record.get("links").and_then(|v| v.as_array()) else {
        return Err("The links file has no links array".to_string());
    };
    let mut links: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for entry in raw_links {
        let Some(item) = entry.as_object() else {
            continue;
        };
        let Some(raw_url) = item.get("url").and_then(|v| v.as_str()) else {
            continue;
        };
        let Ok(url) = parse_wallpaper_link_url(raw_url) else {
            continue;
        };
        let key = url.to_string();
        if !seen.insert(key.clone()) {
            continue;
        }
        let thumb = item
            .get("thumb")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .and_then(|s| parse_wallpaper_link_url(s).ok())
            .map(|u| u.to_string());
        let title = match item.get("title").and_then(|v| v.as_str()) {
            Some(s) if !s.trim().is_empty() => {
                slice_utf16_prefix(s.trim(), WALLPAPER_LINK_TITLE_MAX)
            }
            _ => url.host_str().unwrap_or("").to_string(),
        };
        let mut seed = Map::new();
        seed.insert("url".to_string(), Value::String(key));
        seed.insert("title".to_string(), Value::String(title));
        if let Some(t) = thumb {
            seed.insert("thumb".to_string(), Value::String(t));
        }
        if let Some(cat) = normalize_wallpaper_category(item.get("category")) {
            seed.insert("category".to_string(), Value::String(cat));
        }
        links.push(Value::Object(seed));
    }
    let collections = parse_bundle_collections(record.get("collections"));
    let mut out = Map::new();
    out.insert(
        "schema".to_string(),
        Value::String(WALLPAPER_LINKS_SCHEMA.to_string()),
    );
    out.insert("name".to_string(), Value::String(name));
    if let Some(desc) = description
        && !desc.is_empty()
    {
        out.insert("description".to_string(), Value::String(desc));
    }
    out.insert("links".to_string(), Value::Array(links));
    if !collections.is_empty() {
        out.insert("collections".to_string(), Value::Array(collections));
    }
    Ok(Value::Object(out))
}

fn parse_bundle_collections(raw: Option<&Value>) -> Vec<Value> {
    let Some(arr) = raw.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut collections = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    for entry in arr.iter().take(COLLECTIONS_MAX) {
        let Some(item) = entry.as_object() else {
            continue;
        };
        let collection_name = match item.get("name").and_then(|v| v.as_str()) {
            Some(s) => slice_utf16_prefix(s.trim(), COLLECTION_NAME_MAX),
            None => String::new(),
        };
        if collection_name.is_empty() || !seen_names.insert(collection_name.to_lowercase()) {
            continue;
        }
        let mut entries = Vec::new();
        let mut seen_refs: HashSet<String> = HashSet::new();
        if let Some(raw_entries) = item.get("entries").and_then(|v| v.as_array()) {
            for raw_entry in raw_entries.iter().take(COLLECTION_ENTRIES_MAX) {
                let Some(cand) = raw_entry.as_object() else {
                    continue;
                };
                if cand.get("kind").and_then(|v| v.as_str()) != Some("link") {
                    continue;
                }
                let Some(raw_ref) = cand.get("ref").and_then(|v| v.as_str()) else {
                    continue;
                };
                let Ok(parsed_ref) = parse_wallpaper_link_url(raw_ref) else {
                    continue;
                };
                let ref_str = parsed_ref.to_string();
                if !seen_refs.insert(ref_str.clone()) {
                    continue;
                }
                let thumb = parse_optional_https_url(cand.get("thumb"));
                let title = match cand.get("title").and_then(|v| v.as_str()) {
                    Some(s) if !s.trim().is_empty() => {
                        slice_utf16_prefix(s.trim(), WALLPAPER_LINK_TITLE_MAX)
                    }
                    _ => parsed_ref.host_str().unwrap_or("").to_string(),
                };
                let mut e = Map::new();
                if let Some(id) = cand.get("id").and_then(|v| v.as_str()) {
                    let trimmed = id.trim();
                    if !trimmed.is_empty() {
                        e.insert(
                            "id".to_string(),
                            Value::String(slice_utf16_prefix(trimmed, 64)),
                        );
                    }
                }
                e.insert("kind".to_string(), Value::String("link".to_string()));
                e.insert("ref".to_string(), Value::String(ref_str));
                e.insert("title".to_string(), Value::String(title));
                if let Some(t) = thumb {
                    e.insert("thumb".to_string(), Value::String(t));
                }
                entries.push(Value::Object(e));
            }
        }
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|s| !s.is_empty())
            .map(|s| slice_utf16_prefix(&s, COLLECTION_DESCRIPTION_MAX));
        let source_url = parse_optional_https_url(item.get("sourceUrl"));
        let mut col = Map::new();
        if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
            let trimmed = id.trim();
            if !trimmed.is_empty() {
                col.insert(
                    "id".to_string(),
                    Value::String(slice_utf16_prefix(trimmed, 64)),
                );
            }
        }
        col.insert("name".to_string(), Value::String(collection_name));
        if let Some(ca) = item.get("createdAt").and_then(crate::js::as_number)
            && ca.is_finite()
        {
            col.insert("createdAt".to_string(), crate::js::number(ca));
        }
        if let Some(desc) = description {
            col.insert("description".to_string(), Value::String(desc));
        }
        if let Some(su) = source_url {
            col.insert("sourceUrl".to_string(), Value::String(su));
        }
        if item.get("curated").and_then(|v| v.as_bool()) == Some(true) {
            col.insert("curated".to_string(), Value::Bool(true));
        }
        col.insert("entries".to_string(), Value::Array(entries));
        collections.push(Value::Object(col));
    }
    collections
}

/// Port of `lightSwitchCandidates` (`src/main/os/theme.ts:103`).
pub fn light_switch_candidates(env: Option<Value>) -> Result<Vec<String>, String> {
    let Some(env_val) = env else {
        return Err(
            "TypeError: Cannot read properties of null (reading 'ProgramFiles')".to_string(),
        );
    };
    let mut roots: Vec<String> = Vec::new();
    if crate::js::is_undefined(&env_val) {
        for key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(v) = std::env::var(key)
                && !v.trim().is_empty()
            {
                roots.push(v);
            }
        }
    } else if let Some(obj) = env_val.as_object() {
        for key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(v) = obj.get(key).and_then(|x| x.as_str())
                && !v.trim().is_empty()
            {
                roots.push(v.to_string());
            }
        }
    }
    let mut out = Vec::with_capacity(roots.len() * 2);
    for root in roots {
        out.push(path_join(&[&root, "PowerToys", LIGHT_SWITCH_CLI]));
        out.push(path_join(&[&root, "PowerToys", "bin", LIGHT_SWITCH_CLI]));
    }
    Ok(out)
}

/// Port of `lightSwitchMessage` (`src/main/os/theme.ts:144`).
pub fn light_switch_message(outcome: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&outcome) {
        return Err("TypeError: Cannot read properties of undefined (reading 'code')".to_string());
    }
    if outcome.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'code')".to_string());
    }
    let obj = outcome.as_object();
    let code = obj.and_then(|o| o.get("code")).and_then(|v| v.as_str());
    if code == Some("ENOENT") || code == Some("EACCES") {
        return Ok(json!({
            "message": "PowerToys Light Switch is not installed. OS Toolkit will use the Native backend.",
            "actionable": "install-powertoys"
        }));
    }
    if code == Some("ETIMEDOUT") {
        return Ok(json!({
            "message": "Light Switch did not answer in time. The theme may already have changed."
        }));
    }
    let exit_code = obj
        .and_then(|o| o.get("exitCode"))
        .and_then(crate::js::as_number)
        .filter(|n| n.is_finite() && n.fract() == 0.0)
        .map(|n| n as i64);
    Ok(match exit_code {
        Some(0) => json!({ "message": "PowerToys Light Switch applied the change." }),
        Some(1) => json!({
            "message": "Light Switch refused the change. Check its \"Apply dark mode to\" targets in PowerToys Settings."
        }),
        Some(2) => json!({
            "message": "Light Switch rejected the command. PowerToys may need an update."
        }),
        Some(3) => json!({
            "message": "Light Switch is turned off in PowerToys. Enable it there, or switch OS Toolkit to the Native backend.",
            "actionable": "switch-backend-native"
        }),
        Some(4) => json!({
            "message": "Light Switch timed out. The status was re-read, because the change may still have been applied."
        }),
        _ => json!({
            "message": "PowerToys Light Switch could not be reached. Switch OS Toolkit to the Native backend to keep scheduling.",
            "actionable": "switch-backend-native"
        }),
    })
}

/// Port of `parseLightSwitchStatus` (`src/main/os/theme.ts:192`).
pub fn parse_light_switch_status(stdout: String) -> Result<Option<Value>, String> {
    let Ok(parsed) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok(None);
    };
    let Some(envelope) = parsed.as_object() else {
        return Ok(None);
    };
    if envelope.get("success") == Some(&Value::Bool(false)) {
        return Ok(None);
    }
    let Some(state) = envelope.get("state").and_then(|v| v.as_object()) else {
        return Ok(None);
    };

    let theme = |key: &str| -> Option<Value> {
        match state.get(key).and_then(|v| v.as_str()) {
            Some("dark") => Some(Value::String("dark".to_string())),
            Some("light") => Some(Value::String("light".to_string())),
            _ => None,
        }
    };
    let flag =
        |key: &str| -> Option<Value> { state.get(key).and_then(|v| v.as_bool()).map(Value::Bool) };
    let text = |key: &str| -> Option<Value> {
        state
            .get(key)
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| Value::String(s.to_string()))
    };

    let system_theme = theme("systemTheme");
    let apps_theme = theme("appsTheme");
    let schedule_mode = text("scheduleMode");
    let manual_override = flag("manualOverride");
    let change_system = flag("changeSystem");
    let change_apps = flag("changeApps");

    if system_theme.is_none()
        && apps_theme.is_none()
        && schedule_mode.is_none()
        && manual_override.is_none()
    {
        return Ok(None);
    }

    let mut out = Map::new();
    if let Some(v) = system_theme {
        out.insert("systemTheme".to_string(), v);
    }
    if let Some(v) = apps_theme {
        out.insert("appsTheme".to_string(), v);
    }
    if let Some(v) = schedule_mode {
        out.insert("scheduleMode".to_string(), v);
    }
    if let Some(v) = manual_override {
        out.insert("manualOverride".to_string(), v);
    }
    if let Some(v) = change_system {
        out.insert("changeSystem".to_string(), v);
    }
    if let Some(v) = change_apps {
        out.insert("changeApps".to_string(), v);
    }
    Ok(Some(Value::Object(out)))
}

/// Port of `linkIdForUrl` (`src/main/os/wallpaper-links.ts:42`).
pub fn link_id_for_url(url: String) -> Result<String, String> {
    Ok(sha256_hex_16(&url))
}

/// Port of `collectionEntryId` (`src/main/os/wallpaper-links.ts:47`).
pub fn collection_entry_id(kind: String, r#ref: String) -> Result<String, String> {
    Ok(sha256_hex_16(&format!("{kind}:{ref}")))
}

/// Port of `validateCollectionFileRef` (`src/main/os/wallpaper-links.ts:52`).
pub fn validate_collection_file_ref(r#ref: String) -> Result<String, String> {
    let trimmed = r#ref.trim();
    if trimmed.is_empty() {
        return Err("Missing image path".to_string());
    }
    if !is_win32_absolute(trimmed) {
        return Err("Only images from your folders can be collected".to_string());
    }
    let base = path_basename(trimmed);
    let ext = base
        .rfind('.')
        .map(|idx| base[idx..].to_ascii_lowercase())
        .unwrap_or_default();
    if !SUPPORTED_WALLPAPER_EXTENSIONS.contains(&ext.as_str()) {
        return Err("That file is not a supported wallpaper image".to_string());
    }
    Ok(trimmed.to_string())
}

/// Port of `cachePathForUrl` (`src/main/os/wallpaper-links.ts:62`).
pub fn cache_path_for_url(
    cache_dir: String,
    url: String,
    extension: String,
) -> Result<String, String> {
    let filename = format!("{}{}", sha256_hex_16(&url), extension);
    Ok(path_join(&[&cache_dir, &filename]))
}

/// Port of `findCachedImage` (`src/main/os/wallpaper-links.ts:71`).
pub async fn find_cached_image(cache_dir: String, url: String) -> Result<Option<Value>, String> {
    for ext in EXTENSION_BY_CONTENT_TYPE {
        let candidate = cache_path_for_url(cache_dir.clone(), url.clone(), (*ext).to_string())?;
        if let Ok(meta) = std::fs::metadata(&candidate) {
            return Ok(Some(json!({
                "path": candidate,
                "size": meta.len(),
                "modifiedAt": mtime_ms(&meta)
            })));
        }
    }
    Ok(None)
}

/// Port of `bundledWallpaperLinksPath` (`src/main/os/wallpaper-links.ts:212`).
pub fn bundled_wallpaper_links_path(paths: Value) -> Result<String, String> {
    if crate::js::is_undefined(&paths) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'resourcesPath')".to_string(),
        );
    }
    if paths.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'resourcesPath')".to_string(),
        );
    }
    let obj = paths.as_object();
    if let Some(res) = obj
        .and_then(|o| o.get("resourcesPath"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return Ok(path_join(&[res, "nd-bundles", "wallpaper-links.json"]));
    }
    let Some(app_path) = obj.and_then(|o| o.get("appPath")).and_then(|v| v.as_str()) else {
        return Err(
            "TypeError: The \"path\" argument must be of type string. Received undefined"
                .to_string(),
        );
    };
    Ok(path_join(&[
        app_path,
        "resources",
        "nd-bundles",
        "wallpaper-links.json",
    ]))
}

/// Port of `bundledLinkFromSeed` (`src/main/os/wallpaper-links.ts:223`).
pub fn bundled_link_from_seed(seed: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&seed) {
        return Err("TypeError: Cannot read properties of undefined (reading 'url')".to_string());
    }
    if seed.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'url')".to_string());
    }
    let Some(obj) = seed.as_object() else {
        return Err("TypeError: The \"url\" argument must be of type string".to_string());
    };
    let Some(raw_url) = obj.get("url").and_then(|v| v.as_str()) else {
        return Err("TypeError: Cannot read properties of undefined (reading 'trim')".to_string());
    };
    let parsed = parse_wallpaper_link_url(raw_url)?;
    let url = parsed.to_string();
    let thumb_url = match obj.get("thumb").filter(|v| !crate::js::is_undefined(v)) {
        Some(Value::String(s)) if !s.is_empty() => Some(parse_wallpaper_link_url(s)?.to_string()),
        _ => None,
    };
    let title = match obj.get("title").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => title_for_url(&parsed),
    };
    let mut out = Map::new();
    out.insert(
        "id".to_string(),
        Value::String(format!("bundle-{}", sha256_hex_16(&url))),
    );
    out.insert("url".to_string(), Value::String(url));
    out.insert("title".to_string(), Value::String(title));
    out.insert("source".to_string(), Value::String("bundle".to_string()));
    out.insert("addedAt".to_string(), Value::Number(0.into()));
    if let Some(t) = thumb_url {
        out.insert("thumbUrl".to_string(), Value::String(t));
    }
    if let Some(cat) = obj
        .get("category")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        out.insert("category".to_string(), Value::String(cat.to_string()));
    }
    Ok(Value::Object(out))
}

/// Port of `bundledCollectionFromSeed` (`src/main/os/wallpaper-links.ts:238`).
pub fn bundled_collection_from_seed(seed: Value) -> Result<Value, String> {
    if crate::js::is_undefined(&seed) {
        return Err("TypeError: Cannot read properties of undefined (reading 'id')".to_string());
    }
    if seed.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'id')".to_string());
    }
    let obj = seed.as_object();
    let name_val = obj.and_then(|o| o.get("name"));
    let Some(name_str) = name_val.and_then(|v| v.as_str()) else {
        return Err(
            "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView. Received undefined"
                .to_string(),
        );
    };
    let id = match obj
        .and_then(|o| o.get("id"))
        .and_then(|v| v.as_str())
        .map(js_trim)
        .filter(|s| !s.is_empty())
    {
        Some(s) => s.to_string(),
        None => format!("col-{}", sha256_hex_16(name_str)),
    };
    let created_at = obj
        .and_then(|o| o.get("createdAt"))
        .filter(|v| !crate::js::is_undefined(v) && !v.is_null())
        .cloned()
        .unwrap_or_else(|| Value::Number(0.into()));
    let Some(raw_entries) = obj
        .and_then(|o| o.get("entries"))
        .and_then(|v| v.as_array())
    else {
        return Err("TypeError: Cannot read properties of undefined (reading 'map')".to_string());
    };
    let mut entries = Vec::with_capacity(raw_entries.len());
    for entry_val in raw_entries {
        let Some(eobj) = entry_val.as_object() else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'id')".to_string(),
            );
        };
        let kind = eobj
            .get("kind")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "TypeError: invalid entry kind".to_string())?;
        let ref_val = eobj
            .get("ref")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "TypeError: invalid entry ref".to_string())?;
        let eid = match eobj
            .get("id")
            .and_then(|v| v.as_str())
            .map(js_trim)
            .filter(|s| !s.is_empty())
        {
            Some(s) => s.to_string(),
            None => sha256_hex_16(&format!("{kind}:{ref_val}")),
        };
        let mut out_entry = Map::new();
        out_entry.insert("id".to_string(), Value::String(eid));
        out_entry.insert("kind".to_string(), Value::String(kind.to_string()));
        out_entry.insert("ref".to_string(), Value::String(ref_val.to_string()));
        if let Some(title) = eobj.get("title")
            && !crate::js::is_undefined(title)
        {
            out_entry.insert("title".to_string(), title.clone());
        }
        out_entry.insert("addedAt".to_string(), Value::Number(0.into()));
        if let Some(thumb) = eobj
            .get("thumb")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            out_entry.insert("thumbUrl".to_string(), Value::String(thumb.to_string()));
        }
        entries.push(Value::Object(out_entry));
    }

    let mut out = Map::new();
    out.insert("id".to_string(), Value::String(id));
    out.insert("name".to_string(), Value::String(name_str.to_string()));
    out.insert("createdAt".to_string(), created_at);
    if let Some(desc) = obj
        .and_then(|o| o.get("description"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        out.insert("description".to_string(), Value::String(desc.to_string()));
    }
    if let Some(su) = obj
        .and_then(|o| o.get("sourceUrl"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        out.insert("sourceUrl".to_string(), Value::String(su.to_string()));
    }
    out.insert("entries".to_string(), Value::Array(entries));
    out.insert("source".to_string(), Value::String("bundle".to_string()));
    Ok(Value::Object(out))
}

/// Port of `readWallpaperLinksBundle` (`src/main/os/wallpaper-links.ts:270`).
pub async fn read_wallpaper_links_bundle(file_path: String) -> Result<Value, String> {
    let raw = match std::fs::read_to_string(&file_path) {
        Ok(content) => content,
        Err(err) => {
            if let Ok(meta) = std::fs::metadata(&file_path)
                && meta.is_dir()
            {
                return Err("EISDIR: illegal operation on a directory, read".to_string());
            }
            if err.kind() == std::io::ErrorKind::NotFound || err.raw_os_error() == Some(123) {
                return Ok(json!({
                    "schema": WALLPAPER_LINKS_SCHEMA,
                    "name": "ND Curated Wallpaper Links",
                    "links": []
                }));
            }
            return Err(err.to_string());
        }
    };
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("SyntaxError: {e}"))?;
    parse_wallpaper_links_bundle(&parsed)
}

/// Port of `wallpaperCommands` (`src/main/os/wallpaper.ts:33`).
pub fn wallpaper_commands(
    platform: Value,
    image_path: String,
    env: Option<Value>,
) -> Result<Vec<Value>, String> {
    let plat_str = js_to_string(&platform);
    if plat_str == "win32" {
        return Err(
            "The Windows desktop wallpaper is set through the nd-core sidecar, not a shell command"
                .to_string(),
        );
    }
    if plat_str == "darwin" {
        let mut merged_env = Map::new();
        if let Some(env_val) = env {
            if crate::js::is_undefined(&env_val) {
                for (k, v) in std::env::vars() {
                    merged_env.insert(k, Value::String(v));
                }
            } else if let Some(obj) = env_val.as_object() {
                for (k, v) in obj {
                    merged_env.insert(k.clone(), v.clone());
                }
            }
        }
        merged_env.insert("ND_WALLPAPER_PATH".to_string(), Value::String(image_path));
        return Ok(vec![json!({
            "file": "/usr/bin/osascript",
            "args": [
                "-e", "set p to system attribute \"ND_WALLPAPER_PATH\"",
                "-e", "tell application \"System Events\" to tell every desktop to set picture to POSIX file p"
            ],
            "env": Value::Object(merged_env)
        })]);
    }
    if plat_str == "linux" {
        let uri = gnome_file_uri(&image_path);
        return Ok(vec![
            json!({
                "file": "gsettings",
                "args": ["set", "org.gnome.desktop.background", "picture-uri", uri.clone()]
            }),
            json!({
                "file": "gsettings",
                "args": ["set", "org.gnome.desktop.background", "picture-uri-dark", uri],
                "optional": true
            }),
        ]);
    }
    Err(format!("Changing wallpaper is not supported on {plat_str}"))
}

fn node_homedir() -> String {
    if cfg!(windows) {
        if let Ok(up) = std::env::var("USERPROFILE")
            && !up.is_empty()
        {
            return up;
        }
        let drive = std::env::var("HOMEDRIVE").unwrap_or_default();
        let hpath = std::env::var("HOMEPATH").unwrap_or_default();
        if !drive.is_empty() || !hpath.is_empty() {
            return format!("{drive}{hpath}");
        }
        std::env::var("HOME").unwrap_or_default()
    } else {
        std::env::var("HOME").unwrap_or_default()
    }
}

/// Port of `resolveDefaultWallpaperFolder` (`src/main/os/wallpaper.ts:130`).
pub fn resolve_default_wallpaper_folder() -> Result<String, String> {
    let home = node_homedir();
    Ok(path_join(&[&home, "Pictures"]))
}

/// Port of `normalizeWallpaperPath` (`src/main/os/wallpaper.ts:135`).
pub fn normalize_wallpaper_path(raw: Option<String>) -> Result<String, String> {
    let Some(raw) = raw else {
        return Ok(String::new());
    };
    if raw.is_empty() {
        return Ok(String::new());
    }
    let mut cleaned = js_trim(&raw).to_string();
    loop {
        let dq = cleaned.starts_with('"') && cleaned.ends_with('"') && cleaned.len() >= 2;
        let sq = cleaned.starts_with('\'') && cleaned.ends_with('\'') && cleaned.len() >= 2;
        if dq || sq {
            cleaned = js_trim(&cleaned[1..cleaned.len() - 1]).to_string();
        } else {
            break;
        }
    }
    Ok(cleaned)
}

/// Port of `resolveWallpaperFolder` (`src/main/os/wallpaper.ts:151`).
pub async fn resolve_wallpaper_folder(folder_path: Option<String>) -> Result<String, String> {
    let normalized = normalize_wallpaper_path(folder_path)?;
    let target_folder = if normalized.is_empty() {
        resolve_default_wallpaper_folder()?
    } else {
        normalized
    };
    let is_non_dir = std::fs::metadata(&target_folder)
        .map(|m| !m.is_dir())
        .unwrap_or(false);
    if is_non_dir {
        Ok(path_dirname(&target_folder))
    } else {
        Ok(target_folder)
    }
}

/// Numeric-aware case-insensitive filename comparison matching `localeCompare(..., { numeric: true, sensitivity: 'base' })`.
fn numeric_ci_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut i = 0;
    let mut j = 0;
    while i < ab.len() && j < bb.len() {
        if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let mut ai = i;
            while ai < ab.len() && ab[ai].is_ascii_digit() {
                ai += 1;
            }
            let mut bj = j;
            while bj < bb.len() && bb[bj].is_ascii_digit() {
                bj += 1;
            }
            let na: u64 = a[i..ai].parse().unwrap_or(u64::MAX);
            let nb: u64 = b[j..bj].parse().unwrap_or(u64::MAX);
            match na.cmp(&nb) {
                Ordering::Equal => {}
                ord => return ord,
            }
            i = ai;
            j = bj;
        } else {
            let ac = a[i..].chars().next();
            let bc = b[j..].chars().next();
            match (ac, bc) {
                (Some(ca), Some(cb)) => {
                    let la = ca.to_lowercase().to_string();
                    let lb = cb.to_lowercase().to_string();
                    match la.cmp(&lb) {
                        Ordering::Equal => {
                            i += ca.len_utf8();
                            j += cb.len_utf8();
                        }
                        ord => return ord,
                    }
                }
                _ => break,
            }
        }
    }
    a.len().cmp(&b.len())
}

fn collect_wallpapers_in_dir(dir: &Path, target_str: &str, out: &mut Vec<Value>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let ext = path_extname(&name).to_ascii_lowercase();
        if !SUPPORTED_WALLPAPER_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        let full_path = path_join(&[target_str, &name]);
        if let Ok(meta) = std::fs::metadata(PathBuf::from(&full_path)) {
            out.push(json!({
                "filename": name,
                "path": full_path,
                "size": meta.len(),
                "modifiedAt": mtime_ms(&meta)
            }));
        }
    }
}

/// Port of `listWallpapersInFolder` (`src/main/os/wallpaper.ts:158`).
pub async fn list_wallpapers_in_folder(folder_path: Option<String>) -> Result<Vec<Value>, String> {
    let target_folder = resolve_wallpaper_folder(folder_path).await?;
    let target_path = PathBuf::from(&target_folder);
    let Ok(entries) = std::fs::read_dir(&target_path) else {
        return Ok(Vec::new());
    };
    let mut subdirs: Vec<String> = Vec::new();
    let mut results: Vec<Value> = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if ft.is_file() {
            let ext = path_extname(&name).to_ascii_lowercase();
            if !SUPPORTED_WALLPAPER_EXTENSIONS.contains(&ext.as_str()) {
                continue;
            }
            let full_path = path_join(&[&target_folder, &name]);
            if let Ok(meta) = std::fs::metadata(&full_path) {
                results.push(json!({
                    "filename": name,
                    "path": full_path,
                    "size": meta.len(),
                    "modifiedAt": mtime_ms(&meta)
                }));
            }
        } else if ft.is_dir() {
            subdirs.push(path_join(&[&target_folder, &name]));
        }
    }
    if results.is_empty() {
        for sub in subdirs {
            collect_wallpapers_in_dir(Path::new(&sub), &sub, &mut results);
        }
    }
    results.sort_by(|a, b| {
        let fa = a.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        let fb = b.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        numeric_ci_cmp(fa, fb)
    });
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_id_and_collection_entry_id() {
        let id = link_id_for_url("https://example.com/wallpaper.png".to_string()).unwrap();
        assert_eq!(id.len(), 16);
        let eid = collection_entry_id(
            "link".to_string(),
            "https://example.com/wallpaper.png".to_string(),
        )
        .unwrap();
        assert_eq!(eid.len(), 16);
        assert_ne!(id, eid);
    }

    #[test]
    fn test_parse_light_switch_status() {
        let raw = r#"{"version":1,"success":true,"state":{"systemTheme":"dark","appsTheme":"light","manualOverride":false}}"#;
        let parsed = parse_light_switch_status(raw.to_string()).unwrap().unwrap();
        assert_eq!(parsed["systemTheme"], "dark");
        assert_eq!(parsed["appsTheme"], "light");
        assert_eq!(parsed["manualOverride"], false);
        assert!(
            parse_light_switch_status("not json".to_string())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn test_normalize_wallpaper_path() {
        assert_eq!(
            normalize_wallpaper_path(Some("  \"'C:\\Wallpapers\\a.png'\"  ".to_string())).unwrap(),
            "C:\\Wallpapers\\a.png"
        );
        assert_eq!(normalize_wallpaper_path(None).unwrap(), "");
    }

    #[test]
    fn test_validate_collection_file_ref() {
        assert!(validate_collection_file_ref("   ".to_string()).is_err());
        assert!(validate_collection_file_ref("relative/a.png".to_string()).is_err());
        assert!(validate_collection_file_ref("C:\\a\\b.txt".to_string()).is_err());
        assert_eq!(
            validate_collection_file_ref("  C:\\a\\b.PNG  ".to_string()).unwrap(),
            "C:\\a\\b.PNG"
        );
    }
}
