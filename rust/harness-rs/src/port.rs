//! The Rust port of `src/main/harness/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn js_parse_int_base10(s: &str) -> f64 {
    let trimmed = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    let (neg, rest) = if let Some(r) = trimmed.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = trimmed.strip_prefix('+') {
        (false, r)
    } else {
        (false, trimmed)
    };

    let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits_len == 0 {
        return f64::NAN;
    }

    let num_str = &rest[..digits_len];
    let val = num_str.parse::<f64>().unwrap_or(f64::INFINITY);
    if neg { -val } else { val }
}

struct ParsedVersion<'a> {
    core: Vec<f64>,
    prerelease: Option<Vec<&'a str>>,
}

fn parse_version(value: &str) -> ParsedVersion<'_> {
    let without_build = value.split('+').next().unwrap_or(value);
    match without_build.find('-') {
        None => ParsedVersion {
            core: without_build.split('.').map(js_parse_int_base10).collect(),
            prerelease: None,
        },
        Some(dash) => ParsedVersion {
            core: without_build[..dash]
                .split('.')
                .map(js_parse_int_base10)
                .collect(),
            prerelease: Some(without_build[dash + 1..].split('.').collect()),
        },
    }
}

fn is_ascii_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Port of `compareHarnessVersions` (`src/main/harness/harness-upstream.ts:64`).
pub fn compare_harness_versions(left: String, right: String) -> Result<f64, String> {
    let left_version = parse_version(&left);
    let right_version = parse_version(&right);

    for index in 0..3 {
        let l = left_version.core.get(index).copied().unwrap_or(0.0);
        let r = right_version.core.get(index).copied().unwrap_or(0.0);
        let diff = l - r;
        if diff != 0.0 {
            return Ok(diff);
        }
    }

    match (&left_version.prerelease, &right_version.prerelease) {
        (None, None) => Ok(0.0),
        (None, Some(_)) => Ok(1.0),
        (Some(_), None) => Ok(-1.0),
        (Some(lp), Some(rp)) => {
            let len = lp.len().max(rp.len());
            for index in 0..len {
                let Some(&left_part) = lp.get(index) else {
                    return Ok(-1.0);
                };
                let Some(&right_part) = rp.get(index) else {
                    return Ok(1.0);
                };
                let left_numeric = is_ascii_digits(left_part);
                let right_numeric = is_ascii_digits(right_part);
                if left_numeric && right_numeric {
                    let l = left_part.parse::<f64>().unwrap_or(f64::INFINITY);
                    let r = right_part.parse::<f64>().unwrap_or(f64::INFINITY);
                    let diff = l - r;
                    if diff != 0.0 {
                        return Ok(diff);
                    }
                } else if left_numeric != right_numeric {
                    return Ok(if left_numeric { -1.0 } else { 1.0 });
                } else if left_part != right_part {
                    return Ok(
                        if left_part.encode_utf16().cmp(right_part.encode_utf16())
                            == std::cmp::Ordering::Less
                        {
                            -1.0
                        } else {
                            1.0
                        },
                    );
                }
            }
            Ok(0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compare_harness_versions;

    #[test]
    fn compares_semver_and_prereleases() {
        assert_eq!(
            compare_harness_versions("1.2.3".into(), "1.2.3".into()).unwrap(),
            0.0
        );
        assert!(compare_harness_versions("1.2.4".into(), "1.2.3".into()).unwrap() > 0.0);
        assert!(compare_harness_versions("1.2.3".into(), "1.2.3-rc.1".into()).unwrap() > 0.0);
        assert!(compare_harness_versions("1.2.3-rc.2".into(), "1.2.3-rc.10".into()).unwrap() < 0.0);
        assert_eq!(
            compare_harness_versions("1.2.3-1".into(), "1.2.3-alpha".into()).unwrap(),
            -1.0
        );
        assert_eq!(
            compare_harness_versions("1.2.3+build1".into(), "1.2.3+build2".into()).unwrap(),
            0.0
        );
        assert!(
            compare_harness_versions("abc".into(), "1.0.0".into())
                .unwrap()
                .is_nan()
        );
    }
}
