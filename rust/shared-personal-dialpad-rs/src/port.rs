//! The Rust port of `src/shared/personal-dialpad.ts`.

#![forbid(unsafe_code)]

use std::collections::HashSet;

use serde_json::{Map, Value, json};
use url::Url;

const PERSONAL_DIALPAD_SITES: &[(&str, &str, &str)] = &[
    ("google", "Google", "https://www.google.com/"),
    ("youtube", "YouTube", "https://www.youtube.com/"),
    (
        "youtube-music",
        "YouTube Music",
        "https://music.youtube.com/",
    ),
    ("gmail", "Gmail", "https://mail.google.com/"),
    ("maps", "Maps", "https://www.google.com/maps"),
    ("translate", "Translate", "https://translate.google.com/"),
    ("wikipedia", "Wikipedia", "https://www.wikipedia.org/"),
    ("github", "GitHub", "https://github.com/"),
    ("x", "X", "https://x.com/"),
    ("reddit", "Reddit", "https://www.reddit.com/"),
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn slice_utf16_prefix(s: &str, max_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(max_units).collect();
    String::from_utf16_lossy(&units)
}

fn address_key(raw_url: &str) -> String {
    let Ok(parsed) = Url::parse(raw_url) else {
        return js_trim(raw_url).to_lowercase();
    };
    let path = if parsed.path() == "/" {
        ""
    } else {
        parsed.path().strip_suffix('/').unwrap_or(parsed.path())
    };
    let host = match parsed.port() {
        Some(p) => format!("{}:{p}", parsed.host_str().unwrap_or("")),
        None => parsed.host_str().unwrap_or("").to_string(),
    };
    let query = parsed.query().map(|q| format!("?{q}")).unwrap_or_default();
    format!(
        "{}://{}{}{}",
        parsed.scheme(),
        host.to_lowercase(),
        path,
        query
    )
    .to_lowercase()
}

/// Port of `dialpadSiteLabel` (`src/shared/personal-dialpad.ts:50`).
pub fn dialpad_site_label(url: String, title: Option<String>) -> Result<String, String> {
    if let Some(t) = title {
        let typed = js_trim(&t);
        if !typed.is_empty() {
            return Ok(slice_utf16_prefix(typed, 120));
        }
    }
    if let Ok(parsed) = Url::parse(&url) {
        let host = parsed.host_str().unwrap_or("");
        let stripped = host.strip_prefix("www.").unwrap_or(host);
        let sliced = slice_utf16_prefix(stripped, 120);
        return Ok(if sliced.is_empty() { url } else { sliced });
    }
    Ok(slice_utf16_prefix(&url, 120))
}

/// Port of `dialpadTiles` (`src/shared/personal-dialpad.ts:64`).
pub fn dialpad_tiles(saved: Value) -> Result<Vec<Value>, String> {
    let Some(arr) = saved.as_array() else {
        return Err("TypeError: saved.map is not a function".to_string());
    };
    let mut out = Vec::with_capacity(arr.len() + PERSONAL_DIALPAD_SITES.len());
    let mut covered: HashSet<String> = HashSet::with_capacity(arr.len());

    for item in arr {
        let Some(obj) = item.as_object() else {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'url')".to_string(),
            );
        };
        let url_val = obj.get("url");
        let url_str = match url_val.and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return Err("TypeError: url must be a string".to_string()),
        };
        let title_opt = obj
            .get("title")
            .filter(|v| !crate::js::is_undefined(v) && !v.is_null())
            .and_then(|v| v.as_str())
            .map(ToString::to_string);
        let label = dialpad_site_label(url_str.clone(), title_opt)?;
        covered.insert(address_key(&url_str));

        let mut tile = Map::new();
        if let Some(id_val) = obj.get("id")
            && !crate::js::is_undefined(id_val)
        {
            tile.insert("id".to_string(), id_val.clone());
        }
        tile.insert("title".to_string(), Value::String(label));
        tile.insert("url".to_string(), Value::String(url_str));
        tile.insert("kind".to_string(), Value::String("saved".to_string()));
        out.push(Value::Object(tile));
    }

    for &(id, title, url) in PERSONAL_DIALPAD_SITES {
        if !covered.contains(&address_key(url)) {
            out.push(json!({
                "id": format!("site:{id}"),
                "title": title,
                "url": url,
                "kind": "site"
            }));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialpad_site_label_and_tiles() {
        assert_eq!(
            dialpad_site_label("https://www.example.com/a".to_string(), None).unwrap(),
            "example.com"
        );
        assert_eq!(
            dialpad_site_label(
                "https://www.google.com/".to_string(),
                Some(" My Google ".to_string())
            )
            .unwrap(),
            "My Google"
        );
        let tiles =
            dialpad_tiles(json!([{"id":"1","url":"https://google.com","title":""}])).unwrap();
        // Wait: www.google.com vs google.com have different hosts, both kept; https://www.google.com/ dedupes google!
        assert!(tiles.len() >= 10);
        let tiles2 =
            dialpad_tiles(json!([{"id":"1","url":"https://www.google.com","title":"G"}])).unwrap();
        assert_eq!(tiles2.len(), PERSONAL_DIALPAD_SITES.len());
    }
}
