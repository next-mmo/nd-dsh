//! The Rust port of `src/main/rest-api/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Number, Value, json};

fn is_js_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn is_js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(_) => {
            !crate::js::is_undefined(v)
                && !crate::js::as_number(v).is_some_and(|f| f == 0.0 || f.is_nan())
        }
    }
}

fn js_parse_int_digits(s: &str) -> Value {
    if let Ok(n) = s.parse::<i64>()
        && n <= 9_007_199_254_740_991
    {
        return json!(n);
    }
    if let Ok(f) = s.parse::<f64>()
        && f.is_finite()
        && let Some(num) = Number::from_f64(f)
    {
        return Value::Number(num);
    }
    json!(1)
}

fn speaker_tag_of(text: &str) -> Option<&str> {
    let rest = text.strip_prefix('[')?;
    let end = rest.find(']')?;
    (end > 0).then(|| &text[..end + 2])
}

fn replace_or_prepend_speaker(text: &str, tag: &str) -> String {
    if text.starts_with(tag) {
        return text.to_string();
    }
    if let Some(existing) = speaker_tag_of(text) {
        let after = text[existing.len()..].trim_start_matches(is_js_ws);
        format!("{tag} {after}")
    } else {
        format!("{tag} {text}")
    }
}

fn make_block(index: Value, timecode: &str, text: String, speaker_tag: Option<&str>) -> Value {
    let mut map = Map::new();
    map.insert("index".into(), index);
    map.insert("timecode".into(), json!(timecode));
    map.insert("text".into(), json!(text));
    if let Some(tag) = speaker_tag {
        map.insert("speakerTag".into(), json!(tag));
    }
    Value::Object(map)
}

/// Port of `parseSrt` (`src/main/rest-api/srt-parser.ts:9`).
pub fn parse_srt(raw: String) -> Result<Vec<serde_json::Value>, String> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let no_bom = raw.strip_prefix('\u{FEFF}').unwrap_or(&raw);
    let normalized = no_bom.replace("\r\n", "\n").replace('\r', "\n");
    let cleaned = js_trim(&normalized);
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }

    let mut raw_blocks: Vec<Vec<&str>> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    for line in cleaned.split('\n') {
        let t = js_trim(line);
        if t.is_empty() {
            if !cur.is_empty() {
                raw_blocks.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(t);
        }
    }
    if !cur.is_empty() {
        raw_blocks.push(cur);
    }

    let mut blocks = Vec::new();
    for lines in raw_blocks {
        let mut index = json!(blocks.len() + 1);
        let mut timecode = "";
        let text_lines: &[&str];

        let line0 = lines[0];
        let is_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if is_digits(line0) && lines.len() >= 2 && lines[1].contains("-->") {
            index = js_parse_int_digits(line0);
            timecode = lines[1];
            text_lines = &lines[2..];
        } else if line0.contains("-->") {
            timecode = line0;
            text_lines = &lines[1..];
        } else if let Some(arrow_idx) = lines.iter().position(|l| l.contains("-->")) {
            if arrow_idx > 0 && is_digits(lines[arrow_idx - 1]) {
                index = js_parse_int_digits(lines[arrow_idx - 1]);
            }
            timecode = lines[arrow_idx];
            text_lines = &lines[arrow_idx + 1..];
        } else {
            text_lines = &lines;
        }

        let text = js_trim(&text_lines.join("\n")).to_string();
        let speaker_tag = speaker_tag_of(&text).map(str::to_string);
        blocks.push(make_block(
            index,
            js_trim(timecode),
            text,
            speaker_tag.as_deref(),
        ));
    }
    Ok(blocks)
}

fn value_to_js_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64()
                && f.is_finite()
                && f.fract() == 0.0
                && f.abs() < 1e21
            {
                return format!("{f:.0}");
            }
            n.to_string()
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Object(_) if crate::js::is_undefined(v) => "undefined".into(),
        Value::Object(o) => o
            .get("$num")
            .and_then(Value::as_str)
            .map_or_else(|| "[object Object]".into(), ToString::to_string),
        Value::Array(a) => a.iter().map(value_to_js_str).collect::<Vec<_>>().join(","),
    }
}

