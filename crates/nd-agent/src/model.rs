use crate::guards::{StreamGuard, enforce_request_budget};
use crate::session::{Message, ToolCall};
use anyhow::{Context, Result, bail};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
static CLIENT: OnceLock<Client> = OnceLock::new();

fn shared_runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("create shared ND model runtime")
    })
}

fn shared_client() -> &'static Client {
    CLIENT.get_or_init(|| {
        // Do not set a client-wide total `.timeout(...)` here: in `reqwest`,
        // `.timeout()` caps total request + body-stream duration, which would
        // abort actively streaming turns and make `StreamGuard`'s idle and
        // max-lifetime limits unreachable. `complete_async()` enforces both
        // connect-to-first-byte and streaming timeouts via `StreamGuard`.
        Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(10)
            .build()
            .expect("create shared ND model client")
    })
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRoute {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub api_key: String,
    pub format: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub max_request_bytes: Option<usize>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelTurn {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

pub const MAX_TOOL_ROUNDS: usize = 24;
pub const MAX_TOOL_RESULT_CHARS: usize = 16_384;

const TOOLS: &[(&str, &str, &str)] = &[
    (
        "nd_workspace_read",
        "Read a UTF-8 file in the session workspace",
        r#"{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}"#,
    ),
    (
        "nd_workspace_list",
        "List a directory in the session workspace",
        r#"{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}"#,
    ),
    (
        "nd_browser_call",
        "Use ND's visible browser through its governed browser platform",
        r#"{"type":"object","properties":{"method":{"type":"string"},"params":{"type":"object"}},"required":["method","params"]}"#,
    ),
    (
        "nd_workspace_write",
        "Atomically create or replace a UTF-8 file in an existing workspace directory",
        r#"{"type":"object","properties":{"path":{"type":"string"},"data":{"type":"string"}},"required":["path","data"]}"#,
    ),
    (
        "nd_git",
        "Run one governed Git operation in the session workspace",
        r#"{"type":"object","properties":{"operation":{"type":"string","enum":["status","diff","log","add"]},"path":{"type":"string"},"paths":{"type":"array","items":{"type":"string"},"maxItems":64},"limit":{"type":"integer","minimum":1,"maximum":100}},"required":["operation"]}"#,
    ),
    (
        "nd_extension_call",
        "Invoke an installed ND extension native-host command or view through ND's policy and grant broker",
        r#"{"type":"object","properties":{"extensionId":{"type":"string"},"contributionId":{"type":"string"},"input":{"type":"object"}},"required":["extensionId","contributionId"]}"#,
    ),
];

pub fn tool_names() -> Vec<&'static str> {
    TOOLS.iter().map(|tool| tool.0).collect()
}

fn tool_specs_openai() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|(name, description, schema)| {
            json!({
                "type": "function", "function": { "name": name, "description": description,
                    "parameters": serde_json::from_str::<Value>(schema).unwrap_or(json!({})) }
            })
        })
        .collect()
}

fn tool_specs_responses() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|(name, description, schema)| {
            json!({
                "type": "function", "name": name, "description": description,
                "parameters": serde_json::from_str::<Value>(schema).unwrap_or(json!({}))
            })
        })
        .collect()
}

fn tool_specs_anthropic() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|(name, description, schema)| {
            json!({
                "name": name, "description": description,
                "input_schema": serde_json::from_str::<Value>(schema).unwrap_or(json!({}))
            })
        })
        .collect()
}

