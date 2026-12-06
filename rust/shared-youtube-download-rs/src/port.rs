//! The Rust port of `src/shared/youtube-download.ts`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use url::Url;

fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn is_valid_youtube_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Port of `canonicalYouTubeUrl` (`src/shared/youtube-download.ts:108`).
pub fn canonical_you_tube_url(raw: serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    let Value::String(s) = raw else {
        return Ok(None);
    };
    let value = s.trim_matches(is_js_ws);
    if value.is_empty()
        || value.encode_utf16().count() > 2_048
        || value
            .chars()
            .any(|c| matches!(c, '\u{0000}'..='\u{001F}' | '\u{007F}'))
    {
        return Ok(None);
    }
    let Ok(parsed) = Url::parse(value) else {
        return Ok(None);
    };
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
    {
        return Ok(None);
    }
    let Some(host) = parsed.host_str().map(str::to_ascii_lowercase) else {
        return Ok(None);
    };
    if !matches!(
        host.as_str(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "youtu.be"
    ) {
        return Ok(None);
    }

    let segments: Vec<&str> = parsed
        .path()
        .split('/')
        .filter(|seg| !seg.is_empty())
        .collect();
    let id: Option<String> = if host == "youtu.be" {
        (segments.len() == 1).then(|| segments[0].to_string())
    } else if segments.as_slice() == ["watch"] {
        parsed
            .query_pairs()
            .find(|(k, _)| k == "v")
            .map(|(_, v)| v.into_owned())
    } else if segments.len() == 2 && matches!(segments[0], "shorts" | "live") {
        Some(segments[1].to_string())
    } else {
        None
    };

    let Some(valid_id) = id.filter(|cand| is_valid_youtube_id(cand)) else {
        return Ok(None);
    };
    Ok(Some(json!({
        "url": format!("https://www.youtube.com/watch?v={valid_id}"),
        "videoId": valid_id,
    })))
}

#[cfg(test)]
mod tests {
    use super::canonical_you_tube_url;
    use serde_json::json;

    #[test]
    fn canonicalizes_supported_youtube_urls() {
        let out = canonical_you_tube_url(json!("  https://youtu.be/dQw4w9WgXcQ?si=track  "))
            .unwrap()
            .unwrap();
        assert_eq!(
            out,
            json!({"url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "videoId": "dQw4w9WgXcQ"})
        );
        let watch = canonical_you_tube_url(json!(
            "https://m.youtube.com/watch?v=dQw4w9WgXcQ&list=PL123"
        ))
        .unwrap()
        .unwrap();
        assert_eq!(watch["videoId"], "dQw4w9WgXcQ");
    }

    #[test]
    fn rejects_invalid_hosts_schemes_and_paths() {
        for bad in [
            json!("http://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            json!("https://music.youtube.com/watch?v=dQw4w9WgXcQ"),
            json!("https://user:pass@www.youtube.com/watch?v=dQw4w9WgXcQ"),
            json!("https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ"),
            json!("https://www.youtube.com/embed/dQw4w9WgXcQ"),
            json!(123),
            json!(null),
        ] {
            assert!(canonical_you_tube_url(bad).unwrap().is_none());
        }
    }
}
