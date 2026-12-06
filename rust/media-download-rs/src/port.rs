//! The Rust port of `src/main/media-download/`.

#![forbid(unsafe_code)]

use serde_json::json;
use std::env;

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

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn is_control_or_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
    )
}

fn strip_youtube_suffix(s: &str) -> &str {
    let trimmed_end = s.trim_end_matches(is_js_ws);
    if trimmed_end.len() < 7 {
        return s;
    }
    let Some((prefix, tail)) = trimmed_end.split_at_checked(trimmed_end.len() - 7) else {
        return s;
    };
    if !tail.eq_ignore_ascii_case("youtube") {
        return s;
    }
    let before_yt = prefix.trim_end_matches(is_js_ws);
    let Some(before_dash) = before_yt.strip_suffix('-') else {
        return s;
    };
    before_dash.trim_end_matches(is_js_ws)
}

fn is_windows_reserved(stem: &str) -> bool {
    let head = stem.split('.').next().unwrap_or(stem);
    let b = head.as_bytes();
    if b.len() == 3 {
        head.eq_ignore_ascii_case("con")
            || head.eq_ignore_ascii_case("prn")
            || head.eq_ignore_ascii_case("aux")
            || head.eq_ignore_ascii_case("nul")
    } else if b.len() == 4 {
        (b[..3].eq_ignore_ascii_case(b"com") || b[..3].eq_ignore_ascii_case(b"lpt"))
            && matches!(b[3], b'1'..=b'9')
    } else {
        false
    }
}

/// Port of `sanitizeMediaFilename` (`src/main/media-download/download-files.ts:20`).
pub fn sanitize_media_filename(
    title: String,
    video_id: String,
    extension: String,
) -> Result<String, String> {
    let fallback = format!("YouTube-{video_id}");
    let after_yt = strip_youtube_suffix(&title);
    let mut cleaned = String::with_capacity(after_yt.len());
    for c in after_yt.chars() {
        if is_control_or_bidi(c) {
            continue;
        }
        if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            cleaned.push('_');
        } else {
            cleaned.push(c);
        }
    }
    let mut collapsed = String::with_capacity(cleaned.len());
    let mut in_ws = false;
    for c in cleaned.chars() {
        if is_js_ws(c) {
            if !in_ws && !collapsed.is_empty() {
                collapsed.push(' ');
            }
            in_ws = true;
        } else {
            collapsed.push(c);
            in_ws = false;
        }
    }
    let trimmed = collapsed.trim_end_matches([' ', '.']);
    let units: Vec<u16> = trimmed.encode_utf16().collect();
    let sliced = if units.len() > 120 {
        String::from_utf16_lossy(&units[..120])
    } else {
        trimmed.to_string()
    };
    let mut stem = sliced.trim_end_matches(['.', ' ']).to_string();
    if stem.is_empty() || stem == "." || stem == ".." {
        stem = fallback.clone();
    }
    if is_windows_reserved(&stem) {
        stem = format!("video-{stem}");
    }
    if stem.is_empty() {
        stem = fallback;
    }
    Ok(format!("{stem}.{extension}"))
}

fn is_win_sep(b: u8) -> bool {
    b == b'/' || b == b'\\'
}

fn split_win_device(p: &str) -> (&str, bool, &str) {
    let b = p.as_bytes();
    if b.len() >= 2 && is_win_sep(b[0]) && is_win_sep(b[1]) {
        // UNC path \\server\share or \\?\...
        let mut idx = 2;
        while idx < b.len() && is_win_sep(b[idx]) {
            idx += 1;
        }
        let s1 = idx;
        while idx < b.len() && !is_win_sep(b[idx]) {
            idx += 1;
        }
        if idx > s1 && idx < b.len() {
            let mut idx2 = idx + 1;
            while idx2 < b.len() && is_win_sep(b[idx2]) {
                idx2 += 1;
            }
            let s2 = idx2;
            while idx2 < b.len() && !is_win_sep(b[idx2]) {
                idx2 += 1;
            }
            if idx2 > s2 {
                return (&p[..idx2], true, &p[idx2..]);
            }
        }
        return ("\\", true, &p[1..]);
    }
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        let abs = b.get(2).is_some_and(|&c| is_win_sep(c));
        return (&p[..2], abs, &p[2..]);
    }
    if b.first().is_some_and(|&c| is_win_sep(c)) {
        return ("", true, p);
    }
    ("", false, p)
}

