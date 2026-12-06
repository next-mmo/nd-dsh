//! The Rust port of `src/shared/images.ts`.

#![forbid(unsafe_code)]

const MAX_PASTED_IMAGE_LENGTH: usize = 6_000_000 * 4 / 3;

/// Port of `isImageDataUrl` (`src/shared/images.ts:8`).
pub fn is_image_data_url(value: String) -> Result<bool, String> {
    if value.len() > MAX_PASTED_IMAGE_LENGTH {
        return Ok(false);
    }
    let Some(rest) = value.strip_prefix("data:image/") else {
        return Ok(false);
    };
    let rest = if let Some(r) = rest.strip_prefix("png;base64,") {
        r
    } else if let Some(r) = rest.strip_prefix("jpg;base64,") {
        r
    } else if let Some(r) = rest.strip_prefix("jpeg;base64,") {
        r
    } else if let Some(r) = rest.strip_prefix("gif;base64,") {
        r
    } else if let Some(r) = rest.strip_prefix("webp;base64,") {
        r
    } else {
        return Ok(false);
    };
    let body = rest
        .strip_suffix("==")
        .or_else(|| rest.strip_suffix('='))
        .unwrap_or(rest);
    Ok(!body.is_empty()
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/'))
}

/// Port of `imageMediaType` (`src/shared/images.ts:12`).
pub fn image_media_type(value: String) -> Result<Option<String>, String> {
    let Some(rest) = value.strip_prefix("data:image/") else {
        return Ok(None);
    };
    let Some((subtype, _)) = rest.split_once(";base64,") else {
        return Ok(None);
    };
    if subtype.is_empty()
        || !subtype.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-')
        })
    {
        return Ok(None);
    }
    Ok(Some(format!("image/{subtype}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_image_data_urls() {
        assert!(is_image_data_url("data:image/png;base64,AAAA==".into()).unwrap());
        assert!(is_image_data_url("data:image/jpeg;base64,abc123+/".into()).unwrap());
        assert!(!is_image_data_url("data:image/svg+xml;base64,AAAA".into()).unwrap());
        assert!(!is_image_data_url("data:image/png;base64,===".into()).unwrap());
    }

    #[test]
    fn extracts_media_type() {
        assert_eq!(
            image_media_type("data:image/svg+xml;base64,PHN2Zz4=".into()).unwrap(),
            Some("image/svg+xml".into())
        );
        assert_eq!(
            image_media_type("data:image/PNG;base64,AA==".into()).unwrap(),
            None
        );
        assert_eq!(
            image_media_type("data:image/;base64,AA==".into()).unwrap(),
            None
        );
    }
}