/// Port of `formatSrt` (`src/main/rest-api/srt-parser.ts:67`).
pub fn format_srt(blocks: serde_json::Value) -> Result<String, String> {
    if !is_js_truthy(&blocks) {
        return Ok(String::new());
    }
    let Some(arr) = blocks.as_array() else {
        if let Value::String(s) = &blocks
            && s.is_empty()
        {
            return Ok(String::new());
        }
        return Err("blocks.map is not a function".into());
    };
    if arr.is_empty() {
        return Ok(String::new());
    }
    let mut parts = Vec::with_capacity(arr.len());
    for (i, b) in arr.iter().enumerate() {
        let Some(obj) = b.as_object() else {
            return Err("Cannot read properties of undefined (reading 'trim')".into());
        };
        let Some(text_val) = obj
            .get("text")
            .filter(|v| !v.is_null() && !crate::js::is_undefined(v))
        else {
            return Err("Cannot read properties of undefined (reading 'trim')".into());
        };
        let Value::String(text) = text_val else {
            return Err("b.text.trim is not a function".into());
        };
        let idx = obj
            .get("index")
            .filter(|v| is_js_truthy(v))
            .map(value_to_js_str)
            .unwrap_or_else(|| (i + 1).to_string());
        let tc = obj
            .get("timecode")
            .filter(|v| is_js_truthy(v))
            .map(value_to_js_str)
            .unwrap_or_else(|| "00:00:00,000 --> 00:00:00,000".into());
        parts.push(format!("{idx}\n{tc}\n{}", js_trim(text)));
    }
    Ok(format!("{}\n", parts.join("\n\n")))
}

/// Port of `chunkSrtBlocks` (`src/main/rest-api/srt-parser.ts:83`).
pub fn chunk_srt_blocks(
    blocks: serde_json::Value,
    batch_size: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if blocks.is_null() || crate::js::is_undefined(&blocks) {
        return Err("Cannot read properties of null (reading 'length')".into());
    }
    let bs = if crate::js::is_undefined(&batch_size) {
        25.0
    } else {
        crate::js::as_number(&batch_size).unwrap_or(0.0)
    };
    let size = if bs.is_nan() { f64::NAN } else { bs.max(1.0) };

    if let Value::String(s) = blocks {
        let units: Vec<u16> = s.encode_utf16().collect();
        let mut chunks = Vec::new();
        let mut i = 0.0_f64;
        while i < units.len() as f64 {
            let start = (i.trunc() as usize).min(units.len());
            let end = if size.is_nan() {
                0
            } else {
                let e = i + size;
                if e.is_infinite() || e >= units.len() as f64 {
                    units.len()
                } else {
                    (e.trunc() as usize).min(units.len())
                }
            };
            let slice = if end > start { &units[start..end] } else { &[] };
            chunks.push(crate::js::utf16_string(slice));
            if size.is_nan() || size.is_infinite() {
                break;
            }
            i += size;
        }
        return Ok(Value::Array(chunks));
    }

    let Some(arr) = blocks.as_array() else {
        return Ok(json!([]));
    };
    let mut chunks = Vec::new();
    let mut i = 0.0_f64;
    while i < arr.len() as f64 {
        let start = (i.trunc() as usize).min(arr.len());
        let end = if size.is_nan() {
            0
        } else {
            let e = i + size;
            if e.is_infinite() || e >= arr.len() as f64 {
                arr.len()
            } else {
                (e.trunc() as usize).min(arr.len())
            }
        };
        let slice = if end > start {
            arr[start..end].to_vec()
        } else {
            Vec::new()
        };
        chunks.push(Value::Array(slice));
        if size.is_nan() || size.is_infinite() {
            break;
        }
        i += size;
    }
    Ok(Value::Array(chunks))
}

