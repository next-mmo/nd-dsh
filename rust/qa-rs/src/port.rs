//! The Rust port of `src/main/qa/`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

const KNOWN_SCRIPTS: &[(&str, &str, &str)] = &[
    (
        "test",
        "Tests",
        "Runs this project's automated tests and reports what passes or fails.",
    ),
    (
        "lint",
        "Lint",
        "Scans the code for style issues and common mistakes.",
    ),
    (
        "typecheck",
        "Type check",
        "Checks the code for type errors before runtime does.",
    ),
    (
        "type-check",
        "Type check",
        "Checks the code for type errors before runtime does.",
    ),
    (
        "build",
        "Build",
        "Compiles the project end to end, so broken code is caught before shipping.",
    ),
];

fn package_manager(root: &Path) -> &'static str {
    if root.join("pnpm-lock.yaml").exists() {
        "pnpm"
    } else if root.join("yarn.lock").exists() {
        "yarn"
    } else if root.join("bun.lockb").exists() || root.join("bun.lock").exists() {
        "bun"
    } else {
        "npm"
    }
}

/// Port of `detectProjectChecks` (`src/main/qa/project-checks.ts:34`).
pub fn detect_project_checks(root: String) -> Result<Vec<serde_json::Value>, String> {
    let root_path = Path::new(&root);
    let Ok(raw_text) = fs::read_to_string(root_path.join("package.json")) else {
        return Ok(Vec::new());
    };
    let Ok(parsed) = serde_json::from_str::<Value>(&raw_text) else {
        return Ok(Vec::new());
    };
    let scripts: Map<String, Value> = match parsed {
        Value::Null => return Ok(Vec::new()),
        Value::Object(mut obj) => match obj.remove("scripts") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(m)) => m,
            Some(Value::Array(_)) => Map::new(),
            Some(_) => {
                return Err("Cannot use 'in' operator to search for 'test' in primitive".into());
            }
        },
        _ => Map::new(),
    };

    let mut seen = HashSet::new();
    let mut checks = Vec::new();
    let file = package_manager(root_path);
    for &(name, label, description) in KNOWN_SCRIPTS {
        let Some(Value::String(cmd)) = scripts.get(name) else {
            continue;
        };
        if cmd.is_empty() || !seen.insert(label) {
            continue;
        }
        checks.push(json!({
            "id": format!("script:{name}"),
            "label": label,
            "description": description,
            "displayCommand": format!("{file} run {name}"),
            "file": file,
            "args": ["run", name],
        }));
    }
    Ok(checks)
}

#[cfg(test)]
mod tests {
    use super::detect_project_checks;
    use std::fs;

    #[test]
    fn detects_lockfile_manager_and_deduplicates_typecheck() {
        let dir = std::env::temp_dir().join(format!("nd-qa-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("package.json"),
            r#"{"scripts":{"test":"","lint":"eslint","typecheck":"tsc","type-check":"tsc2","build":"vite"}}"#,
        )
        .unwrap();
        fs::write(dir.join("pnpm-lock.yaml"), "").unwrap();

        let checks = detect_project_checks(dir.to_string_lossy().into_owned()).unwrap();
        let ids: Vec<&str> = checks.iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, vec!["script:lint", "script:typecheck", "script:build"]);
        assert_eq!(checks[0]["file"], "pnpm");
        assert_eq!(checks[0]["displayCommand"], "pnpm run lint");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn returns_empty_when_missing_or_invalid_json() {
        let missing = std::env::temp_dir().join("nd-qa-nonexistent-dir-xyz");
        assert!(
            detect_project_checks(missing.to_string_lossy().into_owned())
                .unwrap()
                .is_empty()
        );
    }
}
