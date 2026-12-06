//! The Rust port of `src/main/router/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn normalize_segments<'a>(parts: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut stack = Vec::new();
    for part in parts {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            stack.pop();
        } else {
            stack.push(part);
        }
    }
    stack
}

fn is_win32_sep(ch: char) -> bool {
    ch == '\\' || ch == '/'
}

fn split_win32_drive(s: &str) -> Option<(char, &str)> {
    let mut chars = s.chars();
    let drive = chars.next()?;
    if drive.is_ascii_alphabetic() && chars.next() == Some(':') {
        Some((drive, &s[2..]))
    } else {
        None
    }
}

fn parse_win32_root(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && is_win32_sep(bytes[0] as char) && is_win32_sep(bytes[1] as char) {
        let rest = &s[2..];
        let trimmed = rest.trim_start_matches(is_win32_sep);
        let mut parts = trimmed.split(is_win32_sep).filter(|p| !p.is_empty());
        if let (Some(_server), Some(share)) = (parts.next(), parts.next()) {
            let after_share_offset = share.as_ptr() as usize - s.as_ptr() as usize + share.len();
            return (&s[..after_share_offset], &s[after_share_offset..]);
        }
        return ("\\\\", rest);
    }
    if let Some((_, after)) = split_win32_drive(s)
        && after.starts_with(is_win32_sep)
    {
        return (&s[..2], after);
    }
    ("", s)
}

fn win32_resolve(input: &str, cwd: &str) -> String {
    let normalized = input.replace('/', "\\");
    let cwd_norm = cwd.replace('/', "\\");

    let (base, tail): (String, String) = if let Some(unc_rest) = normalized.strip_prefix("\\\\") {
        let trimmed = unc_rest.trim_start_matches('\\');
        let mut parts = trimmed.split('\\').filter(|p| !p.is_empty());
        match (parts.next(), parts.next()) {
            (Some(server), Some(share)) => {
                let offset = share.as_ptr() as usize - normalized.as_ptr() as usize + share.len();
                (
                    format!("\\\\{server}\\{share}\\"),
                    normalized[offset..].to_string(),
                )
            }
            _ => ("\\\\".to_string(), unc_rest.to_string()),
        }
    } else if let Some((drive, after)) = split_win32_drive(&normalized) {
        if after.starts_with('\\') {
            (format!("{drive}:\\"), after.to_string())
        } else {
            let (cwd_root, cwd_tail) = parse_win32_root(&cwd_norm);
            if let Some((cwd_drive, _)) = split_win32_drive(cwd_root)
                && cwd_drive.eq_ignore_ascii_case(&drive)
            {
                (format!("{cwd_drive}:\\"), format!("{cwd_tail}\\{after}"))
            } else {
                (format!("{drive}:\\"), after.to_string())
            }
        }
    } else if let Some(after) = normalized.strip_prefix('\\') {
        let (cwd_root, _) = parse_win32_root(&cwd_norm);
        if cwd_root.is_empty() {
            ("\\".to_string(), after.to_string())
        } else {
            (format!("{cwd_root}\\"), after.to_string())
        }
    } else {
        let (cwd_root, cwd_tail) = parse_win32_root(&cwd_norm);
        let root = if cwd_root.is_empty() {
            "\\".to_string()
        } else {
            format!("{cwd_root}\\")
        };
        (root, format!("{cwd_tail}\\{normalized}"))
    };

    let segments = normalize_segments(tail.split('\\'));
    if segments.is_empty() {
        base
    } else {
        format!("{base}{}", segments.join("\\"))
    }
}

fn win32_relative(from: &str, to: &str) -> String {
    let from_is_unc = from.starts_with("\\\\");
    let to_is_unc = to.starts_with("\\\\");
    if from_is_unc != to_is_unc {
        return to.to_string();
    }

    let from_trimmed = from.trim_matches('\\');
    let to_trimmed = to.trim_matches('\\');
    let from_segs: Vec<&str> = if from_trimmed.is_empty() {
        Vec::new()
    } else {
        from_trimmed.split('\\').collect()
    };
    let to_segs: Vec<&str> = if to_trimmed.is_empty() {
        Vec::new()
    } else {
        to_trimmed.split('\\').collect()
    };

    let common = from_segs
        .iter()
        .zip(to_segs.iter())
        .take_while(|(a, b)| a.to_lowercase() == b.to_lowercase())
        .count();

    if common == 0 && (!from_segs.is_empty() || !to_segs.is_empty()) {
        return to.to_string();
    }

    let mut out = vec![".."; from_segs.len() - common];
    out.extend_from_slice(&to_segs[common..]);
    out.join("\\")
}

fn posix_resolve(input: &str, cwd: &str) -> String {
    let combined = if input.starts_with('/') {
        input.to_string()
    } else {
        format!("{cwd}/{input}")
    };
    let segments = normalize_segments(combined.split('/'));
    if segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segments.join("/"))
    }
}

fn posix_relative(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from_parts: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let to_parts: Vec<&str> = to.split('/').filter(|p| !p.is_empty()).collect();
    let common = from_parts
        .iter()
        .zip(to_parts.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = vec![".."; from_parts.len() - common];
    out.extend_from_slice(&to_parts[common..]);
    out.join("/")
}

/// Port of `isInsideDirectory` (`src/main/router/local-release.ts:223`).
pub fn is_inside_directory(parent: String, child: String) -> Result<bool, String> {
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| {
            if cfg!(windows) {
                "C:\\".to_string()
            } else {
                "/".to_string()
            }
        });

    let relative_path = if cfg!(windows) {
        let p = win32_resolve(&parent, &cwd);
        let c = win32_resolve(&child, &cwd);
        win32_relative(&p, &c)
    } else {
        let p = posix_resolve(&parent, &cwd);
        let c = posix_resolve(&child, &cwd);
        posix_relative(&p, &c)
    };

    Ok(relative_path.is_empty()
        || (!relative_path.starts_with("..") && !relative_path.contains(':')))
}

#[cfg(test)]
mod tests {
    use super::is_inside_directory;

    #[test]
    fn inside_directory_checks_containment() {
        let cwd = std::env::current_dir().unwrap();
        let parent = cwd.to_string_lossy().into_owned();
        let child = cwd.join("src").join("main").to_string_lossy().into_owned();
        let sibling = cwd
            .parent()
            .unwrap()
            .join("other-dir")
            .to_string_lossy()
            .into_owned();

        assert!(is_inside_directory(parent.clone(), parent.clone()).unwrap());
        assert!(is_inside_directory(parent.clone(), child).unwrap());
        assert!(!is_inside_directory(parent.clone(), sibling).unwrap());
        assert!(!is_inside_directory(parent, "..foo".to_string()).unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn windows_case_and_drive_semantics() {
        assert!(
            is_inside_directory("C:\\Repo\\Sub".into(), "c:\\repo\\sub\\file.ts".into()).unwrap()
        );
        assert!(!is_inside_directory("C:\\Repo".into(), "D:\\Repo\\file.ts".into()).unwrap());
        assert!(is_inside_directory("C:\\Repo".into(), "C:\\Repo\\trailing.".into()).unwrap());
    }
}
