//! The Rust port of `src/main/workflows/`.

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

fn is_win_sep(b: u8) -> bool {
    b == b'\\' || b == b'/'
}

fn win32_normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let bytes = path.as_bytes();
    let len = bytes.len();
    let mut device = String::new();
    let mut is_absolute = false;
    let mut root_end = 0usize;

    if is_win_sep(bytes[0]) {
        is_absolute = true;
        if len > 1 && is_win_sep(bytes[1]) {
            let mut j = 2;
            let mut last = j;
            while j < len && !is_win_sep(bytes[j]) {
                j += 1;
            }
            if j < len && j != last {
                let first_part = &path[last..j];
                while j < len && is_win_sep(bytes[j]) {
                    j += 1;
                }
                last = j;
                while j < len && !is_win_sep(bytes[j]) {
                    j += 1;
                }
                if j == len || j != last {
                    device = format!("\\\\{first_part}\\{}", &path[last..j]);
                    root_end = j;
                }
            }
        } else {
            root_end = 1;
        }
    } else if len > 1 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        device = path[..2].to_string();
        root_end = 2;
        if len > 2 && is_win_sep(bytes[2]) {
            is_absolute = true;
            root_end = 3;
        }
    }

    let mut stack: Vec<&str> = Vec::new();
    for seg in path[root_end..].split(['\\', '/']) {
        match seg {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|&s| s != "..") {
                    stack.pop();
                } else if !is_absolute {
                    stack.push("..");
                }
            }
            other => stack.push(other),
        }
    }
    let mut tail = stack.join("\\");
    if tail.is_empty() && !is_absolute {
        tail = ".".to_string();
    }
    if !is_absolute && device.is_empty() && (tail == ":" || tail.contains(":\\")) {
        tail = format!(".\\{tail}");
    }
    if !device.is_empty() {
        if is_absolute {
            format!("{device}\\{tail}")
        } else {
            format!("{device}{tail}")
        }
    } else if is_absolute {
        format!("\\{tail}")
    } else {
        tail
    }
}

fn node_join(parts: &[&str]) -> String {
    let non_empty: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    if non_empty.is_empty() {
        return ".".to_string();
    }
    if cfg!(windows) {
        let mut joined = non_empty.join("\\");
        let first = non_empty[0].as_bytes();
        let is_unc_start = first.len() >= 3
            && is_win_sep(first[0])
            && is_win_sep(first[1])
            && !is_win_sep(first[2]);
        if !is_unc_start {
            let leading_seps = joined.bytes().take_while(|&b| is_win_sep(b)).count();
            if leading_seps >= 2 {
                joined = format!("\\{}", &joined[leading_seps..]);
            }
        }
        win32_normalize(&joined)
    } else {
        let joined = non_empty.join("/");
        let is_absolute = joined.starts_with('/');
        let mut stack: Vec<&str> = Vec::new();
        for seg in joined.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    if stack.last().is_some_and(|&s| s != "..") {
                        stack.pop();
                    } else if !is_absolute {
                        stack.push("..");
                    }
                }
                other => stack.push(other),
            }
        }
        let tail = stack.join("/");
        if is_absolute {
            format!("/{tail}")
        } else if tail.is_empty() {
            ".".to_string()
        } else {
            tail
        }
    }
}

fn is_file(path: &str) -> bool {
    fs::metadata(Path::new(path)).is_ok_and(|meta| meta.is_file())
}

/// Port of `locatePluginManifest` (`src/main/workflows/workflow-git.ts:83`).
pub async fn locate_plugin_manifest(root: String) -> Result<Option<String>, String> {
    let candidates = [
        node_join(&[&root, "nd-plugin.json"]),
        node_join(&[&root, "nd", "nd-plugin.json"]),
        node_join(&[
            &root,
            "packages",
            "agent-workflow-scrum",
            "plugin",
            "nd",
            "nd-plugin.json",
        ]),
    ];
    for file in candidates {
        if is_file(&file) {
            return Ok(Some(file));
        }
    }

    let packages_dir = node_join(&[&root, "packages"]);
    let Ok(entries) = fs::read_dir(Path::new(&packages_dir)) else {
        return Ok(None);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let sub_candidates = [
            node_join(&[&packages_dir, name_str, "plugin", "nd", "nd-plugin.json"]),
            node_join(&[&packages_dir, name_str, "plugin", "nd-plugin.json"]),
            node_join(&[&packages_dir, name_str, "nd-plugin.json"]),
        ];
        for file in sub_candidates {
            if is_file(&file) {
                return Ok(Some(file));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_root_nd_and_package_manifests() {
        let base =
            std::env::temp_dir().join(format!("nd-dsh-workflows-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let root_str = base.to_string_lossy().into_owned();

        let pkg_manifest = base
            .join("packages")
            .join("demo")
            .join("plugin")
            .join("nd-plugin.json");
        let _ = fs::create_dir_all(pkg_manifest.parent().unwrap_or(&base));
        let _ = fs::write(&pkg_manifest, "{}");

        let found = futures::executor::block_on(locate_plugin_manifest(root_str.clone()));
        assert_eq!(
            found,
            Ok(Some(node_join(&[
                &root_str,
                "packages",
                "demo",
                "plugin",
                "nd-plugin.json"
            ])))
        );

        let root_manifest = base.join("nd-plugin.json");
        let _ = fs::write(&root_manifest, "{}");
        let found_root = futures::executor::block_on(locate_plugin_manifest(root_str.clone()));
        assert_eq!(
            found_root,
            Ok(Some(node_join(&[&root_str, "nd-plugin.json"])))
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn returns_none_for_missing_directory() {
        let missing = std::env::temp_dir()
            .join("nd-dsh-nonexistent-workflows-dir-99999")
            .to_string_lossy()
            .into_owned();
        assert_eq!(
            futures::executor::block_on(locate_plugin_manifest(missing)),
            Ok(None)
        );
    }
}
