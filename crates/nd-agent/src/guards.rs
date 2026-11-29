use anyhow::{Result, bail};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub const RUNAWAY_WARN_THRESHOLD: usize = 3;
pub const RUNAWAY_STOP_THRESHOLD: usize = 6;

pub const REMOTE_STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(300);
pub const LOCAL_STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(900);
pub const REMOTE_STREAM_MAX_LIFETIME: Duration = Duration::from_secs(3600);

const REPETITION_WINDOW_CHARS: usize = 16_384;
const REPETITION_MIN_SPAN_CHARS: usize = 4_000;
const REPETITION_MIN_REPEATS: usize = 6;
const REPETITION_CHECK_STEP_BYTES: usize = 1_024;
const FINGERPRINT_MAX_CHARS: usize = 4_096;
const ERROR_LINE_MAX_CHARS: usize = 80;
const PRUNE_MIN_PAYLOAD_BYTES: usize = 4_096;
const OMITTED_TOOL_PAYLOAD_PLACEHOLDER: &str =
    "[ND omitted oversized historical tool payload to fit provider request limit]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunawayVerdict {
    Continue,
    Remind(String),
    Stop(String),
}

#[derive(Default)]
struct Streak {
    key: String,
    count: usize,
}

impl Streak {
    fn bump(&mut self, key: String) -> usize {
        if key.is_empty() {
            self.reset();
            return 0;
        }
        if self.key == key {
            self.count += 1;
        } else {
            self.key = key;
            self.count = 1;
        }
        self.count
    }

    fn reset(&mut self) {
        self.key.clear();
        self.count = 0;
    }
}

#[derive(Default)]
pub struct RunawayGuard {
    action_streak: Streak,
    error_streak: Streak,
    progress_streak: Streak,
}

impl RunawayGuard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(
        &mut self,
        tool_name: &str,
        args: &Value,
        output: &str,
        is_error: bool,
    ) -> RunawayVerdict {
        let output_fp = truncate_chars(output, FINGERPRINT_MAX_CHARS);
        let action_key = format!(
            "{tool_name}\0{}\0{output_fp}",
            canonical_sorted_json(args, FINGERPRINT_MAX_CHARS)
        );
        let action_count = self.action_streak.bump(action_key);

        let error_count = if is_error {
            let err_fp = error_family(output);
            self.error_streak.bump(format!("{tool_name}\0{err_fp}"))
        } else {
            self.error_streak.reset();
            0
        };

        let progress_count = if !is_error && is_inspection_tool(tool_name, args) {
            self.progress_streak
                .bump(format!("{tool_name}\0{output_fp}"))
        } else {
            self.progress_streak.reset();
            0
        };

        let candidates = [
            (action_count, "exact_action_repeat"),
            (error_count, "same_error_family"),
            (progress_count, "unchanged_progress_repeat"),
        ];

        if let Some((count, signal)) = candidates
            .iter()
            .filter(|(count, _)| *count >= RUNAWAY_STOP_THRESHOLD)
            .max_by_key(|(count, _)| *count)
        {
            return RunawayVerdict::Stop(runaway_stop_text(signal, *count));
        }

        if let Some((_, signal)) = candidates
            .iter()
            .find(|(count, _)| *count == RUNAWAY_WARN_THRESHOLD)
        {
            return RunawayVerdict::Remind(runaway_reminder_text(signal));
        }

        RunawayVerdict::Continue
    }
}

fn is_inspection_tool(tool_name: &str, args: &Value) -> bool {
    match tool_name {
        "nd_workspace_read" | "nd_workspace_list" | "nd_browser_call" => true,
        "nd_git" => args["operation"].as_str() != Some("add"),
        _ => false,
    }
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    input.chars().take(max_chars).collect()
}

fn error_family(output: &str) -> String {
    let line = output.trim().lines().next().unwrap_or("").trim();
    if line.is_empty() {
        "error".to_owned()
    } else {
        truncate_chars(line, ERROR_LINE_MAX_CHARS)
    }
}

fn canonical_sorted_json(value: &Value, max_chars: usize) -> String {
    fn sort_value(value: &Value) -> Value {
        match value {
            Value::Object(map) => {
                let mut sorted = BTreeMap::new();
                for (key, nested) in map {
                    sorted.insert(key.clone(), sort_value(nested));
                }
                let mut out = serde_json::Map::new();
                for (key, nested) in sorted {
                    out.insert(key, nested);
                }
                Value::Object(out)
            }
            Value::Array(items) => Value::Array(items.iter().map(sort_value).collect()),
            _ => value.clone(),
        }
    }

    let serialized = serde_json::to_string(&sort_value(value)).unwrap_or_default();
    truncate_chars(&serialized, max_chars)
}