fn match_fence_open(s: &str) -> Option<usize> {
    let rest = s.strip_prefix("```")?;
    let mut off = 3;
    let lower = rest
        .get(..6)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if lower.starts_with("subrip") {
        off += 6;
    } else if lower.starts_with("srt") {
        off += 3;
    }
    let after = &s[off..];
    let ws: usize = after
        .chars()
        .take_while(|&c| is_js_ws(c))
        .map(char::len_utf8)
        .sum();
    Some(off + ws)
}

fn parse_ts(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut p = 0;
    let d1 = b.iter().take(2).take_while(|c| c.is_ascii_digit()).count();
    if d1 == 0 {
        return None;
    }
    p += d1;
    if b.get(p) != Some(&b':')
        || !b.get(p + 1).is_some_and(u8::is_ascii_digit)
        || !b.get(p + 2).is_some_and(u8::is_ascii_digit)
        || b.get(p + 3) != Some(&b':')
        || !b.get(p + 4).is_some_and(u8::is_ascii_digit)
        || !b.get(p + 5).is_some_and(u8::is_ascii_digit)
        || !matches!(b.get(p + 6), Some(b',' | b'.'))
    {
        return None;
    }
    p += 7;
    let ms = b[p..]
        .iter()
        .take(3)
        .take_while(|c| c.is_ascii_digit())
        .count();
    if ms == 0 {
        return None;
    }
    Some(p + ms)
}

fn is_srt_block_start(s: &str) -> bool {
    let b = s.as_bytes();
    let d = b.iter().take_while(|c| c.is_ascii_digit()).count();
    if d == 0 {
        return false;
    }
    let mut rest = &s[d..];
    rest = rest.trim_start_matches(|c: char| c != '\n' && is_js_ws(c));
    let Some(after_nl) = rest.strip_prefix('\n') else {
        return false;
    };
    let after_ws = after_nl.trim_start_matches(is_js_ws);
    let Some(ts1) = parse_ts(after_ws) else {
        return false;
    };
    let after_ts1 = after_ws[ts1..].trim_start_matches(is_js_ws);
    let Some(after_arrow) = after_ts1.strip_prefix("-->") else {
        return false;
    };
    let after_arrow_ws = after_arrow.trim_start_matches(is_js_ws);
    parse_ts(after_arrow_ws).is_some()
}

/// Port of `cleanSrtResponse` (`src/main/rest-api/srt-parser.ts:95`).
pub fn clean_srt_response(response: String) -> Result<String, String> {
    if response.is_empty() {
        return Ok(String::new());
    }
    let mut cleaned = js_trim(&response).to_string();
    let fenced_opt = cleaned.match_indices("```").find_map(|(pos, _)| {
        let content_start = pos + match_fence_open(&cleaned[pos..])?;
        let close_rel = cleaned[content_start..].find("```")?;
        Some(&cleaned[content_start..content_start + close_rel])
    });
    if let Some(fenced) = fenced_opt
        && !js_trim(fenced).is_empty()
    {
        cleaned = js_trim(fenced).to_string();
    } else {
        if let Some(off) = match_fence_open(&cleaned) {
            cleaned = cleaned[off..].to_string();
        }
        let trimmed_end = cleaned.trim_end_matches(is_js_ws);
        if let Some(without_close) = trimmed_end.strip_suffix("```") {
            cleaned = js_trim(without_close).to_string();
        } else {
            cleaned = js_trim(&cleaned).to_string();
        }
    }

    let mut srt_start = None;
    for (idx, _) in std::iter::once((0, "\n")).chain(cleaned.match_indices('\n')) {
        let cand_pos = if idx == 0 { 0 } else { idx + 1 };
        if is_srt_block_start(&cleaned[cand_pos..]) {
            srt_start = Some(cand_pos);
            break;
        }
    }
    if let Some(pos) = srt_start {
        cleaned = js_trim(&cleaned[pos..]).to_string();
    }
    Ok(js_trim(&cleaned).to_string())
}

