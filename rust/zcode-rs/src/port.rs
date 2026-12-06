//! The Rust port of `src/main/engines/zcode/`.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::path::{Component, Path, PathBuf};

fn os_homedir() -> String {
    if cfg!(windows) {
        std::env::var("USERPROFILE").unwrap_or_default()
    } else {
        std::env::var("HOME").unwrap_or_default()
    }
}

fn normalize_join(base: &str, parts: &[&str]) -> String {
    let mut joined = if base.is_empty() {
        PathBuf::new()
    } else {
        let s = if cfg!(windows) {
            base.replace('/', "\\")
        } else {
            base.to_string()
        };
        PathBuf::from(s)
    };
    for part in parts {
        joined.push(part);
    }
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in joined.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => match stack.last() {
                Some(Component::Normal(_)) => {
                    stack.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                None | Some(Component::ParentDir) => stack.push(comp),
                Some(Component::CurDir) => {}
            },
            other => stack.push(other),
        }
    }
    if stack.is_empty() {
        return ".".to_string();
    }
    let out: PathBuf = stack.into_iter().collect();
    out.to_string_lossy().into_owned()
}

fn resolve_home_dir(home_dir: Option<Value>) -> Result<String, String> {
    let Some(val) = home_dir else {
        return Err("TypeError [ERR_INVALID_ARG_TYPE]: The \"path\" argument must be of type string. Received null".to_string());
    };
    if crate::js::is_undefined(&val) {
        return Ok(os_homedir());
    }
    if let Some(units) = crate::js::string_units(&val) {
        return Ok(String::from_utf16_lossy(&units));
    }
    Err(
        "TypeError [ERR_INVALID_ARG_TYPE]: The \"path\" argument must be of type string"
            .to_string(),
    )
}

/// Port of `zcodeCliConfigPath` (`src/main/engines/zcode/zcode-config.ts:37`).
pub fn zcode_cli_config_path(home_dir: Option<Value>) -> Result<String, String> {
    let base = resolve_home_dir(home_dir)?;
    Ok(normalize_join(&base, &[".zcode", "cli", "config.json"]))
}

/// Port of `zcodeCliConfigExists` (`src/main/engines/zcode/zcode-config.ts:229`).
pub fn zcode_cli_config_exists(home_dir: Option<Value>) -> Result<bool, String> {
    let path = zcode_cli_config_path(home_dir)?;
    Ok(Path::new(&path).exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_config_path_and_checks_existence() {
        let p = zcode_cli_config_path(Some(json!("C:/Users/example"))).unwrap();
        assert!(p.ends_with("config.json"));
        assert!(
            !zcode_cli_config_exists(Some(json!("C:/definitely-nonexistent-nd-zcode-dir")))
                .unwrap()
        );
        assert!(zcode_cli_config_path(None).is_err());
    }
}
