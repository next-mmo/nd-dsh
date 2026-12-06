//! The Rust port of `src/main/perf/`.

#![forbid(unsafe_code)]

use serde_json::Value;

const REQUIRED_TEXT_KEYS: [&str; 7] = [
    "company",
    "mission",
    "project",
    "objective",
    "taskTitle",
    "taskDescription",
    "testCommand",
];

const EXPECTED_INT_KEYS: [&str; 3] = ["modelRoundTrips", "toolCalls", "escalations"];

fn is_js_integer(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|n| n.is_finite() && n.fract() == 0.0)
}

fn is_js_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

fn require_non_empty_string(obj: &serde_json::Map<String, Value>, key: &str) -> Result<(), String> {
    match obj.get(key) {
        None | Some(Value::Null) => Err(format!("Agent-task benchmark scenario is missing {key}.")),
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(()),
        Some(Value::String(_)) => Err(format!("Agent-task benchmark scenario is missing {key}.")),
        Some(_) => Err(format!("TypeError: scenario.{key}.trim is not a function")),
    }
}

/// Port of `agentTaskBenchmarkScenarioFromEnv` (`src/main/perf/agent-task-benchmark.ts:92`).
pub fn agent_task_benchmark_scenario_from_env(
    value: Option<String>,
) -> Result<serde_json::Value, String> {
    let raw = value.as_deref().map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Err("Agent-task benchmark requires ND_DSH_AGENT_TASK_BENCH_SCENARIO.".to_string());
    }
    let parsed: Value = serde_json::from_str(raw)
        .map_err(|err| format!("Agent-task benchmark scenario is not valid JSON: {err}"))?;

    let scenario = match &parsed {
        Value::Object(map) => map,
        _ => return Err("Agent-task benchmark scenario needs a name.".to_string()),
    };

    match scenario.get("name") {
        None | Some(Value::Null) => {
            return Err("Agent-task benchmark scenario needs a name.".to_string());
        }
        Some(Value::String(s)) if !s.trim().is_empty() => {}
        Some(Value::String(_)) => {
            return Err("Agent-task benchmark scenario needs a name.".to_string());
        }
        Some(_) => return Err("TypeError: scenario.name.trim is not a function".to_string()),
    }

    let tasks_val = scenario.get("tasks");
    if !is_js_integer(tasks_val) || tasks_val.and_then(Value::as_f64).unwrap_or(0.0) < 1.0 {
        return Err("Agent-task benchmark scenario needs at least one task.".to_string());
    }
    let tasks = tasks_val.and_then(Value::as_f64).unwrap_or(0.0);

    for key in REQUIRED_TEXT_KEYS {
        require_non_empty_string(scenario, key)?;
    }

    let valid_criteria = matches!(
        scenario.get("acceptanceCriteria"),
        Some(Value::Array(items)) if !items.is_empty()
    );
    if !valid_criteria {
        return Err("Agent-task benchmark scenario needs acceptance criteria.".to_string());
    }

    let expected = scenario.get("expected");
    if !matches!(expected, Some(Value::Object(_) | Value::Array(_))) {
        return Err("Agent-task benchmark scenario needs an expected document.".to_string());
    }
    if let Some(Value::Object(expected_map)) = expected {
        for key in EXPECTED_INT_KEYS {
            if let Some(val) = expected_map.get(key)
                && !is_js_integer(Some(val))
            {
                return Err(format!(
                    "Agent-task benchmark expectation {key} must be an integer."
                ));
            }
        }
    }

    let parallel = is_js_truthy(scenario.get("parallel"));
    if parallel && tasks < 2.0 {
        return Err(
            "Agent-task benchmark scenario needs at least two tasks to measure parallel dispatch."
                .to_string(),
        );
    }
    if parallel && scenario.contains_key("cancelAfterRoundTrips") {
        return Err(
            "Agent-task benchmark scenario cannot combine parallel dispatch with cancelAfterRoundTrips."
                .to_string(),
        );
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_valid_scenario() {
        let raw = json!({
            "name": "s1",
            "tasks": 2,
            "parallel": true,
            "company": "Acme",
            "mission": "Ship",
            "project": "Core",
            "objective": "Verify",
            "taskTitle": "Fix",
            "taskDescription": "Details",
            "testCommand": "pnpm test",
            "acceptanceCriteria": ["passes"],
            "expected": { "modelRoundTrips": 1, "toolCalls": 2, "escalations": 0 }
        })
        .to_string();
        let parsed = agent_task_benchmark_scenario_from_env(Some(raw))
            .unwrap_or_else(|e| panic!("unexpected err: {e}"));
        assert_eq!(parsed["name"], json!("s1"));
        assert_eq!(parsed["tasks"], json!(2));
    }

    #[test]
    fn rejects_missing_invalid_or_conflicting_fields() {
        assert!(agent_task_benchmark_scenario_from_env(None).is_err());
        assert!(agent_task_benchmark_scenario_from_env(Some("  ".into())).is_err());
        assert!(agent_task_benchmark_scenario_from_env(Some("{bad".into())).is_err());
        assert!(agent_task_benchmark_scenario_from_env(Some("{}".into())).is_err());
        assert!(
            agent_task_benchmark_scenario_from_env(Some(
                json!({
                    "name": "s1",
                    "tasks": 1,
                    "parallel": true,
                    "company": "c",
                    "mission": "m",
                    "project": "p",
                    "objective": "o",
                    "taskTitle": "t",
                    "taskDescription": "d",
                    "testCommand": "cmd",
                    "acceptanceCriteria": ["ok"],
                    "expected": {}
                })
                .to_string()
            ))
            .is_err()
        );
    }
}