fn preserve_orig(orig: &Value, text: String) -> Value {
    let idx = orig
        .get("index")
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    let tc = orig
        .get("timecode")
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    let mut m = Map::new();
    m.insert("index".into(), idx);
    m.insert("timecode".into(), tc);
    m.insert("text".into(), Value::String(text));
    if let Some(tag) = orig.get("speakerTag").filter(|v| is_js_truthy(v)) {
        m.insert("speakerTag".into(), tag.clone());
    }
    Value::Object(m)
}

/// Port of `mergeTranslatedChunk` (`src/main/rest-api/srt-parser.ts:122`).
pub fn merge_translated_chunk(
    original_chunk: serde_json::Value,
    raw_translation: String,
) -> Result<serde_json::Value, String> {
    if original_chunk.is_null() || crate::js::is_undefined(&original_chunk) {
        return Err("Cannot read properties of null (reading 'length')".into());
    }
    let cleaned = clean_srt_response(raw_translation)?;
    let parsed = parse_srt(cleaned.clone())?;
    let Some(orig_arr) = original_chunk.as_array() else {
        let lines_count = cleaned
            .split('\n')
            .map(js_trim)
            .filter(|l| {
                !l.is_empty() && !l.bytes().all(|b| b.is_ascii_digit()) && !l.contains("-->")
            })
            .count();
        if !parsed.is_empty() || lines_count == 0 {
            // Note: JS checks originalChunk.length (undefined for non-array), so if parsed > 0 it calls .map and throws
            if !parsed.is_empty() {
                return Err("originalChunk.map is not a function".into());
            }
        }
        return Ok(original_chunk);
    };

    if parsed.len() == orig_arr.len() {
        let out = orig_arr
            .iter()
            .enumerate()
            .map(|(i, orig)| {
                let mut text = parsed[i]
                    .get("text")
                    .and_then(Value::as_str)
                    .map(|s| js_trim(s).to_string())
                    .unwrap_or_else(|| {
                        orig.get("text")
                            .and_then(Value::as_str)
                            .map(|s| js_trim(s).to_string())
                            .unwrap_or_default()
                    });
                if let Some(tag) = orig
                    .get("speakerTag")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    text = replace_or_prepend_speaker(&text, tag);
                }
                preserve_orig(orig, text)
            })
            .collect();
        return Ok(Value::Array(out));
    }

    if !parsed.is_empty() {
        let out = orig_arr
            .iter()
            .enumerate()
            .map(|(i, orig)| {
                if let Some(trans) = parsed.get(i)
                    && let Some(t) = trans.get("text").and_then(Value::as_str)
                    && !js_trim(t).is_empty()
                {
                    let mut text = js_trim(t).to_string();
                    if let Some(tag) = orig
                        .get("speakerTag")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        text = replace_or_prepend_speaker(&text, tag);
                    }
                    return preserve_orig(orig, text);
                }
                orig.clone()
            })
            .collect();
        return Ok(Value::Array(out));
    }

    let lines: Vec<&str> = cleaned
        .split('\n')
        .map(js_trim)
        .filter(|l| !l.is_empty() && !l.bytes().all(|b| b.is_ascii_digit()) && !l.contains("-->"))
        .collect();
    if lines.len() == orig_arr.len() {
        let out = orig_arr
            .iter()
            .enumerate()
            .map(|(i, orig)| {
                let mut text = lines[i].to_string();
                if let Some(tag) = orig
                    .get("speakerTag")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    text = replace_or_prepend_speaker(&text, tag);
                }
                preserve_orig(orig, text)
            })
            .collect();
        return Ok(Value::Array(out));
    }

    Ok(Value::Array(orig_arr.clone()))
}

