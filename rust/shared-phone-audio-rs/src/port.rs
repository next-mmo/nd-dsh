//! The Rust port of `src/shared/phone-audio.ts`.

#![forbid(unsafe_code)]

const DESIRED: &[(&str, &str)] = &[
    ("stereo", "1"),
    ("sprop-stereo", "1"),
    ("maxaveragebitrate", "128000"),
    ("ptime", "10"),
    ("minptime", "10"),
    ("useinbandfec", "1"),
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn match_opus_rtpmap(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("a=rtpmap:")?;
    let digit_end = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_end == 0 {
        return None;
    }
    let payload = &rest[..digit_end];
    let after_digits = &rest[digit_end..];
    let after_ws = after_digits.trim_start_matches(|c: char| c.is_whitespace());
    if after_ws.len() == after_digits.len() {
        return None;
    }
    // Match `opus/48000` or `opus/48000/2` (ASCII case-insensitive, matching JS `/i` without long-s).
    let target = "opus/48000";
    if after_ws.len() < target.len() || !after_ws[..target.len()].eq_ignore_ascii_case(target) {
        return None;
    }
    Some(payload)
}

fn upsert_param(params: &mut Vec<(String, String)>, key: &str, val: &str) {
    if let Some((_, existing)) = params.iter_mut().find(|(k, _)| k == key) {
        *existing = val.to_string();
    } else {
        params.push((key.to_string(), val.to_string()));
    }
}

/// Port of `preferLowLatencyOpusSdp` (`src/shared/phone-audio.ts:213`).
pub fn prefer_low_latency_opus_sdp(sdp: String) -> Result<String, String> {
    let lines: Vec<String> = sdp
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    let mut opus_payload: Option<String> = None;
    for line in &lines {
        if let Some(p) = match_opus_rtpmap(line) {
            opus_payload = Some(p.to_string());
            break;
        }
    }
    let Some(payload) = opus_payload else {
        return Ok(sdp);
    };

    let fmtp_prefix = format!("a=fmtp:{payload} ");
    let mut updated_fmtp = false;
    let mut out: Vec<String> = lines
        .into_iter()
        .map(|line| {
            if let Some(rest) = line.strip_prefix(&fmtp_prefix) {
                updated_fmtp = true;
                let mut params: Vec<(String, String)> = Vec::new();
                for part in rest.split(';') {
                    let trimmed = js_trim(part);
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(eq) = trimmed.find('=')
                        && eq > 0
                    {
                        let k = js_trim(&trimmed[..eq]);
                        let v = js_trim(&trimmed[eq + 1..]);
                        upsert_param(&mut params, k, v);
                    } else {
                        upsert_param(&mut params, trimmed, "");
                    }
                }
                for &(k, v) in DESIRED {
                    upsert_param(&mut params, k, v);
                }
                let serialized: Vec<String> = params
                    .into_iter()
                    .map(|(k, v)| if v.is_empty() { k } else { format!("{k}={v}") })
                    .collect();
                format!("{fmtp_prefix}{}", serialized.join(";"))
            } else {
                line
            }
        })
        .collect();

    if !updated_fmtp {
        let serialized: Vec<String> = DESIRED.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let rtpmap_prefix = format!("a=rtpmap:{payload} ");
        if let Some(idx) = out.iter().position(|line| line.starts_with(&rtpmap_prefix)) {
            out.insert(
                idx + 1,
                format!("a=fmtp:{payload} {}", serialized.join(";")),
            );
        }
    }

    Ok(out.join("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefer_low_latency_opus_sdp_updates_and_inserts() {
        let sdp = "v=0\na=rtpmap:111 opus/48000/2\na=fmtp:111 minptime=20;useinbandfec=0";
        let out = prefer_low_latency_opus_sdp(sdp.to_string()).unwrap();
        assert!(out.contains("a=fmtp:111 minptime=10;useinbandfec=1;stereo=1;sprop-stereo=1;maxaveragebitrate=128000;ptime=10"));

        let sdp_no_fmtp = "v=0\na=rtpmap:111 OPUS/48000";
        let out2 = prefer_low_latency_opus_sdp(sdp_no_fmtp.to_string()).unwrap();
        assert_eq!(
            out2,
            "v=0\r\na=rtpmap:111 OPUS/48000\r\na=fmtp:111 stereo=1;sprop-stereo=1;maxaveragebitrate=128000;ptime=10;minptime=10;useinbandfec=1"
        );
    }

    #[test]
    fn test_no_opus_returns_verbatim() {
        let sdp = "v=0\na=rtpmap:0 PCMU/8000";
        assert_eq!(prefer_low_latency_opus_sdp(sdp.to_string()).unwrap(), sdp);
    }
}