fn normalize_win_segments(rest: &str, allow_above_root: bool) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for seg in rest.split(['/', '\\']) {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if let Some(&last) = stack.last() {
                if last != ".." {
                    stack.pop();
                } else if allow_above_root {
                    stack.push("..");
                }
            } else if allow_above_root {
                stack.push("..");
            }
        } else {
            stack.push(seg);
        }
    }
    stack.join("\\")
}

fn win_normalize(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let (dev, abs, rest) = split_win_device(p);
    let norm_dev = if dev.starts_with(['/', '\\']) {
        dev.replace('/', "\\")
    } else {
        dev.to_string()
    };
    let tail = normalize_win_segments(rest, !abs);
    let trailing_sep = rest.as_bytes().last().is_some_and(|&c| is_win_sep(c));
    if tail.is_empty() && !abs {
        return if norm_dev.is_empty() {
            if trailing_sep {
                ".\\".into()
            } else {
                ".".into()
            }
        } else {
            format!("{norm_dev}{}", if trailing_sep { "\\" } else { "" })
        };
    }
    let mut out = norm_dev;
    if abs {
        out.push('\\');
    } else if out.is_empty() && (tail.contains(":\\") || tail.ends_with(':')) {
        out.push_str(".\\");
    }
    out.push_str(&tail);
    if trailing_sep && !out.ends_with('\\') {
        out.push('\\');
    }
    out
}

fn win_resolve(p: &str) -> String {
    let cwd = env::current_dir()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "C:\\".into());
    let (dev, abs, rest) = split_win_device(p);
    if abs && !dev.is_empty() {
        let norm_dev = if dev.starts_with(['/', '\\']) {
            dev.replace('/', "\\")
        } else {
            dev.to_string()
        };
        let tail = normalize_win_segments(rest, false);
        return if norm_dev.len() == 2 && norm_dev.ends_with(':') {
            format!("{norm_dev}\\{tail}")
        } else if tail.is_empty() {
            format!("{norm_dev}\\")
        } else {
            format!("{norm_dev}\\{tail}")
        };
    }
    let (cwd_dev, _, cwd_rest) = split_win_device(&cwd);
    let chosen_dev = if !dev.is_empty() { dev } else { cwd_dev };
    let combined = if abs {
        rest.to_string()
    } else if rest.is_empty() {
        cwd_rest.to_string()
    } else {
        format!("{cwd_rest}\\{rest}")
    };
    let tail = normalize_win_segments(&combined, false);
    format!("{chosen_dev}\\{tail}")
}

fn win_dirname(p: &str) -> String {
    let (dev, abs, rest) = split_win_device(p);
    let end = rest.rfind(['/', '\\']).unwrap_or(0);
    let sub = &rest[..end];
    if dev.is_empty() {
        if abs {
            if sub.is_empty() {
                "\\".into()
            } else {
                sub.to_string()
            }
        } else if sub.is_empty() {
            ".".into()
        } else {
            sub.to_string()
        }
    } else if abs && sub.is_empty() {
        format!("{dev}\\")
    } else {
        format!("{dev}{sub}")
    }
}

fn win_basename(p: &str) -> &str {
    let (_, _, rest) = split_win_device(p);
    let trimmed = rest.trim_end_matches(['/', '\\']);
    match trimmed.rfind(['/', '\\']) {
        Some(idx) => &trimmed[idx + 1..],
        None => trimmed,
    }
}

/// Port of `isPathInside` (`src/main/media-download/download-files.ts:39`).
pub fn is_path_inside(directory: String, path: String) -> Result<bool, String> {
    let root = win_resolve(&directory);
    let target = win_resolve(&path);
    Ok(win_dirname(&target) == root && !win_basename(&target).is_empty())
}

/// Port of `mediaToolRoot` (`src/main/media-download/media-tool-installer.ts:366`).
pub fn media_tool_root(user_data_dir: String) -> Result<String, String> {
    let joined = if user_data_dir.is_empty() {
        "runtimes\\media-downloader".to_string()
    } else {
        format!("{user_data_dir}\\runtimes\\media-downloader")
    };
    Ok(win_normalize(&joined))
}

fn to_number(raw: Option<&str>) -> Option<f64> {
    let v = js_trim(raw?);
    if v.is_empty() || matches!(v, "NA" | "None" | "null") {
        return None;
    }
    let parsed = if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok().map(|n| n as f64)
    } else if let Some(bin) = v.strip_prefix("0b").or_else(|| v.strip_prefix("0B")) {
        u64::from_str_radix(bin, 2).ok().map(|n| n as f64)
    } else if let Some(oct) = v.strip_prefix("0o").or_else(|| v.strip_prefix("0O")) {
        u64::from_str_radix(oct, 8).ok().map(|n| n as f64)
    } else if v.eq_ignore_ascii_case("inf")
        || v.eq_ignore_ascii_case("infinity")
        || v.eq_ignore_ascii_case("-inf")
        || v.eq_ignore_ascii_case("+inf")
        || v.eq_ignore_ascii_case("nan")
    {
        return None;
    } else {
        v.parse::<f64>().ok()
    }?;
    parsed.is_finite().then_some(parsed)
}

