//! The Rust port of `src/main/browser-platform/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

const MAX_DEPLOY_GAP_UTF16: usize = 80;

fn is_js_word_u16(u: u16) -> bool {
    u <= 0x7F && matches!(u as u8, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
}

fn is_js_space_u16(u: u16) -> bool {
    matches!(
        u,
        0x0009..=0x000D
            | 0x0020
            | 0x00A0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFEFF
    )
}

fn starts_with_ascii(units: &[u16], ascii: &[u8]) -> bool {
    units.len() >= ascii.len()
        && units
            .iter()
            .zip(ascii.iter())
            .all(|(&u, &b)| u == u16::from(b))
}

fn match_word_phrase(
    units: &[u16],
    pos: usize,
    first: &[u8],
    second: Option<&[u8]>,
) -> Option<usize> {
    if pos > 0 && is_js_word_u16(units[pos - 1]) {
        return None;
    }
    if !starts_with_ascii(&units[pos..], first) {
        return None;
    }
    let mut end = pos + first.len();
    if let Some(second_word) = second {
        let space_start = end;
        while end < units.len() && is_js_space_u16(units[end]) {
            end += 1;
        }
        if end == space_start || !starts_with_ascii(&units[end..], second_word) {
            return None;
        }
        end += second_word.len();
    }
    if end < units.len() && is_js_word_u16(units[end]) {
        return None;
    }
    Some(end)
}

fn has_any_phrase(units: &[u16], phrases: &[(&[u8], Option<&[u8]>)]) -> bool {
    (0..units.len()).any(|pos| {
        phrases
            .iter()
            .any(|&(first, second)| match_word_phrase(units, pos, first, second).is_some())
    })
}

fn has_window_pair(units: &[u16], lhs: &[&[u8]], rhs: &[&[u8]], max_gap: usize) -> bool {
    for pos in 0..units.len() {
        let Some(lhs_end) = lhs
            .iter()
            .find_map(|word| match_word_phrase(units, pos, word, None))
        else {
            continue;
        };
        let limit = (lhs_end + max_gap).min(units.len());
        if (lhs_end..=limit).any(|j| {
            rhs.iter()
                .any(|word| match_word_phrase(units, j, word, None).is_some())
        }) {
            return true;
        }
    }
    false
}

/// Port of `classifyBrowserAction` (`src/main/browser-platform/browser-policy-service.ts:216`).
pub fn classify_browser_action(
    operation: String,
    detail: Option<String>,
) -> Result<String, String> {
    let detail_str = detail.as_deref().unwrap_or("");
    let text = format!("{operation} {detail_str}").to_lowercase();
    let op = operation.to_lowercase();
    let units: Vec<u16> = text.encode_utf16().collect();

    const DESTRUCTIVE: &[(&[u8], Option<&[u8]>)] = &[
        (b"terraform", Some(b"destroy")),
        (b"drop", Some(b"database")),
        (b"drop", Some(b"schema")),
        (b"drop", Some(b"table")),
        (b"truncate", Some(b"table")),
        (b"delete", Some(b"from")),
        (b"delete", Some(b"account")),
        (b"delete", Some(b"production")),
        (b"delete", Some(b"prod")),
        (b"destroy", Some(b"production")),
        (b"destroy", Some(b"prod")),
    ];
    if has_any_phrase(&units, DESTRUCTIVE) {
        return Ok("data.destructive".to_string());
    }

    if has_window_pair(
        &units,
        &[b"prod", b"production"],
        &[b"deploy", b"release", b"publish", b"push", b"apply"],
        MAX_DEPLOY_GAP_UTF16,
    ) || has_window_pair(
        &units,
        &[b"deploy", b"release"],
        &[b"prod", b"production"],
        MAX_DEPLOY_GAP_UTF16,
    ) {
        return Ok("production.deploy".to_string());
    }

    const MONEY: &[(&[u8], Option<&[u8]>)] = &[
        (b"purchase", None),
        (b"buy", None),
        (b"checkout", None),
        (b"payment", None),
        (b"charge", None),
        (b"spend", None),
        (b"paid", None),
    ];
    if has_any_phrase(&units, MONEY) {
        return Ok("money.spend".to_string());
    }

    const PUBLISH: &[(&[u8], Option<&[u8]>)] = &[
        (b"send", None),
        (b"publish", None),
        (b"post", None),
        (b"submit", None),
        (b"create", Some(b"pr")),
        (b"git", Some(b"push")),
    ];
    if has_any_phrase(&units, PUBLISH) {
        return Ok("external.publish".to_string());
    }

    if op.contains("credential") || op.contains("autofill") {
        return Ok("credential.use".to_string());
    }
    if op.contains("download") {
        return Ok("file.download".to_string());
    }
    if op.contains("upload") {
        return Ok("file.upload".to_string());
    }
    if op.contains("history") {
        return Ok("browser.history".to_string());
    }
    if op.contains("extension") {
        return Ok("browser.extension.manage".to_string());
    }
    if op.contains("navigate") || op.contains("opentab") {
        return Ok("browser.navigate".to_string());
    }
    if op.contains("snapshot")
        || op.contains("screenshot")
        || op.contains("tabs")
        || op.contains("waitfor")
        || op.contains("downloads")
        || op.contains("sitetools.list")
    {
        return Ok("browser.read".to_string());
    }
    Ok("browser.interact".to_string())
}

/// Port of `companionTargetId` (`src/main/browser-platform/companion-browser-target.ts:6`).
pub fn companion_target_id(connection_id: String) -> Result<String, String> {
    Ok(format!("companion:{connection_id}"))
}

/// Port of `companionProfileId` (`src/main/browser-platform/companion-browser-target.ts:10`).
pub fn companion_profile_id(connection_id: String) -> Result<String, String> {
    Ok(format!("companion-profile:{connection_id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_browser_actions() {
        let cases = [
            ("browser.snapshot", "", "browser.read"),
            (
                "browser.navigate",
                "https://example.com",
                "browser.navigate",
            ),
            ("browser.autofill", "", "credential.use"),
            ("browser.cancelDownload", "", "file.download"),
            ("browser.extension.install", "", "browser.extension.manage"),
            ("browser.history", "", "browser.history"),
            (
                "browser.click",
                "deploy production release",
                "production.deploy",
            ),
            ("browser.click", "purchase checkout", "money.spend"),
            (
                "browser.siteTool",
                "publish post to customers",
                "external.publish",
            ),
            ("browser.click", "delete account", "data.destructive"),
            ("browser.fill", "", "browser.interact"),
        ];
        for (op, detail, expected) in cases {
            assert_eq!(
                classify_browser_action(op.into(), Some(detail.into())).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn enforces_utf16_gap_and_js_word_boundaries() {
        let exactly_80 = format!("prod {} deploy", "😀".repeat(39));
        assert_eq!(
            classify_browser_action("click".into(), Some(exactly_80)).unwrap(),
            "production.deploy"
        );
        let over_80 = format!("prod {} deploy", "😀".repeat(40));
        assert_eq!(
            classify_browser_action("click".into(), Some(over_80)).unwrap(),
            "browser.interact"
        );
        assert_eq!(
            classify_browser_action("click".into(), Some("preprod deploy".into())).unwrap(),
            "browser.interact"
        );
    }

    #[test]
    fn formats_companion_ids() {
        assert_eq!(companion_target_id("abc".into()).unwrap(), "companion:abc");
        assert_eq!(
            companion_profile_id("abc".into()).unwrap(),
            "companion-profile:abc"
        );
    }
}