/// Port of `buildDubbingPrompt` (`src/main/rest-api/srt-parser.ts:203`).
pub fn build_dubbing_prompt(
    srt_chunk_text: String,
    target_language: serde_json::Value,
    custom_instructions: serde_json::Value,
) -> Result<String, String> {
    let lang = if crate::js::is_undefined(&target_language) {
        "Khmer".to_string()
    } else {
        value_to_js_str(&target_language)
    };
    let custom_section = match custom_instructions {
        Value::Null => String::new(),
        v if crate::js::is_undefined(&v) => String::new(),
        Value::String(ref s) => {
            let t = js_trim(s);
            if t.is_empty() {
                String::new()
            } else {
                format!("\nAdditional instructions:\n{t}\n")
            }
        }
        _ => return Err("customInstructions?.trim is not a function".into()),
    };
    let mut lines = vec![
        format!(
            "Translate the following subtitles into natural {lang} suitable for professional movie dubbing."
        ),
        String::new(),
        "Requirements:".into(),
        "- Keep the exact SRT format unchanged.".into(),
        "- Preserve subtitle numbering exactly.".into(),
        "- Preserve all original timecodes exactly.".into(),
        "- Keep all speaker tags such as [SPEAKER_00], [SPEAKER_01], [Alice], etc.".into(),
        "- Do not remove, rename, translate, or reorder speaker tags.".into(),
        format!("- Translate only the dialogue text into {lang}."),
        format!(
            "- Make the {lang} sound natural, emotional, conversational, and easy for voice actors to perform."
        ),
        "- Use short, smooth sentences that fit the subtitle timing.".into(),
        "- Match the character tone, emotion, urgency, and relationship in each scene.".into(),
        format!("- Prefer spoken {lang} for dubbing, not stiff written {lang}."),
        format!("- Avoid overly formal {lang} unless the character or scene requires it."),
        "- Keep line length practical for subtitle timing and mouth movement.".into(),
        format!("- If a line is already {lang}, lightly improve naturalness only when needed."),
        "- Do not add explanations, notes, markdown, code fences, or extra formatting.".into(),
        "- Output ONLY valid SRT subtitles.".into(),
    ];
    if !custom_section.is_empty() {
        lines.push(custom_section);
    }
    lines.push("Subtitles to translate:".into());
    lines.push(js_trim(&srt_chunk_text).to_string());
    Ok(lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

#[cfg(test)]
mod tests {
    use super::{
        build_dubbing_prompt, chunk_srt_blocks, clean_srt_response, format_srt,
        merge_translated_chunk, parse_srt,
    };
    use serde_json::json;

    #[test]
    fn parses_formats_and_merges_srt() {
        let srt = "\u{FEFF}1\r\n00:00:01,000 --> 00:00:02,000\r\n[Alice] Hello\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\n[Bob] Hi\r\n";
        let blocks = parse_srt(srt.into()).unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0]["speakerTag"], "[Alice]");
        assert_eq!(
            format_srt(json!(blocks)).unwrap(),
            "1\n00:00:01,000 --> 00:00:02,000\n[Alice] Hello\n\n2\n00:00:03,000 --> 00:00:04,000\n[Bob] Hi\n"
        );
        let merged = merge_translated_chunk(
            json!(blocks),
            "1\n00:00:01,000 --> 00:00:02,000\nBonjour\n\n2\n00:00:03,000 --> 00:00:04,000\n[Other] Salut".into(),
        )
        .unwrap();
        assert_eq!(merged[0]["text"], "[Alice] Bonjour");
        assert_eq!(merged[1]["text"], "[Bob] Salut");
    }

    #[test]
    fn cleans_chunks_and_builds_prompt() {
        let cleaned = clean_srt_response(
            "Preamble\n```srt\n1\n00:00:01,000 --> 00:00:02,000\nHi\n```".into(),
        )
        .unwrap();
        assert!(cleaned.starts_with("1\n00:00:01,000"));
        let chunks = chunk_srt_blocks(json!([1, 2, 3]), json!(2)).unwrap();
        assert_eq!(chunks.as_array().unwrap().len(), 2);
        let prompt = build_dubbing_prompt(
            "1\n00:00:01,000 --> 00:00:02,000\nHi".into(),
            crate::js::undefined(),
            json!("Keep short"),
        )
        .unwrap();
        assert!(prompt.contains("natural Khmer"));
        assert!(prompt.contains("Keep short"));
    }
}