pub fn request_body(route: &ModelRoute, messages: &[Message]) -> Result<Value> {
    match route.format.as_str() {
        "openai-completions" | "deepseek" => Ok(json!({
            "model": route.model, "messages": openai_messages(messages),
            "tools": tool_specs_openai(), "stream": true,
        })),
        "openai-responses" => Ok(json!({
            "model": route.model, "input": responses_input(messages),
            "tools": tool_specs_responses(), "stream": true,
        })),
        "anthropic-messages" => {
            let system = messages
                .iter()
                .filter(|message| message.role == "system")
                .map(|message| message.content.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            Ok(json!({ "model": route.model, "system": system,
                "messages": anthropic_messages(messages), "tools": tool_specs_anthropic(),
                "max_tokens": 8192, "stream": true }))
        }
        _ => bail!("unsupported ND agent provider format: {}", route.format),
    }
}

fn openai_messages(messages: &[Message]) -> Vec<Value> {
    messages.iter().map(|message| {
        if message.role == "tool" {
            json!({ "role": "tool", "tool_call_id": message.tool_call_id, "content": message.content })
        } else if !message.tool_calls.is_empty() {
            let calls: Vec<Value> = message.tool_calls.iter().map(|call| json!({
                "id": call.id, "type": "function", "function": { "name": call.name,
                    "arguments": call.arguments.to_string() }
            })).collect();
            json!({ "role": "assistant", "content": message.content, "tool_calls": calls })
        } else {
            json!({ "role": message.role, "content": message.content })
        }
    }).collect()
}

fn responses_input(messages: &[Message]) -> Vec<Value> {
    let mut result = Vec::new();
    for message in messages {
        if message.role == "tool" {
            result.push(
                json!({ "type": "function_call_output", "call_id": message.tool_call_id,
                "output": message.content }),
            );
        } else {
            if !message.content.is_empty() {
                result.push(json!({ "role": message.role, "content": message.content }));
            }
            for call in &message.tool_calls {
                result.push(json!({ "type": "function_call", "call_id": call.id,
                    "name": call.name, "arguments": call.arguments.to_string() }));
            }
        }
    }
    result
}

fn anthropic_messages(messages: &[Message]) -> Vec<Value> {
    let mut result = Vec::new();
    for message in messages {
        if message.role == "system" {
            continue;
        }
        if message.role == "tool" {
            result.push(json!({ "role": "user", "content": [{ "type": "tool_result",
                "tool_use_id": message.tool_call_id, "content": message.content }] }));
        } else if !message.tool_calls.is_empty() {
            let mut content = Vec::new();
            if !message.content.is_empty() {
                content.push(json!({ "type": "text", "text": message.content }));
            }
            for call in &message.tool_calls {
                content.push(json!({ "type": "tool_use", "id": call.id,
                    "name": call.name, "input": call.arguments }));
            }
            result.push(json!({ "role": "assistant", "content": content }));
        } else {
            result.push(json!({ "role": message.role, "content": message.content }));
        }
    }
    result
}

fn endpoint(route: &ModelRoute) -> Result<String> {
    let base = route.base_url.trim_end_matches('/');
    if !(base.starts_with("https://") || base.starts_with("http://")) {
        bail!("provider base URL must be HTTP or HTTPS");
    }
    let suffix = match route.format.as_str() {
        "openai-completions" | "deepseek" => "/chat/completions",
        "openai-responses" => "/responses",
        "anthropic-messages" => "/v1/messages",
        _ => bail!("unsupported provider format"),
    };
    if base.ends_with(suffix) {
        return Ok(base.to_owned());
    }
    if route.format == "anthropic-messages" {
        return Ok(if base.ends_with("/v1") {
            format!("{base}/messages")
        } else {
            format!("{base}{suffix}")
        });
    }
    let prefix = if base.ends_with("/v1") { "" } else { "/v1" };
    Ok(format!("{base}{prefix}{suffix}"))
}

/// A model request is retried only before any streamed output has been emitted.
/// Cancellation is observed while connecting and while streaming response bytes:
/// dropping the in-flight future closes the provider request instead of waiting for
/// the provider's overall timeout.
pub fn complete(
    route: &ModelRoute,
    messages: &[Message],
    cancel: Arc<AtomicBool>,
    mut on_text: impl FnMut(&str),
) -> Result<ModelTurn> {
    shared_runtime().block_on(complete_async(route, messages, &cancel, &mut on_text, None))
}

#[cfg(test)]
fn complete_with_guard_limits(
    route: &ModelRoute,
    messages: &[Message],
    cancel: Arc<AtomicBool>,
    idle_timeout: Duration,
    max_lifetime: Option<Duration>,
    mut on_text: impl FnMut(&str),
) -> Result<ModelTurn> {
    shared_runtime().block_on(complete_async(
        route,
        messages,
        &cancel,
        &mut on_text,
        Some((idle_timeout, max_lifetime)),
    ))
}

async fn complete_async(
    route: &ModelRoute,
    messages: &[Message],
    cancel: &AtomicBool,
    on_text: &mut impl FnMut(&str),
    guard_limits: Option<(Duration, Option<Duration>)>,
) -> Result<ModelTurn> {
    if cancel.load(Ordering::SeqCst) {
        bail!("ND agent turn canceled");
    }
    let client = shared_client();
    let url = endpoint(route)?;
    let mut body = request_body(route, messages)?;
    enforce_request_budget(&route.format, route.max_request_bytes, &mut body)?;
    let mut last_error = None;

    for attempt in 0..3 {
        if cancel.load(Ordering::SeqCst) {
            bail!("ND agent turn canceled");
        }
        let mut stream_guard = match guard_limits {
            Some((idle, max_lifetime)) => StreamGuard::with_limits(idle, max_lifetime),
            None => StreamGuard::for_base_url(&route.base_url),
        };
        let mut request = client.post(&url).json(&body);
        if !route.api_key.is_empty() {
            if route.format == "anthropic-messages" {
                request = request
                    .header("x-api-key", &route.api_key)
                    .header("anthropic-version", "2023-06-01");
            } else {
                request = request.bearer_auth(&route.api_key);
            }
        }
        for (name, value) in &route.headers {
            request = request.header(name.as_str(), value.as_str());
        }

        let response = {
            let send = request.send();
            tokio::pin!(send);
            loop {
                tokio::select! {
                    result = &mut send => break Ok(result),
                    _ = tokio::time::sleep(Duration::from_millis(50)) => {
                        if cancel.load(Ordering::SeqCst) {
                            bail!("ND agent turn canceled");
                        }
                        if let Err(error) = stream_guard.check_timeouts() {
                            break Err(error);
                        }
                    }
                }
            }
        };

        let response = match response {
            Ok(inner) => inner,
            Err(error) => {
                if attempt < 2 && error.to_string().starts_with("model_stream_idle_timeout:") {
                    last_error = Some(error.to_string());
                    // Fall through to retry backoff.
                    let backoff = tokio::time::sleep(Duration::from_millis(250 * (1 << attempt)));
                    tokio::pin!(backoff);
                    loop {
                        tokio::select! {
                            _ = &mut backoff => break,
                            _ = tokio::time::sleep(Duration::from_millis(50)) => {
                                if cancel.load(Ordering::SeqCst) {
                                    bail!("ND agent turn canceled");
                                }
                            }
                        }
                    }
                    continue;
                }
                return Err(error);
            }
        };

        match response {
            Ok(response) if response.status().is_success() => {
                stream_guard.on_activity();
                let mut parser = StreamParser::new(&route.format);
                let mut stream = response.bytes_stream();
                let mut emitted_output = false;
                let mut pending = Vec::<u8>::new();
                let mut done = false;
                let mut stream_failure: Option<anyhow::Error> = None;
                while !done {
                    if cancel.load(Ordering::SeqCst) {
                        bail!("ND agent turn canceled");
                    }
                    if let Err(error) = stream_guard.check_timeouts() {
                        stream_failure = Some(error);
                        break;
                    }
                    let next = loop {
                        tokio::select! {
                            value = stream.next() => break Ok(value),
                            _ = tokio::time::sleep(Duration::from_millis(50)) => {
                                if cancel.load(Ordering::SeqCst) {
                                    bail!("ND agent turn canceled");
                                }
                                if let Err(error) = stream_guard.check_timeouts() {
                                    break Err(error);
                                }
                            }
                        }
                    };
                    let next = match next {
                        Ok(value) => value,
                        Err(error) => {
                            stream_failure = Some(error);
                            break;
                        }
                    };
                    let Some(chunk) = next else { break };
                    let chunk =
                        chunk.map_err(|_| anyhow::anyhow!("model transport stream failed"))?;
                    stream_guard.on_activity();
                    pending.extend_from_slice(&chunk);
                    while let Some(index) = pending.iter().position(|byte| *byte == b'\n') {
                        let mut line = pending.drain(..=index).collect::<Vec<_>>();
                        while matches!(line.last(), Some(b'\n' | b'\r')) {
                            line.pop();
                        }
                        let (line_done, emitted) = consume_sse_line(&line, &mut parser, on_text)?;
                        done = line_done;
                        emitted_output |= emitted;
                        stream_guard.check_repetition(parser.accumulated_text())?;
                        if done {
                            break;
                        }
                    }
                }
                if let Some(error) = stream_failure {
                    if !emitted_output
                        && attempt < 2
                        && error.to_string().starts_with("model_stream_idle_timeout:")
                    {
                        last_error = Some(error.to_string());
                    } else {
                        return Err(error);
                    }
                } else {
                    if !done && !pending.is_empty() {
                        let (_, emitted) = consume_sse_line(&pending, &mut parser, on_text)?;
                        emitted_output |= emitted;
                        stream_guard.check_repetition(parser.accumulated_text())?;
                    }
                    match parser.finish() {
                        Ok(turn) => return Ok(turn),
                        Err(error) if !emitted_output && attempt < 2 => {
                            last_error = Some(error.to_string());
                        }
                        Err(error) => return Err(error),
                    }
                }
            }
            Ok(response) => {
                let status = response.status();
                let retryable = status.as_u16() == 429 || status.is_server_error();
                last_error = Some(format!("model provider returned HTTP {}", status.as_u16()));
                if !retryable {
                    break;
                }
            }
            Err(_error) => {
                // Transport errors can include the full provider URL, including
                // credentials that a user placed in its query string.
                last_error = Some("model transport request failed".to_owned());
            }
        }
        if attempt < 2 {
            let backoff = tokio::time::sleep(Duration::from_millis(250 * (1 << attempt)));
            tokio::pin!(backoff);
            loop {
                tokio::select! {
                    _ = &mut backoff => break,
                    _ = tokio::time::sleep(Duration::from_millis(50)) => {
                        if cancel.load(Ordering::SeqCst) {
                            bail!("ND agent turn canceled");
                        }
                    }
                }
            }
        }
    }
    bail!(
        "{}",
        last_error.unwrap_or_else(|| "model request failed".to_owned())
    )
}

fn consume_sse_line(
    line: &[u8],
    parser: &mut StreamParser,
    on_text: &mut impl FnMut(&str),
) -> Result<(bool, bool)> {
    let line = std::str::from_utf8(line).context("invalid model SSE encoding")?;
    let Some(data) = line.strip_prefix("data: ") else {
        return Ok((false, false));
    };
    if data == "[DONE]" {
        return Ok((true, false));
    }
    let value: Value = serde_json::from_str(data).context("invalid model SSE data")?;
    if value.get("error").is_some() || value["type"] == "error" {
        bail!("model provider reported a streaming error");
    }
    if let Some(delta) = parser.push(&value)? {
        on_text(&delta);
        return Ok((false, true));
    }
    Ok((false, false))
}

#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}

pub struct StreamParser {
    format: String,
    text: String,
    calls: BTreeMap<usize, PartialCall>,
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
}

impl StreamParser {
    pub fn new(format: &str) -> Self {
        Self {
            format: format.to_owned(),
            text: String::new(),
            calls: BTreeMap::new(),
            input_tokens: None,
            output_tokens: None,
        }
    }

    pub fn accumulated_text(&self) -> &str {
        &self.text
    }

    pub fn push(&mut self, value: &Value) -> Result<Option<String>> {
        let delta = match self.format.as_str() {
            "openai-completions" | "deepseek" => self.push_openai(value),
            "openai-responses" => self.push_responses(value),
            "anthropic-messages" => self.push_anthropic(value),
            _ => bail!("unsupported provider format"),
        };
        if let Some(ref text) = delta {
            self.text.push_str(text);
        }
        Ok(delta)
    }

    fn push_openai(&mut self, value: &Value) -> Option<String> {
        self.input_tokens = value
            .pointer("/usage/prompt_tokens")
            .as_u64_or(self.input_tokens);
        self.output_tokens = value
            .pointer("/usage/completion_tokens")
            .as_u64_or(self.output_tokens);
        let delta = value.pointer("/choices/0/delta")?;
        if let Some(calls) = delta["tool_calls"].as_array() {
            for call in calls {
                let index = call["index"].as_u64().unwrap_or(0) as usize;
                let partial = self.calls.entry(index).or_default();
                if let Some(id) = call["id"].as_str() {
                    partial.id.push_str(id);
                }
                if let Some(name) = call.pointer("/function/name").and_then(Value::as_str) {
                    partial.name.push_str(name);
                }
                if let Some(args) = call.pointer("/function/arguments").and_then(Value::as_str) {
                    partial.arguments.push_str(args);
                }
            }
        }
        delta["content"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    }

    fn push_responses(&mut self, value: &Value) -> Option<String> {
        match value["type"].as_str().unwrap_or("") {
            "response.output_item.added" => {
                let item = &value["item"];
                if item["type"] == "function_call" {
                    let index = value["output_index"].as_u64().unwrap_or(0) as usize;
                    let partial = self.calls.entry(index).or_default();
                    partial.id = item["call_id"].as_str().unwrap_or("").to_owned();
                    partial.name = item["name"].as_str().unwrap_or("").to_owned();
                }
                None
            }
            "response.function_call_arguments.delta" => {
                let index = value["output_index"].as_u64().unwrap_or(0) as usize;
                self.calls
                    .entry(index)
                    .or_default()
                    .arguments
                    .push_str(value["delta"].as_str().unwrap_or(""));
                None
            }
            "response.output_item.done" => {
                let item = &value["item"];
                if item["type"] == "function_call" {
                    let index = value["output_index"].as_u64().unwrap_or(0) as usize;
                    let partial = self.calls.entry(index).or_default();
                    if partial.id.is_empty() {
                        partial.id = item["call_id"].as_str().unwrap_or("").to_owned();
                    }
                    if partial.name.is_empty() {
                        partial.name = item["name"].as_str().unwrap_or("").to_owned();
                    }
                    if partial.arguments.is_empty() {
                        partial.arguments = item["arguments"].as_str().unwrap_or("").to_owned();
                    }
                }
                None
            }
            "response.output_text.delta" => value["delta"].as_str().map(str::to_owned),
            "response.completed" => {
                self.input_tokens = value
                    .pointer("/response/usage/input_tokens")
                    .as_u64_or(self.input_tokens);
                self.output_tokens = value
                    .pointer("/response/usage/output_tokens")
                    .as_u64_or(self.output_tokens);
                None
            }
            _ => None,
        }
    }

    fn push_anthropic(&mut self, value: &Value) -> Option<String> {
        let index = value["index"].as_u64().unwrap_or(0) as usize;
        match value["type"].as_str().unwrap_or("") {
            "message_start" => {
                self.input_tokens = value
                    .pointer("/message/usage/input_tokens")
                    .as_u64_or(self.input_tokens);
                None
            }
            "content_block_start" => {
                let block = &value["content_block"];
                if block["type"] == "tool_use" {
                    let partial = self.calls.entry(index).or_default();
                    partial.id = block["id"].as_str().unwrap_or("").to_owned();
                    partial.name = block["name"].as_str().unwrap_or("").to_owned();
                }
                None
            }
            "content_block_delta" => {
                let delta = &value["delta"];
                if delta["type"] == "input_json_delta" {
                    self.calls
                        .entry(index)
                        .or_default()
                        .arguments
                        .push_str(delta["partial_json"].as_str().unwrap_or(""));
                    None
                } else if delta["type"] == "text_delta" {
                    delta["text"].as_str().map(str::to_owned)
                } else {
                    None
                }
            }
            "message_delta" => {
                self.output_tokens = value
                    .pointer("/usage/output_tokens")
                    .as_u64_or(self.output_tokens);
                None
            }
            _ => None,
        }
    }

    pub fn finish(self) -> Result<ModelTurn> {
        let mut calls = Vec::new();
        for partial in self.calls.into_values() {
            if partial.name.is_empty() || partial.id.is_empty() {
                bail!("model returned an incomplete tool call");
            }
            let arguments = serde_json::from_str(&partial.arguments)
                .context("model returned malformed tool arguments")?;
            calls.push(ToolCall {
                id: partial.id,
                name: partial.name,
                arguments,
            });
        }
        if self.text.is_empty() && calls.is_empty() {
            bail!("model provider returned no assistant output");
        }
        Ok(ModelTurn {
            text: self.text,
            tool_calls: calls,
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
        })
    }
}

trait JsonNumber {
    fn as_u64_or(&self, fallback: Option<u64>) -> Option<u64>;
}

impl JsonNumber for Option<&Value> {
    fn as_u64_or(&self, fallback: Option<u64>) -> Option<u64> {
        self.and_then(Value::as_u64).or(fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn parses_openai_streamed_tool_arguments() {
        let mut parser = StreamParser::new("openai-completions");
        parser.push(&json!({"choices":[{"delta":{"tool_calls":[{"index":0,"id":"call-1","function":{"name":"nd_workspace_read","arguments":"{\"path\":"}}]}}]})).unwrap();
        parser.push(&json!({"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"a.txt\"}"}}]}}]})).unwrap();
        let turn = parser.finish().unwrap();
        assert_eq!(turn.tool_calls[0].arguments["path"], "a.txt");
    }

    #[test]
    fn rejects_malformed_model_tool_arguments() {
        let mut parser = StreamParser::new("anthropic-messages");
        parser.push(&json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"one","name":"nd_shell"}})).unwrap();
        parser.push(&json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{"}})).unwrap();
        assert!(parser.finish().is_err());
    }

    #[test]
    fn parses_responses_tool_calls_and_usage() {
        let mut parser = StreamParser::new("openai-responses");
        parser.push(&json!({"type":"response.output_item.added","output_index":0,"item":{"type":"function_call","call_id":"call-1","name":"nd_workspace_list"}})).unwrap();
        parser.push(&json!({"type":"response.function_call_arguments.delta","output_index":0,"delta":"{\"path\":\".\"}"})).unwrap();
        parser.push(&json!({"type":"response.completed","response":{"usage":{"input_tokens":12,"output_tokens":4}}})).unwrap();
        let turn = parser.finish().unwrap();
        assert_eq!(turn.tool_calls[0].arguments["path"], ".");
        assert_eq!(turn.input_tokens, Some(12));
        assert_eq!(turn.output_tokens, Some(4));
    }

    #[test]
    fn parses_anthropic_text_and_tool_use() {
        let mut parser = StreamParser::new("anthropic-messages");
        parser.push(&json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}})).unwrap();
        assert_eq!(parser.push(&json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"checking"}})).unwrap(), Some("checking".to_owned()));
        parser.push(&json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"tool-1","name":"nd_workspace_read"}})).unwrap();
        parser.push(&json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"path\":\"a.txt\"}"}})).unwrap();
        let turn = parser.finish().unwrap();
        assert_eq!(turn.text, "checking");
        assert_eq!(turn.tool_calls[0].arguments["path"], "a.txt");
    }

    #[test]
    fn uses_one_v1_segment_for_anthropic_routes() {
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: "https://example.invalid/v1".to_owned(),
            api_key: String::new(),
            format: "anthropic-messages".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        assert_eq!(
            endpoint(&route).unwrap(),
            "https://example.invalid/v1/messages"
        );
    }

    #[test]
    fn cancels_while_waiting_for_provider_response() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (_socket, _) = listener.accept().unwrap();
            thread::sleep(Duration::from_secs(2));
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let started = std::time::Instant::now();
        let worker = thread::spawn(move || {
            complete(
                &route,
                &[Message::text("user", "wait")],
                worker_cancel,
                |_| {},
            )
        });
        thread::sleep(Duration::from_millis(100));
        cancel.store(true, Ordering::SeqCst);
        let error = worker.join().unwrap().unwrap_err();
        assert!(format!("{error:#}").contains("canceled"));
        assert!(started.elapsed() < Duration::from_secs(1));
        server.join().unwrap();
    }

    #[test]
    fn streams_a_deterministic_openai_compatible_provider() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 8192];
            let count = socket.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..count]).into_owned();
            let body = concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"hello \"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"world\"}}]}\n\n",
                "data: [DONE]\n\n"
            );
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
            request
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: "sk-test-placeholder".to_owned(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let mut chunks = Vec::new();
        let turn = complete(
            &route,
            &[Message::text("user", "say hello")],
            Arc::new(AtomicBool::new(false)),
            |chunk| chunks.push(chunk.to_owned()),
        )
        .unwrap();
        let request = server.join().unwrap();
        assert!(request.contains("POST /v1/chat/completions"));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer sk-test-placeholder")
        );
        assert_eq!(turn.text, "hello world");
        assert_eq!(chunks, ["hello ", "world"]);
    }

    #[test]
    fn rejects_oversized_request_payload_before_network_send() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: Some(512),
        };
        let error = complete(
            &route,
            &[Message::text("user", "x".repeat(2_000))],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .unwrap_err();
        assert!(error.to_string().starts_with("request_too_large:"));
    }

    #[test]
    fn aborts_degenerate_repeating_stream_without_retrying() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let attempts_server = Arc::clone(&attempts);
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            attempts_server.fetch_add(1, Ordering::SeqCst);
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer);
            let chunk = "loop-unit-".repeat(450);
            let body = format!(
                "data: {}\n\ndata: [DONE]\n\n",
                json!({ "choices": [{ "delta": { "content": chunk } }] })
            );
            let _ = write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let error = complete(
            &route,
            &[Message::text("user", "repeat")],
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .unwrap_err();
        assert!(error.to_string().starts_with("model_stream_repetition:"));
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        server.join().unwrap();
    }

    #[test]
    fn fails_when_stream_exceeds_idle_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            for _ in 0..3 {
                if let Ok((mut socket, _)) = listener.accept() {
                    let mut buffer = [0_u8; 4096];
                    let _ = socket.read(&mut buffer);
                    let _ = write!(
                        socket,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n"
                    );
                    thread::sleep(Duration::from_millis(300));
                }
            }
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let error = complete_with_guard_limits(
            &route,
            &[Message::text("user", "stall")],
            Arc::new(AtomicBool::new(false)),
            Duration::from_millis(120),
            None,
            |_| {},
        )
        .unwrap_err();
        assert!(error.to_string().starts_with("model_stream_idle_timeout:"));
        server.join().unwrap();
    }

    #[test]
    fn active_stream_succeeds_past_idle_timeout_when_chunks_keep_arriving() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer);
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            socket.flush().unwrap();
            for part in ["a ", "b ", "c ", "d"] {
                thread::sleep(Duration::from_millis(60));
                let frame = format!(
                    "data: {}\n\n",
                    json!({ "choices": [{ "delta": { "content": part } }] })
                );
                socket.write_all(frame.as_bytes()).unwrap();
                socket.flush().unwrap();
            }
            socket.write_all(b"data: [DONE]\n\n").unwrap();
            socket.flush().unwrap();
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let mut chunks = Vec::new();
        let turn = complete_with_guard_limits(
            &route,
            &[Message::text("user", "stream slowly")],
            Arc::new(AtomicBool::new(false)),
            Duration::from_millis(180),
            Some(Duration::from_secs(5)),
            |chunk| chunks.push(chunk.to_owned()),
        )
        .unwrap();
        assert_eq!(turn.text, "a b c d");
        assert_eq!(chunks, ["a ", "b ", "c ", "d"]);
        server.join().unwrap();
    }

    #[test]
    fn aborts_active_stream_when_max_lifetime_is_exceeded() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let attempts_server = Arc::clone(&attempts);
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            attempts_server.fetch_add(1, Ordering::SeqCst);
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer);
            let _ = write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n"
            );
            let _ = socket.flush();
            for index in 0..30 {
                let frame = format!(
                    "data: {}\n\n",
                    json!({ "choices": [{ "delta": { "content": format!("t{index} ") } }] })
                );
                if socket.write_all(frame.as_bytes()).is_err() || socket.flush().is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(35));
            }
        });
        let route = ModelRoute {
            provider: "test".to_owned(),
            model: "test-model".to_owned(),
            base_url: format!("http://{address}"),
            api_key: String::new(),
            format: "openai-completions".to_owned(),
            headers: BTreeMap::new(),
            max_request_bytes: None,
        };
        let error = complete_with_guard_limits(
            &route,
            &[Message::text("user", "endless")],
            Arc::new(AtomicBool::new(false)),
            Duration::from_secs(5),
            Some(Duration::from_millis(160)),
            |_| {},
        )
        .unwrap_err();
        assert!(error.to_string().starts_with("model_stream_max_lifetime:"));
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        server.join().unwrap();
    }
}
