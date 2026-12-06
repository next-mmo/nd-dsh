//! The Rust port of `src/main/engines/agent-cli/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

const RESULT_SNIPPET_MAX_CHARS: usize = 4_000;

fn is_js_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn trim_js(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// Convert JS wire markers (`$undefined`, `$num`, `$utf16`) into the value JSON.stringify emits.
fn to_json_stringify_value(value: &Value, in_array: bool) -> Option<Value> {
    if crate::js::is_undefined(value) {
        return if in_array { Some(Value::Null) } else { None };
    }
    if let Some(n) = crate::js::as_number(value) {
        if n.is_nan() || n.is_infinite() {
            return Some(Value::Null);
        }
        if n == 0.0 {
            return Some(Value::from(0));
        }
        if n.fract() == 0.0 && n.abs() < 9_223_372_036_854_775_808.0 && (n as i64 as f64) == n {
            return Some(Value::from(n as i64));
        }
        return Some(crate::js::number(n));
    }
    if let Some(units) = crate::js::string_units(value) {
        return Some(Value::String(String::from_utf16_lossy(&units)));
    }
    match value {
        Value::Array(items) => {
            let out: Vec<Value> = items
                .iter()
                .map(|item| to_json_stringify_value(item, true).unwrap_or(Value::Null))
                .collect();
            Some(Value::Array(out))
        }
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                if let Some(converted) = to_json_stringify_value(v, false) {
                    out.insert(k.clone(), converted);
                }
            }
            Some(Value::Object(out))
        }
        other => Some(other.clone()),
    }
}

/// Port of `summarize` (`src/main/engines/agent-cli/agent-cli-support.ts:110`).
pub fn summarize(value: Value) -> Result<String, String> {
    let text = if let Some(units) = crate::js::string_units(&value) {
        String::from_utf16_lossy(&units)
    } else {
        let converted = if value.is_null() || crate::js::is_undefined(&value) {
            Value::Null
        } else {
            to_json_stringify_value(&value, false).unwrap_or(Value::Null)
        };
        serde_json::to_string_pretty(&converted).map_err(|e| e.to_string())?
    };

    let cleaned = trim_js(&text);
    let units = crate::utf16::units(cleaned);
    if units.len() <= RESULT_SNIPPET_MAX_CHARS {
        return Ok(cleaned.to_string());
    }
    let prefix = crate::utf16::slice(&units, 0, RESULT_SNIPPET_MAX_CHARS - 1);
    Ok(format!("{prefix}…"))
}

/// Port of `parseOpencodeModelList` (`src/main/engines/agent-cli/extra-cli-engines.ts:77`).
pub fn parse_opencode_model_list(stdout: String) -> Result<Vec<Value>, String> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut free: Vec<Value> = Vec::new();
    let mut paid: Vec<Value> = Vec::new();

    for raw_line in stdout.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let id = trim_js(line);
        if id.is_empty()
            || id.chars().any(is_js_whitespace)
            || !id.contains('/')
            || !seen.insert(id)
        {
            continue;
        }
        let model = json!({ "id": id });
        if id.len() >= 5 && id[id.len() - 5..].eq_ignore_ascii_case("-free") {
            free.push(model);
        } else {
            paid.push(model);
        }
    }

    free.extend(paid);
    Ok(free)
}

