//! The Rust port of `src/shared/wallpaper-links.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use std::collections::HashSet;

#[cfg(test)]
use serde_json::json;
use serde_json::{Map, Value};
use url::Url;

const WALLPAPER_LINKS_SCHEMA: &str = "nd.wallpaper-links/1";
const WALLPAPER_LINK_TITLE_MAX: usize = 200;
const WALLPAPER_LINK_CATEGORY_MAX: usize = 40;
const COLLECTION_NAME_MAX: usize = 80;
const COLLECTION_DESCRIPTION_MAX: usize = 300;
const COLLECTIONS_MAX: usize = 50;
const COLLECTION_ENTRIES_MAX: usize = 500;
const BLOCKED_HOSTNAME_SUFFIXES: &[&str] =
    &[".localhost", ".local", ".internal", ".lan", ".home.arpa"];

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn utf16_slice(s: &str, max_units: usize) -> String {
    let mut out = String::new();
    let mut units = 0usize;
    for ch in s.chars() {
        let len = ch.len_utf16();
        if units + len > max_units {
            break;
        }
        out.push(ch);
        units += len;
    }
    out
}

fn collapse_ws_trim(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for ch in s.chars() {
        if is_js_whitespace(ch) {
            if !in_ws {
                in_ws = true;
                out.push(' ');
            }
        } else {
            in_ws = false;
            out.push(ch);
        }
    }
    js_trim(&out).to_string()
}

