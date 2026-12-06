//! The Rust port of `src/shared/attachments.ts`.

#![forbid(unsafe_code)]

use crate::utf16;

const TEXT_MEDIA_TYPES: &str = "application/json application/ld+json application/xml application/x-yaml application/yaml application/toml application/javascript application/x-javascript application/typescript application/sql application/graphql application/x-sh application/x-shellscript application/x-python application/x-ruby application/x-php application/x-perl application/x-lua application/x-httpd-php";

const TEXT_EXTENSIONS: &str = "txt text md markdown mdx json jsonc json5 yaml yml toml ini cfg conf csv tsv log html htm xhtml css scss less sass js jsx mjs cjs ts tsx mts cts py rb php lua pl r go rs java kt kts swift cs fs fsx c h cc cpp cxx hpp hh m mm sh bash zsh fish ps1 bat cmd sql graphql gql xml xsl xslt svg vue svelte astro env gitignore dockerfile";

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

fn is_media_type_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'#' | b'$' | b'&' | b'^' | b'_' | b'.' | b'+' | b'-'
        )
}

fn is_valid_media_type(s: &str) -> bool {
    let Some((left, right)) = s.split_once('/') else {
        return false;
    };
    !left.is_empty()
        && !right.is_empty()
        && left.as_bytes()[0].is_ascii_alphanumeric()
        && right.as_bytes()[0].is_ascii_alphanumeric()
        && left.bytes().all(is_media_type_token_char)
        && right.bytes().all(is_media_type_token_char)
}

/// Port of `isTextAttachment` (`src/shared/attachments.ts:42`).
pub fn is_text_attachment(media_type: String, name: String) -> Result<bool, String> {
    let normalized_type = js_trim(&media_type).to_lowercase();
    if normalized_type.starts_with("text/")
        || TEXT_MEDIA_TYPES.split(' ').any(|t| t == normalized_type)
        || normalized_type.ends_with("+json")
        || normalized_type.ends_with("+xml")
    {
        return Ok(true);
    }
    let extension = file_extension(name)?;
    Ok(!extension.is_empty() && TEXT_EXTENSIONS.split(' ').any(|e| e == extension))
}

/// Port of `fileExtension` (`src/shared/attachments.ts:51`).
pub fn file_extension(name: String) -> Result<String, String> {
    let normalized = name.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or("");
    let Some(dot) = base.rfind('.') else {
        return Ok(String::new());
    };
    if dot > 0 && dot < base.len() - 1 {
        Ok(base[dot + 1..].to_lowercase())
    } else {
        Ok(String::new())
    }
}

/// Port of `attachmentMediaType` (`src/shared/attachments.ts:57`).
pub fn attachment_media_type(media_type: String, name: String) -> Result<String, String> {
    let trimmed = js_trim(&media_type);
    if is_valid_media_type(trimmed) {
        let len = trimmed.len().min(200);
        return Ok(trimmed[..len].to_string());
    }
    let extension = file_extension(name)?;
    if extension.is_empty() {
        Ok("application/octet-stream".to_string())
    } else {
        let full = format!("application/{extension}");
        let units = utf16::units(&full);
        Ok(utf16::slice(&units, 0, 200))
    }
}

/// Port of `formatAttachmentBytes` (`src/shared/attachments.ts:64`).
pub fn format_attachment_bytes(bytes: f64) -> Result<String, String> {
    if !bytes.is_finite() || bytes <= 0.0 {
        return Ok("0 B".to_string());
    }
    if bytes < 1024.0 {
        let rounded = if bytes < 0.5 {
            0_u64
        } else {
            (bytes + 0.5).floor() as u64
        };
        return Ok(format!("{rounded} B"));
    }
    if bytes < 1024.0 * 1024.0 {
        let kb = bytes / 1024.0;
        if bytes < 10.0 * 1024.0 {
            return Ok(format!("{kb:.1} KB"));
        }
        return Ok(format!("{kb:.0} KB"));
    }
    let mb = bytes / 1024.0 / 1024.0;
    if mb >= 1e21 {
        let s = format!("{mb:e}");
        let js_exp = if let Some((mantissa, exp)) = s.split_once('e') {
            format!("{mantissa}e+{exp}")
        } else {
            s
        };
        return Ok(format!("{js_exp} MB"));
    }
    Ok(format!("{mb:.1} MB"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_lowercase_extension() {
        assert_eq!(file_extension("a\\b\\File.TSX".into()).unwrap(), "tsx");
        assert_eq!(file_extension(".gitignore".into()).unwrap(), "");
        assert_eq!(file_extension("foo.".into()).unwrap(), "");
    }

    #[test]
    fn detects_text_attachments() {
        assert!(is_text_attachment("TEXT/PLAIN".into(), "bin".into()).unwrap());
        assert!(is_text_attachment("".into(), "src/main.rs".into()).unwrap());
        assert!(!is_text_attachment("image/png".into(), "a.png".into()).unwrap());
    }

    #[test]
    fn resolves_media_type() {
        assert_eq!(
            attachment_media_type("  application/json ".into(), "x.bin".into()).unwrap(),
            "application/json"
        );
        assert_eq!(
            attachment_media_type("bad".into(), "notes.md".into()).unwrap(),
            "application/md"
        );
        assert_eq!(
            attachment_media_type("".into(), "README".into()).unwrap(),
            "application/octet-stream"
        );
    }

    #[test]
    fn formats_byte_sizes() {
        assert_eq!(format_attachment_bytes(0.0).unwrap(), "0 B");
        assert_eq!(format_attachment_bytes(-5.0).unwrap(), "0 B");
        assert_eq!(format_attachment_bytes(512.4).unwrap(), "512 B");
        assert_eq!(format_attachment_bytes(1536.0).unwrap(), "1.5 KB");
        assert_eq!(format_attachment_bytes(12_288.0).unwrap(), "12 KB");
        assert_eq!(
            format_attachment_bytes(2.0 * 1024.0 * 1024.0).unwrap(),
            "2.0 MB"
        );
    }
}