fn to_positive(raw: Option<&str>) -> Option<f64> {
    to_number(raw).filter(|&v| v > 0.0)
}

fn json_num(v: f64) -> serde_json::Value {
    if v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

/// Port of `parseYtDlpProgress` (`src/main/media-download/yt-dlp-progress.ts:23`).
pub fn parse_yt_dlp_progress(line: String) -> Result<Option<serde_json::Value>, String> {
    let Some(marker) = line.find("NDPROG|") else {
        return Ok(None);
    };
    let tail = js_trim(&line[marker + "NDPROG|".len()..]);
    let fields: Vec<&str> = tail.split('|').collect();
    if fields.len() < 6 {
        return Ok(None);
    }
    let status = js_trim(fields[0]);
    if status.is_empty() {
        return Ok(None);
    }
    let Some(downloaded) = to_number(Some(fields[1])).filter(|&n| n >= 0.0) else {
        return Ok(None);
    };
    let total = to_positive(Some(fields[2]));
    let estimate = to_positive(Some(fields[3]));
    let speed = to_positive(Some(fields[4]));
    let eta = to_positive(Some(fields[5]));
    let raw_id = fields.get(6).map(|s| js_trim(s)).unwrap_or("");
    let video_id = (raw_id.len() == 11
        && raw_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')))
    .then_some(raw_id);
    let height = to_positive(fields.get(7).copied());
    let raw_ext = fields
        .get(8)
        .map(|s| js_trim(s).to_ascii_lowercase())
        .unwrap_or_default();
    let extension = ((1..=8).contains(&raw_ext.len())
        && raw_ext
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
    .then_some(raw_ext);

    Ok(Some(json!({
        "status": status,
        "downloadedBytes": json_num(downloaded.floor()),
        "totalBytes": total.or(estimate).map(json_num),
        "speedBps": speed.map(json_num),
        "etaSeconds": eta.map(|e| json_num(e.floor())),
        "videoId": video_id,
        "height": height.map(|h| json_num(h.floor())),
        "extension": extension,
    })))
}

#[cfg(test)]
mod tests {
    use super::{is_path_inside, media_tool_root, parse_yt_dlp_progress, sanitize_media_filename};

    #[test]
    fn sanitizes_filenames_and_reserved_names() {
        assert_eq!(
            sanitize_media_filename(
                "A nice video - YouTube".into(),
                "dQw4w9WgXcQ".into(),
                "mp4".into()
            )
            .unwrap(),
            "A nice video.mp4"
        );
        assert_eq!(
            sanitize_media_filename("CON.txt".into(), "dQw4w9WgXcQ".into(), "mp4".into()).unwrap(),
            "video-CON.txt.mp4"
        );
        assert_eq!(
            sanitize_media_filename("..".into(), "dQw4w9WgXcQ".into(), "mp4".into()).unwrap(),
            "YouTube-dQw4w9WgXcQ.mp4"
        );
    }

    #[test]
    fn checks_containment_and_tool_root() {
        assert!(
            is_path_inside(
                r"C:\Users\ex\Downloads".into(),
                r"C:\Users\ex\Downloads\v.mp4".into()
            )
            .unwrap()
        );
        assert!(
            !is_path_inside(
                r"C:\Users\ex\Downloads".into(),
                r"C:\Users\ex\Downloads\..\v.mp4".into()
            )
            .unwrap()
        );
        assert_eq!(
            media_tool_root("./x/y".into()).unwrap(),
            r"x\y\runtimes\media-downloader"
        );
    }

    #[test]
    fn parses_yt_dlp_progress_lines() {
        let parsed = parse_yt_dlp_progress(
            "[download] NDPROG|downloading|1024|2048|4096|512.5|3.2|dQw4w9WgXcQ|720|mp4".into(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(parsed["downloadedBytes"], 1024);
        assert_eq!(parsed["etaSeconds"], 3);
        assert_eq!(parsed["videoId"], "dQw4w9WgXcQ");
        assert!(
            parse_yt_dlp_progress("ordinary log".into())
                .unwrap()
                .is_none()
        );
    }
}