fn env_opt(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn env_non_empty(name: &str) -> Option<String> {
    env_opt(name).filter(|v| !v.is_empty())
}

fn home_dir() -> String {
    env_opt("USERPROFILE")
        .or_else(|| env_opt("HOME"))
        .unwrap_or_default()
}

fn normalize_path_lexical(path: PathBuf) -> String {
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in path.components() {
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
    let out: PathBuf = stack.into_iter().collect();
    out.to_string_lossy().into_owned()
}

fn resolve_path(value: &str) -> String {
    let normalized = if cfg!(windows) {
        value.replace('/', "\\")
    } else {
        value.to_string()
    };
    let p = PathBuf::from(&normalized);
    let joined = if p.is_absolute() {
        p
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if normalized.is_empty() {
            cwd
        } else {
            cwd.join(p)
        }
    };
    normalize_path_lexical(joined)
}

fn join_parts(base: &str, parts: &[&str]) -> String {
    let mut buf = PathBuf::from(base);
    for part in parts {
        buf.push(part);
    }
    buf.to_string_lossy().into_owned()
}

fn first_existing(override_name: &str, candidates: Vec<String>) -> Option<String> {
    if let Some(over) = env_non_empty(override_name) {
        let resolved = resolve_path(&over);
        return if Path::new(&resolved).exists() {
            Some(resolved)
        } else {
            None
        };
    }
    candidates
        .into_iter()
        .map(|entry| resolve_path(&entry))
        .find(|entry| Path::new(entry).exists())
}

fn npm_bin_candidates(name: &str) -> Vec<String> {
    let home = home_dir();
    let npm_bin = match env_non_empty("APPDATA") {
        Some(appdata) => join_parts(&appdata, &["npm"]),
        None => join_parts(&home, &[".npm-global", "bin"]),
    };
    if cfg!(windows) {
        vec![
            join_parts(&npm_bin, &[&format!("{name}.cmd")]),
            join_parts(&npm_bin, &[name]),
            join_parts(&home, &[".local", "bin", &format!("{name}.exe")]),
            join_parts(&home, &[".local", "bin", &format!("{name}.cmd")]),
            join_parts(&home, &[".local", "bin", name]),
        ]
    } else {
        vec![
            join_parts(&npm_bin, &[name]),
            join_parts(&home, &[".local", "bin", name]),
            join_parts("/opt/homebrew/bin", &[name]),
            join_parts("/home/linuxbrew/.linuxbrew/bin", &[name]),
            join_parts("/usr/local/bin", &[name]),
        ]
    }
}

fn opencode_desktop_bin_paths() -> Vec<String> {
    if cfg!(windows) {
        let local_app_data = env_opt("LOCALAPPDATA").unwrap_or_default();
        let program_files = env_opt("ProgramFiles")
            .or_else(|| env_opt("PROGRAMFILES"))
            .unwrap_or_default();
        let mut roots = Vec::new();
        if !local_app_data.is_empty() {
            roots.push(join_parts(
                &local_app_data,
                &["Programs", "@opencodedesktop"],
            ));
            roots.push(join_parts(
                &local_app_data,
                &["Programs", "opencode-desktop"],
            ));
        }
        if !program_files.is_empty() {
            roots.push(join_parts(&program_files, &["@opencodedesktop"]));
            roots.push(join_parts(&program_files, &["opencode-desktop"]));
        }
        roots
            .into_iter()
            .map(|root| join_parts(&root, &["resources", "opencode-cli.exe"]))
            .collect()
    } else if cfg!(target_os = "macos") {
        vec![join_parts(
            "/Applications",
            &["OpenCode.app", "Contents", "Resources", "opencode-cli"],
        )]
    } else {
        Vec::new()
    }
}

/// Port of `opencodeBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:47`).
pub fn opencode_bin_path() -> Result<Option<String>, String> {
    let home = home_dir();
    let program_data = env_opt("ProgramData")
        .or_else(|| env_opt("PROGRAMDATA"))
        .unwrap_or_default();
    let mut candidates = if cfg!(windows) {
        let mut v = vec![
            join_parts(&home, &[".opencode", "bin", "opencode.exe"]),
            join_parts(&home, &[".opencode", "bin", "opencode.cmd"]),
            join_parts(&home, &["scoop", "shims", "opencode.exe"]),
            join_parts(&home, &["scoop", "shims", "opencode.cmd"]),
        ];
        if !program_data.is_empty() {
            v.push(join_parts(
                &program_data,
                &["chocolatey", "bin", "opencode.exe"],
            ));
        }
        v
    } else {
        vec![join_parts(&home, &[".opencode", "bin", "opencode"])]
    };
    candidates.extend(opencode_desktop_bin_paths());
    candidates.extend(npm_bin_candidates("opencode"));
    Ok(first_existing("ND_DSH_OPENCODE_BINARY", candidates))
}

/// Port of `gooseBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:65`).
pub fn goose_bin_path() -> Result<Option<String>, String> {
    let home = home_dir();
    let mut candidates = if cfg!(windows) {
        vec![
            join_parts(&home, &[".local", "bin", "goose.exe"]),
            join_parts(&home, &[".local", "bin", "goose.cmd"]),
        ]
    } else {
        vec![
            join_parts(&home, &[".local", "bin", "goose"]),
            "/usr/local/bin/goose".to_string(),
        ]
    };
    candidates.extend(npm_bin_candidates("goose"));
    Ok(first_existing("ND_DSH_GOOSE_BINARY", candidates))
}

/// Port of `jcodeBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:75`).
pub fn jcode_bin_path() -> Result<Option<String>, String> {
    let home = home_dir();
    let local_app_data = env_opt("LOCALAPPDATA").unwrap_or_default();
    let mut candidates = if cfg!(windows) {
        let mut v = Vec::new();
        if !local_app_data.is_empty() {
            v.push(join_parts(&local_app_data, &["jcode", "bin", "jcode.exe"]));
        }
        v.push(join_parts(&home, &[".local", "bin", "jcode.exe"]));
        v.push(join_parts(&home, &[".local", "bin", "jcode.cmd"]));
        v
    } else {
        vec![join_parts(&home, &[".local", "bin", "jcode"])]
    };
    candidates.extend(npm_bin_candidates("jcode"));
    Ok(first_existing("ND_DSH_JCODE_BINARY", candidates))
}

/// Port of `hermesBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:90`).
pub fn hermes_bin_path() -> Result<Option<String>, String> {
    let home = home_dir();
    let local_app_data = env_opt("LOCALAPPDATA").unwrap_or_default();
    let mut candidates = if cfg!(windows) {
        let mut v = Vec::new();
        if !local_app_data.is_empty() {
            v.push(join_parts(
                &local_app_data,
                &["hermes", "bin", "hermes.exe"],
            ));
            v.push(join_parts(
                &local_app_data,
                &["hermes", "hermes-agent", "venv", "Scripts", "hermes.exe"],
            ));
        }
        v.push(join_parts(&home, &[".local", "bin", "hermes.exe"]));
        v.push(join_parts(&home, &[".local", "bin", "hermes.cmd"]));
        v
    } else {
        vec![join_parts(&home, &[".local", "bin", "hermes"])]
    };
    candidates.extend(npm_bin_candidates("hermes"));
    Ok(first_existing("ND_DSH_HERMES_BINARY", candidates))
}

/// Port of `minimaxBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:110`).
pub fn minimax_bin_path() -> Result<Option<String>, String> {
    Ok(first_existing(
        "ND_DSH_MINIMAX_BINARY",
        npm_bin_candidates("mmx"),
    ))
}

/// Port of `traeBinPath` (`src/main/engines/agent-cli/extra-cli-paths.ts:113`).
pub fn trae_bin_path() -> Result<Option<String>, String> {
    let home = home_dir();
    let local_app_data = env_opt("LOCALAPPDATA").unwrap_or_default();
    let mut candidates = if cfg!(windows) {
        let mut v = Vec::new();
        if !local_app_data.is_empty() {
            v.push(join_parts(
                &local_app_data,
                &["Programs", "Trae", "bin", "trae.cmd"],
            ));
        }
        v.push(join_parts(
            &home,
            &["AppData", "Local", "Programs", "Trae", "bin", "trae.cmd"],
        ));
        v.push(join_parts(&home, &[".local", "bin", "trae.cmd"]));
        v.push(join_parts(&home, &[".local", "bin", "trae.exe"]));
        v
    } else {
        vec![
            "/Applications/Trae.app/Contents/Resources/app/bin/trae".to_string(),
            join_parts(&home, &[".local", "bin", "trae"]),
            "/usr/local/bin/trae".to_string(),
        ]
    };
    candidates.extend(npm_bin_candidates("trae"));
    Ok(first_existing("ND_DSH_TRAE_BINARY", candidates))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_trims_and_truncates_utf16() {
        assert_eq!(summarize(json!("  hello  ")).unwrap(), "hello");
        assert_eq!(summarize(json!(null)).unwrap(), "null");
        assert_eq!(summarize(json!({ "$undefined": true })).unwrap(), "null");
        let long = "a".repeat(4500);
        let out = summarize(Value::String(long)).unwrap();
        assert_eq!(out.encode_utf16().count(), 4000);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn opencode_model_list_orders_free_first_and_dedups() {
        let stdout = "openai/gpt-4o\ngoogle/gemini-flash-free\nanthropic/claude-3-5\nopenai/gpt-4o\nbad line\nno-slash\n  xai/grok-FREE \r\n";
        let models = parse_opencode_model_list(stdout.to_string()).unwrap();
        assert_eq!(
            models,
            vec![
                json!({ "id": "google/gemini-flash-free" }),
                json!({ "id": "xai/grok-FREE" }),
                json!({ "id": "openai/gpt-4o" }),
                json!({ "id": "anthropic/claude-3-5" }),
            ]
        );
    }

    #[test]
    fn bin_paths_do_not_panic() {
        let _ = opencode_bin_path().unwrap();
        let _ = goose_bin_path().unwrap();
        let _ = jcode_bin_path().unwrap();
        let _ = hermes_bin_path().unwrap();
        let _ = minimax_bin_path().unwrap();
        let _ = trae_bin_path().unwrap();
    }
}