fn runaway_reminder_text(signal: &str) -> String {
    let guidance = match signal {
        "same_error_family" => format!(
            "[runaway guard] The same error family has occurred {RUNAWAY_WARN_THRESHOLD} times. \
             Do not retry the identical failing action. Inspect the error, change the approach, or stop."
        ),
        "unchanged_progress_repeat" => format!(
            "[runaway guard] {RUNAWAY_WARN_THRESHOLD} consecutive inspection calls produced no new information. \
             Stop repeating the same read/check; inspect what you already have and change approach."
        ),
        _ => format!(
            "[runaway guard] The same tool call has repeated {RUNAWAY_WARN_THRESHOLD} times with identical arguments and output. \
             Do not repeat it unchanged. Inspect the results already returned and take a different next step."
        ),
    };
    format!(
        "<system-reminder>\n{guidance}\n\
         This reminder applies only to the current Turn. Do not save or generalize it into Memory, Skills, or persistent instructions.\n\
         </system-reminder>"
    )
}

fn runaway_stop_text(signal: &str, count: usize) -> String {
    let reason = match signal {
        "same_error_family" => "tool calls failed with the same error",
        "unchanged_progress_repeat" => "inspection calls produced no observable progress",
        _ => "tool calls repeated unchanged",
    };
    format!(
        "[runaway guard] Stopped this turn after {count} consecutive {reason}. \
         Do not resume the identical loop; summarize what was tried and propose a different approach."
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepetitionCycle {
    pub period: usize,
    pub span: usize,
}

pub fn is_local_base_url(base_url: &str) -> bool {
    let trimmed = base_url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let authority = without_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, right)| right)
        .unwrap_or(authority);
    let host = if let Some(rest) = host_port.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    let lower = host.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "localhost" | "127.0.0.1" | "0.0.0.0" | "::1"
    ) || lower.ends_with(".localhost")
}

/// Detect a degenerate repeating suffix in Unicode scalar values using KMP's
/// prefix function over a bounded reversed tail window.
pub fn find_repetition_cycle(text: &str) -> Option<RepetitionCycle> {
    let reversed: Vec<char> = text.chars().rev().take(REPETITION_WINDOW_CHARS).collect();
    let n = reversed.len();
    if n < REPETITION_MIN_SPAN_CHARS {
        return None;
    }

    let mut pi = vec![0usize; n];
    for i in 1..n {
        let mut k = pi[i - 1];
        while k > 0 && reversed[i] != reversed[k] {
            k = pi[k - 1];
        }
        if reversed[i] == reversed[k] {
            k += 1;
        }
        pi[i] = k;
    }

    for m in (REPETITION_MIN_SPAN_CHARS..=n).rev() {
        let period = m - pi[m - 1];
        if period > 0 && m >= period * REPETITION_MIN_REPEATS {
            return Some(RepetitionCycle { period, span: m });
        }
    }
    None
}

pub struct StreamGuard {
    started_at: Instant,
    last_activity_at: Instant,
    idle_timeout: Duration,
    max_lifetime: Option<Duration>,
    last_rep_checked_bytes: usize,
}

impl StreamGuard {
    pub fn for_base_url(base_url: &str) -> Self {
        if is_local_base_url(base_url) {
            Self::with_limits(LOCAL_STREAM_IDLE_TIMEOUT, None)
        } else {
            Self::with_limits(REMOTE_STREAM_IDLE_TIMEOUT, Some(REMOTE_STREAM_MAX_LIFETIME))
        }
    }

    pub fn with_limits(idle_timeout: Duration, max_lifetime: Option<Duration>) -> Self {
        let now = Instant::now();
        Self {
            started_at: now,
            last_activity_at: now,
            idle_timeout,
            max_lifetime,
            last_rep_checked_bytes: 0,
        }
    }

    pub fn on_activity(&mut self) {
        self.last_activity_at = Instant::now();
    }

    pub fn check_timeouts(&self) -> Result<()> {
        if self.last_activity_at.elapsed() >= self.idle_timeout {
            bail!(
                "model_stream_idle_timeout: model stream produced no data for {}s",
                self.idle_timeout.as_secs()
            );
        }
        if let Some(max_lifetime) = self.max_lifetime
            && self.started_at.elapsed() >= max_lifetime
        {
            bail!(
                "model_stream_max_lifetime: model stream exceeded {}s maximum lifetime",
                max_lifetime.as_secs()
            );
        }
        Ok(())
    }