/// Port of `normalizeWallpaperCategory` (`src/shared/wallpaper-links.ts:21`).
pub fn normalize_wallpaper_category(raw: Value) -> Result<Option<String>, String> {
    let Value::String(s) = raw else {
        return Ok(None);
    };
    let trimmed = collapse_ws_trim(&s);
    if trimmed.is_empty() {
        return Ok(None);
    }
    Ok(Some(utf16_slice(&trimmed, WALLPAPER_LINK_CATEGORY_MAX)))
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
    let mut bytes = Vec::with_capacity(4);
    for group in groups {
        if group.is_empty()
            || group.len() > 4
            || !group
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return None;
        }
        let val = u16::from_str_radix(group, 16).ok()?;
        bytes.push(((val >> 8) & 0xff) as u8);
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
    let stripped = host
        .strip_prefix('[')
        .unwrap_or(host)
        .strip_suffix(']')
        .unwrap_or_else(|| host.strip_prefix('[').unwrap_or(host));
    let addr = stripped.to_lowercase();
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

fn looks_like_dotted_quad(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Port of `isPrivateHostname` (`src/shared/wallpaper-links.ts:185`).
pub fn is_private_hostname(hostname: String) -> Result<bool, String> {
    let lower = hostname.to_lowercase();
    let host = lower.strip_suffix('.').unwrap_or(&lower);
    if host.is_empty() {
        return Ok(true);
    }
    if host == "localhost"
        || BLOCKED_HOSTNAME_SUFFIXES
            .iter()
            .any(|suffix| host.ends_with(suffix))
    {
        return Ok(true);
    }
    if host.contains(':') {
        return Ok(is_private_ipv6(host));
    }
    if looks_like_dotted_quad(host) {
        return Ok(is_private_ipv4(host));
    }
    Ok(false)
}

fn parse_wallpaper_link_url(raw: &str) -> Result<Url, String> {
    let trimmed = js_trim(raw);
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
    let host = url.host_str().unwrap_or("");
    if is_private_hostname(host.to_string())? {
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
    let s = raw.and_then(Value::as_str)?;
    if js_trim(s).is_empty() {
        return None;
    }
    parse_wallpaper_link_url(s).ok().map(|u| u.to_string())
}

fn parse_bundle_collections(raw: Option<&Value>) -> Vec<Value> {
    let Some(items) = raw.and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut collections = Vec::new();
    let mut seen_names = HashSet::new();

    for entry in items.iter().take(COLLECTIONS_MAX) {
        let Some(item) = entry.as_object() else {
            continue;
        };
        let collection_name = item
            .get("name")
            .and_then(Value::as_str)
            .map(|s| utf16_slice(js_trim(s), COLLECTION_NAME_MAX))
            .unwrap_or_default();
        if collection_name.is_empty() || !seen_names.insert(collection_name.to_lowercase()) {
            continue;
        }

        let mut entries = Vec::new();
        let mut seen_refs = HashSet::new();
        if let Some(raw_entries) = item.get("entries").and_then(Value::as_array) {
            for raw_entry in raw_entries.iter().take(COLLECTION_ENTRIES_MAX) {
                let Some(candidate) = raw_entry.as_object() else {
                    continue;
                };
                if candidate.get("kind").and_then(Value::as_str) != Some("link") {
                    continue;
                }
                let Some(raw_ref) = candidate.get("ref").and_then(Value::as_str) else {
                    continue;
                };
                let Ok(parsed_ref) = parse_wallpaper_link_url(raw_ref) else {
                    continue;
                };
                let ref_str = parsed_ref.to_string();
                if !seen_refs.insert(ref_str.clone()) {
                    continue;
                }
                let thumb = parse_optional_https_url(candidate.get("thumb"));
                let title = candidate
                    .get("title")
                    .and_then(Value::as_str)
                    .map(js_trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| utf16_slice(s, WALLPAPER_LINK_TITLE_MAX))
                    .unwrap_or_else(|| parsed_ref.host_str().unwrap_or("").to_string());

                let mut out_entry = Map::new();
                if let Some(id) = candidate
                    .get("id")
                    .and_then(Value::as_str)
                    .map(js_trim)
                    .filter(|s| !s.is_empty())
                {
                    out_entry.insert("id".to_string(), Value::String(utf16_slice(id, 64)));
                }
                out_entry.insert("kind".to_string(), Value::String("link".to_string()));
                out_entry.insert("ref".to_string(), Value::String(ref_str));
                out_entry.insert("title".to_string(), Value::String(title));
                if let Some(t) = thumb {
                    out_entry.insert("thumb".to_string(), Value::String(t));
                }
                entries.push(Value::Object(out_entry));
            }
        }

        let description = item
            .get("description")
            .and_then(Value::as_str)
            .map(collapse_ws_trim)
            .filter(|s| !s.is_empty())
            .map(|s| utf16_slice(&s, COLLECTION_DESCRIPTION_MAX));
        let source_url = parse_optional_https_url(item.get("sourceUrl"));

        let mut col = Map::new();
        if let Some(id) = item
            .get("id")
            .and_then(Value::as_str)
            .map(js_trim)
            .filter(|s| !s.is_empty())
        {
            col.insert("id".to_string(), Value::String(utf16_slice(id, 64)));
        }
        col.insert("name".to_string(), Value::String(collection_name));
        if let Some(created_at) = item
            .get("createdAt")
            .filter(|v| v.as_f64().is_some_and(f64::is_finite))
        {
            col.insert("createdAt".to_string(), created_at.clone());
        }
        if let Some(desc) = description {
            col.insert("description".to_string(), Value::String(desc));
        }
        if let Some(src) = source_url {
            col.insert("sourceUrl".to_string(), Value::String(src));
        }
        if item.get("curated") == Some(&Value::Bool(true)) {
            col.insert("curated".to_string(), Value::Bool(true));
        }
        col.insert("entries".to_string(), Value::Array(entries));
        collections.push(Value::Object(col));
    }
    collections
}

/// Port of `parseWallpaperLinksBundle` (`src/shared/wallpaper-links.ts:226`).
pub fn parse_wallpaper_links_bundle(raw: Value) -> Result<Value, String> {
    let Some(record) = raw.as_object() else {
        return Err("Not a wallpaper links file".to_string());
    };
    if record.get("schema").and_then(Value::as_str) != Some(WALLPAPER_LINKS_SCHEMA) {
        return Err(format!(
            "Unsupported links file format (expected {WALLPAPER_LINKS_SCHEMA})"
        ));
    }
    let name = record
        .get("name")
        .and_then(Value::as_str)
        .map(js_trim)
        .filter(|s| !s.is_empty())
        .map(|s| utf16_slice(s, 200))
        .unwrap_or_else(|| "Wallpaper links".to_string());
    let description = record
        .get("description")
        .and_then(Value::as_str)
        .map(|s| utf16_slice(s, 500))
        .filter(|s| !s.is_empty());
    let raw_links = record
        .get("links")
        .and_then(Value::as_array)
        .ok_or_else(|| "The links file has no links array".to_string())?;

    let mut links = Vec::new();
    let mut seen = HashSet::new();
    for entry in raw_links {
        let Some(item) = entry.as_object() else {
            continue;
        };
        let Some(raw_url) = item.get("url").and_then(Value::as_str) else {
            continue;
        };
        let Ok(url) = parse_wallpaper_link_url(raw_url) else {
            continue;
        };
        let key = url.to_string();
        if !seen.insert(key.clone()) {
            continue;
        }
        let thumb = parse_optional_https_url(item.get("thumb"));
        let title = item
            .get("title")
            .and_then(Value::as_str)
            .map(js_trim)
            .filter(|s| !s.is_empty())
            .map(|s| utf16_slice(s, WALLPAPER_LINK_TITLE_MAX))
            .unwrap_or_else(|| url.host_str().unwrap_or("").to_string());

        let mut seed = Map::new();
        seed.insert("url".to_string(), Value::String(key));
        seed.insert("title".to_string(), Value::String(title));
        if let Some(t) = thumb {
            seed.insert("thumb".to_string(), Value::String(t));
        }
        if let Some(cat_val) = item.get("category")
            && let Some(cat) = normalize_wallpaper_category(cat_val.clone())?
        {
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
    if let Some(desc) = description {
        out.insert("description".to_string(), Value::String(desc));
    }
    out.insert("links".to_string(), Value::Array(links));
    if !collections.is_empty() {
        out.insert("collections".to_string(), Value::Array(collections));
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_category_and_rejects_private_hosts() {
        assert_eq!(
            normalize_wallpaper_category(json!("  Nature  \n  Photos ")).unwrap(),
            Some("Nature Photos".into())
        );
        assert_eq!(normalize_wallpaper_category(json!("   ")).unwrap(), None);
        assert!(is_private_hostname("localhost".into()).unwrap());
        assert!(is_private_hostname("192.168.1.5".into()).unwrap());
        assert!(is_private_hostname("[::ffff:c0a8:1]".into()).unwrap());
        assert!(!is_private_hostname("images.unsplash.com".into()).unwrap());
    }

    #[test]
    fn parses_valid_bundle_and_skips_bad_entries() {
        let bundle = json!({
            "schema": "nd.wallpaper-links/1",
            "name": "My Wallpapers",
            "links": [
                { "url": "https://images.example.com/a.jpg", "title": "Mountain", "category": "  Nature  " },
                { "url": "http://insecure.example.com/b.jpg", "title": "Bad" },
                { "url": "https://127.0.0.1/local.jpg", "title": "Private" },
                { "url": "https://images.example.com/a.jpg", "title": "Duplicate" }
            ]
        });
        let parsed = parse_wallpaper_links_bundle(bundle).unwrap();
        assert_eq!(parsed["links"].as_array().unwrap().len(), 1);
        assert_eq!(parsed["links"][0]["category"], "Nature");
        assert!(parse_wallpaper_links_bundle(json!({})).is_err());
    }
}