    pub fn check_repetition(&mut self, text: &str) -> Result<()> {
        if text.len().saturating_sub(self.last_rep_checked_bytes) < REPETITION_CHECK_STEP_BYTES {
            return Ok(());
        }
        self.last_rep_checked_bytes = text.len();
        if let Some(cycle) = find_repetition_cycle(text) {
            bail!(
                "model_stream_repetition: model stream entered a repeating loop (period {} chars over {} chars)",
                cycle.period,
                cycle.span
            );
        }
        Ok(())
    }
}

pub fn default_max_request_bytes(format: &str) -> Option<usize> {
    match format {
        "anthropic-messages" => Some(32 * 1024 * 1024),
        "google-generative-ai" => Some(20 * 1024 * 1024),
        "openai-completions" | "openai-responses" | "deepseek" => Some(64 * 1024 * 1024),
        _ => None,
    }
}

/// Measure serialized UTF-8 payload size and, when over the provider's budget,
/// prune oversized historical tool outputs (preserving the newest 2 items).
pub fn enforce_request_budget(
    format: &str,
    override_limit: Option<usize>,
    body: &mut Value,
) -> Result<usize> {
    let bytes = serde_json::to_vec(body)?.len();
    let Some(limit) = override_limit.or_else(|| default_max_request_bytes(format)) else {
        return Ok(bytes);
    };
    if limit == 0 {
        bail!("invalid max_request_bytes: expected a positive byte limit");
    }
    if bytes <= limit {
        return Ok(bytes);
    }

    let field = if format == "openai-responses" {
        "input"
    } else {
        "messages"
    };
    let prune_end = body
        .get(field)
        .and_then(Value::as_array)
        .map(|entries| entries.len().saturating_sub(2))
        .unwrap_or(0);
    for idx in 0..prune_end {
        let modified = body
            .get_mut(field)
            .and_then(Value::as_array_mut)
            .and_then(|entries| entries.get_mut(idx))
            .is_some_and(prune_historical_tool_entry);
        if modified {
            let current_bytes = serde_json::to_vec(body)?.len();
            if current_bytes <= limit {
                return Ok(current_bytes);
            }
        }
    }

    let final_bytes = serde_json::to_vec(body)?.len();
    if final_bytes > limit {
        bail!(
            "request_too_large: model request is {final_bytes} UTF-8 bytes; limit is {limit} bytes. \
             Compact the context or reduce the current input before retrying."
        );
    }
    Ok(final_bytes)
}

fn prune_historical_tool_entry(entry: &mut Value) -> bool {
    let Some(obj) = entry.as_object_mut() else {
        return false;
    };

    if obj.get("role").and_then(Value::as_str) == Some("tool")
        && let Some(content) = obj.get_mut("content")
        && let Some(text) = content.as_str()
        && text.len() > PRUNE_MIN_PAYLOAD_BYTES
    {
        *content = Value::String(OMITTED_TOOL_PAYLOAD_PLACEHOLDER.to_owned());
        return true;
    }

    if obj.get("type").and_then(Value::as_str) == Some("function_call_output")
        && let Some(output) = obj.get_mut("output")
        && let Some(text) = output.as_str()
        && text.len() > PRUNE_MIN_PAYLOAD_BYTES
    {
        *output = Value::String(OMITTED_TOOL_PAYLOAD_PLACEHOLDER.to_owned());
        return true;
    }

    if obj.get("role").and_then(Value::as_str) == Some("user")
        && let Some(blocks) = obj.get_mut("content").and_then(Value::as_array_mut)
    {
        let mut modified = false;
        for block in blocks {
            if let Some(block_obj) = block.as_object_mut()
                && block_obj.get("type").and_then(Value::as_str) == Some("tool_result")
                && let Some(content) = block_obj.get_mut("content")
                && let Some(text) = content.as_str()
                && text.len() > PRUNE_MIN_PAYLOAD_BYTES
            {
                *content = Value::String(OMITTED_TOOL_PAYLOAD_PLACEHOLDER.to_owned());
                modified = true;
            }
        }
        return modified;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn runaway_guard_reminds_at_3_and_stops_at_6_for_identical_repeats() {
        let mut guard = RunawayGuard::new();
        let args = json!({ "b": 2, "a": 1 });
        let reordered_args = json!({ "a": 1, "b": 2 });

        assert_eq!(
            guard.observe("nd_workspace_read", &args, "same", false),
            RunawayVerdict::Continue
        );
        assert_eq!(
            guard.observe("nd_workspace_read", &reordered_args, "same", false),
            RunawayVerdict::Continue
        );
        match guard.observe("nd_workspace_read", &args, "same", false) {
            RunawayVerdict::Remind(text) => assert!(text.contains("<system-reminder>")),
            other => panic!("expected reminder at 3, got {other:?}"),
        }
        assert_eq!(
            guard.observe("nd_workspace_read", &args, "same", false),
            RunawayVerdict::Continue
        );
        assert_eq!(
            guard.observe("nd_workspace_read", &args, "same", false),
            RunawayVerdict::Continue
        );
        match guard.observe("nd_workspace_read", &args, "same", false) {
            RunawayVerdict::Stop(text) => assert!(text.contains("Stopped this turn")),
            other => panic!("expected stop at 6, got {other:?}"),
        }
    }

    #[test]
    fn runaway_guard_allows_polling_when_output_changes() {
        let mut guard = RunawayGuard::new();
        let args = json!({ "operation": "status" });
        for step in 0..10 {
            let output = format!("step-{step}");
            assert_eq!(
                guard.observe("nd_git", &args, &output, false),
                RunawayVerdict::Continue
            );
        }
    }

    #[test]
    fn runaway_guard_catches_repeated_error_family_even_when_args_vary() {
        let mut guard = RunawayGuard::new();
        for i in 0..2 {
            assert_eq!(
                guard.observe(
                    "nd_workspace_write",
                    &json!({ "path": format!("f{i}.txt") }),
                    "permission denied: read-only\ndetail",
                    true
                ),
                RunawayVerdict::Continue
            );
        }
        assert!(matches!(
            guard.observe(
                "nd_workspace_write",
                &json!({ "path": "f2.txt" }),
                "permission denied: read-only\ndifferent detail",
                true
            ),
            RunawayVerdict::Remind(_)
        ));
    }

    #[test]
    fn kmp_repetition_detector_handles_unicode_without_byte_splitting() {
        let normal = "សួស្តី ".repeat(300) + "បន្ទាត់បញ្ចប់";
        assert_eq!(find_repetition_cycle(&normal), None);

        let unit = "កខគឃង-loop-";
        let repeated = format!("prefix text\n{}", unit.repeat(400));
        let cycle = find_repetition_cycle(&repeated).expect("expected unicode repetition cycle");
        assert!(cycle.period > 0);
        assert!(cycle.span >= REPETITION_MIN_SPAN_CHARS);
    }

    #[test]
    fn identifies_local_vs_remote_base_urls() {
        assert!(is_local_base_url("http://localhost:11434/v1"));
        assert!(is_local_base_url("http://127.0.0.1:8080"));
        assert!(is_local_base_url("http://[::1]:8000/v1"));
        assert!(is_local_base_url("http://ollama.localhost:11434"));
        assert!(!is_local_base_url("https://api.deepseek.com/v1"));
        assert!(!is_local_base_url("https://api.openai.com/v1"));
    }

    #[test]
    fn request_budget_prunes_old_tool_outputs_before_failing_and_protects_latest_two() {
        let huge = "x".repeat(12_000);
        let mut body = json!({
            "model": "test",
            "messages": [
                { "role": "user", "content": "start" },
                { "role": "tool", "tool_call_id": "t1", "content": huge },
                { "role": "user", "content": "latest user" },
                { "role": "tool", "tool_call_id": "t2", "content": "recent small" }
            ]
        });

        let final_bytes = enforce_request_budget("openai-completions", Some(2_000), &mut body)
            .expect("pruning historical tool payload should fit budget");
        assert!(final_bytes <= 2_000);
        assert_eq!(
            body["messages"][1]["content"],
            OMITTED_TOOL_PAYLOAD_PLACEHOLDER
        );
        assert_eq!(body["messages"][2]["content"], "latest user");

        // If even the latest protected entry exceeds the budget, fail fast.
        let mut unprunable = json!({
            "model": "test",
            "messages": [
                { "role": "user", "content": "x".repeat(5_000) }
            ]
        });
        let err = enforce_request_budget("openai-completions", Some(1_000), &mut unprunable)
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("request_too_large:"));
    }
}
