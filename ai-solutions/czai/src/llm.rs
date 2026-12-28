//! Language and vision models behind one small interface.
//!
//! - [`Claude`]: the Claude Messages API over HTTP. API version `2026-10-21`, model
//!   `claude-opus-5-5` unless `CZAI_MODEL` says otherwise, structured outputs through
//!   `output_config.format`, strict tools, and server-side refusal fallbacks. The official Rust SDK
//!   (`anthropic` on crates.io) is in beta and async only; one small blocking client keeps every
//!   request in plain sight here.
//! - [`Ollama`]: a local model, so data that must stay in the office can.
//! - [`Scripted`]: canned answers for tests. No network, no key.
//!
//! Conversations are kept in the Claude message format (content blocks). The Ollama client
//! translates them. Assistant turns are stored exactly as the API returned them, so thinking blocks
//! go back unchanged in tool loops.

use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub const ANTHROPIC_VERSION: &str = "2026-10-21";
pub const DEFAULT_CLAUDE_MODEL: &str = "claude-opus-5-5";
pub const DEFAULT_OLLAMA_MODEL: &str = "qwen3:4b-instruct";
pub const DEFAULT_OLLAMA_VISION_MODEL: &str = "qwen3-vl:4b-instruct";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// What to print when a demo needs a model and none is configured.
pub const SETUP_HELP: &str = "This demo needs a model. Either:
  - Claude: export ANTHROPIC_API_KEY=... (or sign in with `ant auth login` and
    export ANTHROPIC_AUTH_TOKEN=$(ant auth print-credentials --access-token)), or
  - a local model: install Ollama, run `ollama pull qwen3:4b-instruct`, then
    export CZAI_BACKEND=ollama
The tests (`cargo test`) need neither.";

/// How hard Claude should think. Ignored by local models.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
    High,
}

impl Effort {
    pub fn as_str(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        }
    }
}

/// A tool the model may call. The schema is a JSON schema for the input object.
#[derive(Clone, Debug)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

impl Tool {
    pub fn new(name: &str, description: &str, input_schema: Value) -> Self {
        Tool {
            name: name.into(),
            description: description.into(),
            input_schema,
        }
    }
}

/// One request to a model.
#[derive(Clone, Debug)]
pub struct Request {
    pub system: String,
    /// Messages in the Claude format: `{"role": "user" | "assistant", "content": [...]}`.
    pub messages: Vec<Value>,
    pub tools: Vec<Tool>,
    /// When set, the model must answer with JSON matching this schema.
    pub schema: Option<Value>,
    pub effort: Effort,
    pub max_tokens: u32,
}

impl Request {
    pub fn new(system: impl Into<String>) -> Self {
        Request {
            system: system.into(),
            messages: Vec::new(),
            tools: Vec::new(),
            schema: None,
            effort: Effort::Low,
            max_tokens: 16_000,
        }
    }

    pub fn user(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.messages
            .push(json!({"role": "user", "content": [{"type": "text", "text": text}]}));
        self
    }

    /// A user turn with a PNG image followed by text.
    pub fn user_with_png(mut self, png: &[u8], text: impl Into<String>) -> Self {
        let text = text.into();
        self.messages.push(json!({"role": "user", "content": [
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": base64(png)}},
            {"type": "text", "text": text}
        ]}));
        self
    }

    pub fn schema(mut self, schema: Value) -> Self {
        self.schema = Some(schema);
        self
    }

    pub fn tools(mut self, tools: Vec<Tool>) -> Self {
        self.tools = tools;
        self
    }

    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = effort;
        self
    }

    /// All user text in the request, for tests that check what the model was shown.
    pub fn user_text(&self) -> String {
        let mut out = String::new();
        for message in &self.messages {
            if message["role"] != "user" {
                continue;
            }
            for block in message["content"].as_array().into_iter().flatten() {
                if let Some(text) = block["text"].as_str() {
                    out.push_str(text);
                    out.push('\n');
                }
                if block["type"] == "tool_result" {
                    out.push_str(block["content"].as_str().unwrap_or_default());
                    out.push('\n');
                }
            }
        }
        out
    }
}

/// A piece of the model's answer that the demos act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Text(String),
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    EndTurn,
    ToolUse,
    MaxTokens,
    Other(String),
}

#[derive(Clone, Debug)]
pub struct Response {
    pub blocks: Vec<Block>,
    pub stop: Stop,
    /// The assistant content exactly as returned, to send back in the next turn.
    pub raw_content: Value,
    /// The model that answered (a fallback model may have served the turn).
    pub model: String,
}

impl Response {
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    pub fn tool_calls(&self) -> Vec<(String, String, Value)> {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                Block::ToolUse { id, name, input } => {
                    Some((id.clone(), name.clone(), input.clone()))
                }
                _ => None,
            })
            .collect()
    }
}

#[derive(Debug)]
pub enum Error {
    /// No model is configured. The message says how to set one up.
    NoModel(String),
    Http(u16, String),
    Network(String),
    BadResponse(String),
    /// The model declined (`stop_reason: "refusal"`).
    Refused(String),
    /// The model answered, but the answer failed a check.
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoModel(m) => write!(f, "{m}"),
            Error::Http(status, body) => write!(f, "model API returned HTTP {status}: {body}"),
            Error::Network(m) => write!(f, "could not reach the model: {m}"),
            Error::BadResponse(m) => write!(f, "unexpected answer from the model: {m}"),
            Error::Refused(m) => write!(f, "the model declined: {m}"),
            Error::Invalid(m) => write!(f, "the model's answer failed a check: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// A language (and possibly vision) model.
pub trait Llm {
    fn complete(&self, request: &Request) -> Result<Response, Error>;
    /// Which model this is, for printing next to results.
    fn label(&self) -> String;
}

/// Ask for JSON matching `schema`. The answer is parsed and checked before it is returned.
pub fn ask_json(llm: &dyn Llm, system: &str, user: &str, schema: &Value) -> Result<Value, Error> {
    let request = Request::new(system).user(user).schema(schema.clone());
    json_from(llm, &request, schema)
}

/// Like [`ask_json`] for a request built by the caller (for example with an image).
pub fn json_from(llm: &dyn Llm, request: &Request, schema: &Value) -> Result<Value, Error> {
    let response = llm.complete(request)?;
    if std::env::var_os("CZAI_TRACE").is_some() {
        eprintln!("{}", response.text());
    }
    if response.stop == Stop::MaxTokens {
        return Err(Error::Invalid("the answer was cut off (max_tokens)".into()));
    }
    let value = parse_json_text(&response.text())?;
    crate::schema::validate(schema, &value).map_err(Error::Invalid)?;
    Ok(value)
}

/// Ask for plain text.
pub fn ask_text(llm: &dyn Llm, system: &str, user: &str, effort: Effort) -> Result<String, Error> {
    let request = Request::new(system).user(user).effort(effort);
    Ok(llm.complete(&request)?.text().trim().to_string())
}

/// Parse JSON from model text, tolerating code fences or a sentence around it.
pub fn parse_json_text(text: &str) -> Result<Value, Error> {
    let trimmed = strip_think(text);
    let trimmed = trimmed.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }
    let start = trimmed.find(['{', '[']);
    let end = trimmed.rfind(['}', ']']);
    if let (Some(s), Some(e)) = (start, end)
        && e > s
        && let Ok(v) = serde_json::from_str::<Value>(&trimmed[s..=e])
    {
        return Ok(v);
    }
    Err(Error::Invalid(format!("not JSON: {}", preview(trimmed))))
}

fn strip_think(text: &str) -> String {
    match (text.find("<think>"), text.find("</think>")) {
        (Some(s), Some(e)) if e > s => format!("{}{}", &text[..s], &text[e + "</think>".len()..]),
        _ => text.to_string(),
    }
}

fn preview(text: &str) -> String {
    let short: String = text.chars().take(160).collect();
    if short.len() < text.len() {
        format!("{short}…")
    } else {
        short
    }
}

/// Pick a model from the environment.
///
/// `CZAI_BACKEND=claude|ollama` forces a choice. Otherwise Claude is used when a key or token is
/// set, then a local Ollama server if one answers.
pub fn from_env() -> Result<Box<dyn Llm>, Error> {
    let backend = std::env::var("CZAI_BACKEND")
        .unwrap_or_default()
        .to_lowercase();
    match backend.as_str() {
        "claude" => Claude::from_env()
            .map(|c| Box::new(c) as Box<dyn Llm>)
            .ok_or_else(|| Error::NoModel(SETUP_HELP.into())),
        "ollama" => Ok(Box::new(Ollama::from_env())),
        "" => {
            if let Some(claude) = Claude::from_env() {
                return Ok(Box::new(claude));
            }
            let ollama = Ollama::from_env();
            if ollama.reachable() {
                Ok(Box::new(ollama))
            } else {
                Err(Error::NoModel(SETUP_HELP.into()))
            }
        }
        other => Err(Error::NoModel(format!(
            "unknown CZAI_BACKEND={other}; use claude or ollama"
        ))),
    }
}

fn agent(timeout: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .build();
    config.into()
}

// ---------------------------------------------------------------------------------------------
// Claude

enum Auth {
    ApiKey(String),
    Bearer(String),
}

/// The Claude Messages API.
pub struct Claude {
    model: String,
    auth: Auth,
    base_url: String,
    agent: ureq::Agent,
}

impl Claude {
    /// Uses `ANTHROPIC_API_KEY`, or `ANTHROPIC_AUTH_TOKEN` (for example from `ant auth login`).
    pub fn from_env() -> Option<Self> {
        let auth = match (
            std::env::var("ANTHROPIC_API_KEY"),
            std::env::var("ANTHROPIC_AUTH_TOKEN"),
        ) {
            (Ok(key), _) if !key.is_empty() => Auth::ApiKey(key),
            (_, Ok(token)) if !token.is_empty() => Auth::Bearer(token),
            _ => return None,
        };
        let model = std::env::var("CZAI_MODEL").unwrap_or_else(|_| DEFAULT_CLAUDE_MODEL.into());
        let base_url = std::env::var("ANTHROPIC_BASE_URL")
            .unwrap_or_else(|_| "https://api.anthropic.com".into());
        Some(Claude {
            model,
            auth,
            base_url,
            agent: agent(Duration::from_secs(600)),
        })
    }

    /// The same connection with another model, for example a cheaper one for simple work.
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    /// Models that accept `fallbacks: "default"`.
    fn uses_fallbacks(&self) -> bool {
        matches!(
            self.model.as_str(),
            "claude-opus-5-6"
                | "claude-opus-5-5"
                | "claude-opus-5"
                | "claude-fable-5-2"
                | "claude-fable-5-1"
                | "claude-sonnet-5-6"
                | "claude-sonnet-5-5"
        )
    }

    /// The request body. Public so tests can check what is sent.
    pub fn body(&self, request: &Request) -> Value {
        let mut output_config = json!({"effort": request.effort.as_str()});
        if let Some(schema) = &request.schema {
            output_config["format"] = json!({"type": "json_schema", "schema": schema});
        }
        let mut body = json!({
            "model": self.model,
            "max_tokens": request.max_tokens,
            "messages": request.messages,
            "output_config": output_config,
        });
        if !request.system.is_empty() {
            body["system"] = json!(request.system);
        }
        if !request.tools.is_empty() {
            body["tools"] = Value::Array(
                request
                    .tools
                    .iter()
                    .map(|t| json!({"name": t.name, "description": t.description, "input_schema": t.input_schema, "strict": true}))
                    .collect(),
            );
        }
        if self.uses_fallbacks() {
            body["fallbacks"] = json!("default");
        }
        body
    }
}

impl Llm for Claude {
    fn complete(&self, request: &Request) -> Result<Response, Error> {
        let url = format!("{}/v1/messages", self.base_url.trim_end_matches('/'));
        let mut call = self
            .agent
            .post(&url)
            .header("content-type", "application/json")
            .header("anthropic-version", ANTHROPIC_VERSION);
        call = match &self.auth {
            Auth::ApiKey(key) => call.header("x-api-key", key),
            Auth::Bearer(token) => call.header("authorization", &format!("Bearer {token}")),
        };
        if self.uses_fallbacks() {
            call = call.header("anthropic-beta", FALLBACK_BETA);
        }
        let mut response = call
            .send_json(self.body(request))
            .map_err(|e| Error::Network(e.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| Error::Network(e.to_string()))?;
        if status != 200 {
            return Err(Error::Http(status, preview(&text)));
        }
        let value: Value =
            serde_json::from_str(&text).map_err(|e| Error::BadResponse(e.to_string()))?;
        parse_claude(&value)
    }

    fn label(&self) -> String {
        format!("{} (Claude API)", self.model)
    }
}

/// Turn a Messages API response into a [`Response`].
pub fn parse_claude(value: &Value) -> Result<Response, Error> {
    let stop_reason = value["stop_reason"].as_str().unwrap_or_default();
    if stop_reason == "refusal" {
        let details = &value["stop_details"];
        let why = details["explanation"]
            .as_str()
            .or(details["category"].as_str())
            .unwrap_or("no details");
        return Err(Error::Refused(why.to_string()));
    }
    // Newer models stop this way when the output never matched the schema: use none of it.
    if stop_reason == "schema_enforcement_failed" {
        return Err(Error::Invalid(
            "the answer never matched the schema (schema_enforcement_failed)".into(),
        ));
    }
    let content = value["content"]
        .as_array()
        .ok_or_else(|| Error::BadResponse("no content".into()))?;
    let mut blocks = Vec::new();
    for block in content {
        match block["type"].as_str() {
            Some("text") => blocks.push(Block::Text(
                block["text"].as_str().unwrap_or_default().to_string(),
            )),
            Some("tool_use") => blocks.push(Block::ToolUse {
                id: block["id"].as_str().unwrap_or_default().to_string(),
                name: block["name"].as_str().unwrap_or_default().to_string(),
                input: block["input"].clone(),
            }),
            _ => {} // thinking, fallback and other blocks stay in raw_content
        }
    }
    let stop = match stop_reason {
        "end_turn" | "stop_sequence" => Stop::EndTurn,
        "tool_use" => Stop::ToolUse,
        "max_tokens" => Stop::MaxTokens,
        other => Stop::Other(other.to_string()),
    };
    Ok(Response {
        blocks,
        stop,
        raw_content: value["content"].clone(),
        model: value["model"].as_str().unwrap_or_default().to_string(),
    })
}

// ---------------------------------------------------------------------------------------------
// Ollama

/// A local model through Ollama's chat API.
pub struct Ollama {
    host: String,
    model: String,
    vision_model: String,
    agent: ureq::Agent,
}

static CALL_IDS: AtomicU64 = AtomicU64::new(1);

impl Ollama {
    /// `OLLAMA_HOST` (default `http://127.0.0.1:11434`), `CZAI_OLLAMA_MODEL`, `CZAI_OLLAMA_VISION_MODEL`.
    pub fn from_env() -> Self {
        let mut host =
            std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
        if !host.starts_with("http") {
            host = format!("http://{host}");
        }
        Ollama {
            host,
            model: std::env::var("CZAI_OLLAMA_MODEL")
                .unwrap_or_else(|_| DEFAULT_OLLAMA_MODEL.into()),
            vision_model: std::env::var("CZAI_OLLAMA_VISION_MODEL")
                .unwrap_or_else(|_| DEFAULT_OLLAMA_VISION_MODEL.into()),
            agent: agent(Duration::from_secs(600)),
        }
    }

    pub fn reachable(&self) -> bool {
        let quick = agent(Duration::from_secs(1));
        quick
            .get(&format!("{}/api/tags", self.host))
            .call()
            .map(|r| r.status().as_u16() == 200)
            .unwrap_or(false)
    }

    /// The request body. Public so tests can check the translation from the Claude format.
    pub fn body(&self, request: &Request) -> Value {
        let mut messages = Vec::new();
        if !request.system.is_empty() {
            messages.push(json!({"role": "system", "content": request.system}));
        }
        let mut tool_names: HashMap<String, String> = HashMap::new();
        let mut has_image = false;
        for message in &request.messages {
            let role = message["role"].as_str().unwrap_or("user");
            let Some(blocks) = message["content"].as_array() else {
                messages.push(json!({"role": role, "content": message["content"]}));
                continue;
            };
            let mut text = String::new();
            let mut images = Vec::new();
            let mut tool_calls = Vec::new();
            let mut tool_results = Vec::new();
            for block in blocks {
                match block["type"].as_str() {
                    Some("text") => text.push_str(block["text"].as_str().unwrap_or_default()),
                    Some("image") => {
                        has_image = true;
                        images.push(block["source"]["data"].clone());
                    }
                    Some("tool_use") => {
                        let id = block["id"].as_str().unwrap_or_default().to_string();
                        let name = block["name"].as_str().unwrap_or_default().to_string();
                        tool_names.insert(id, name.clone());
                        tool_calls
                            .push(json!({"function": {"name": name, "arguments": block["input"]}}));
                    }
                    Some("tool_result") => {
                        let id = block["tool_use_id"].as_str().unwrap_or_default();
                        let name = tool_names.get(id).cloned().unwrap_or_default();
                        tool_results.push(
                            json!({"role": "tool", "tool_name": name, "content": block["content"]}),
                        );
                    }
                    _ => {}
                }
            }
            if !tool_results.is_empty() {
                messages.extend(tool_results);
            }
            if !text.is_empty() || !images.is_empty() || !tool_calls.is_empty() {
                let mut m = json!({"role": role, "content": text});
                if !images.is_empty() {
                    m["images"] = Value::Array(images);
                }
                if !tool_calls.is_empty() {
                    m["tool_calls"] = Value::Array(tool_calls);
                }
                messages.push(m);
            }
        }
        let model = if has_image {
            &self.vision_model
        } else {
            &self.model
        };
        let mut body = json!({
            "model": model,
            "messages": messages,
            "stream": false,
            // A small model can repeat itself without end; no demo needs longer answers than this.
            "options": {
                "temperature": 0,
                "num_ctx": 16384,
                "num_predict": request.max_tokens.min(if request.schema.is_some() { 1500 } else { 3000 })
            },
        });
        if let Some(schema) = &request.schema {
            body["format"] = schema.clone();
        }
        if !request.tools.is_empty() {
            body["tools"] = Value::Array(
                request
                    .tools
                    .iter()
                    .map(|t| json!({"type": "function", "function": {"name": t.name, "description": t.description, "parameters": t.input_schema}}))
                    .collect(),
            );
        }
        body
    }
}

impl Ollama {
    fn send(&self, body: &Value) -> Result<Response, Error> {
        let url = format!("{}/api/chat", self.host);
        let mut response = self
            .agent
            .post(&url)
            .send_json(body)
            .map_err(|e| Error::Network(e.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| Error::Network(e.to_string()))?;
        if status != 200 {
            return Err(Error::Http(status, preview(&text)));
        }
        let value: Value =
            serde_json::from_str(&text).map_err(|e| Error::BadResponse(e.to_string()))?;
        Ok(parse_ollama(&value))
    }
}

impl Llm for Ollama {
    fn complete(&self, request: &Request) -> Result<Response, Error> {
        let mut body = self.body(request);
        let response = self.send(&body)?;
        if response.stop != Stop::MaxTokens {
            return Ok(response);
        }
        // Stuck in a loop: the same settings would loop again, a little chance gets it out.
        body["options"]["temperature"] = json!(0.4);
        body["options"]["repeat_penalty"] = json!(1.2);
        body["options"]["seed"] = json!(1);
        self.send(&body)
    }

    fn label(&self) -> String {
        format!(
            "{}, images: {} (Ollama, local)",
            self.model, self.vision_model
        )
    }
}

/// Turn an Ollama chat response into a [`Response`] in the Claude format.
pub fn parse_ollama(value: &Value) -> Response {
    let message = &value["message"];
    let text = strip_think(message["content"].as_str().unwrap_or_default())
        .trim()
        .to_string();
    let mut blocks = Vec::new();
    let mut raw = Vec::new();
    if !text.is_empty() {
        blocks.push(Block::Text(text.clone()));
        raw.push(json!({"type": "text", "text": text}));
    }
    for call in message["tool_calls"].as_array().into_iter().flatten() {
        let id = format!("call_{}", CALL_IDS.fetch_add(1, Ordering::Relaxed));
        let name = call["function"]["name"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let mut input = call["function"]["arguments"].clone();
        if let Some(s) = input.as_str() {
            input = serde_json::from_str(s).unwrap_or(Value::Null);
        }
        raw.push(json!({"type": "tool_use", "id": id, "name": name, "input": input}));
        blocks.push(Block::ToolUse { id, name, input });
    }
    let has_tools = blocks.iter().any(|b| matches!(b, Block::ToolUse { .. }));
    let stop = if has_tools {
        Stop::ToolUse
    } else if value["done_reason"] == "length" {
        Stop::MaxTokens
    } else {
        Stop::EndTurn
    };
    Response {
        blocks,
        stop,
        raw_content: Value::Array(raw),
        model: value["model"].as_str().unwrap_or_default().to_string(),
    }
}

// ---------------------------------------------------------------------------------------------
// Scripted model for tests

/// One canned answer.
#[derive(Clone, Debug)]
pub enum Reply {
    Text(String),
    ToolCalls(Vec<(String, Value)>),
    Refusal,
    Fail(String),
}

/// A model that plays back canned answers in order and records every request.
#[derive(Default)]
pub struct Scripted {
    replies: RefCell<VecDeque<Reply>>,
    requests: RefCell<Vec<Request>>,
}

impl Scripted {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(self, text: impl Into<String>) -> Self {
        self.replies
            .borrow_mut()
            .push_back(Reply::Text(text.into()));
        self
    }

    pub fn json(self, value: Value) -> Self {
        self.text(value.to_string())
    }

    pub fn tool(self, name: &str, input: Value) -> Self {
        self.tools(vec![(name, input)])
    }

    pub fn tools(self, calls: Vec<(&str, Value)>) -> Self {
        let calls = calls.into_iter().map(|(n, i)| (n.to_string(), i)).collect();
        self.replies.borrow_mut().push_back(Reply::ToolCalls(calls));
        self
    }

    pub fn refusal(self) -> Self {
        self.replies.borrow_mut().push_back(Reply::Refusal);
        self
    }

    pub fn fail(self, message: &str) -> Self {
        self.replies
            .borrow_mut()
            .push_back(Reply::Fail(message.into()));
        self
    }

    /// Every request the code sent, in order.
    pub fn requests(&self) -> Vec<Request> {
        self.requests.borrow().clone()
    }

    pub fn remaining(&self) -> usize {
        self.replies.borrow().len()
    }
}

impl Llm for Scripted {
    fn complete(&self, request: &Request) -> Result<Response, Error> {
        self.requests.borrow_mut().push(request.clone());
        let reply = self
            .replies
            .borrow_mut()
            .pop_front()
            .ok_or_else(|| Error::BadResponse("the script ran out of answers".into()))?;
        match reply {
            Reply::Text(text) => Ok(Response {
                blocks: vec![Block::Text(text.clone())],
                stop: Stop::EndTurn,
                raw_content: json!([{"type": "text", "text": text}]),
                model: "scripted".into(),
            }),
            Reply::ToolCalls(calls) => {
                let mut blocks = Vec::new();
                let mut raw = Vec::new();
                for (name, input) in calls {
                    let id = format!("toolu_{}", CALL_IDS.fetch_add(1, Ordering::Relaxed));
                    raw.push(json!({"type": "tool_use", "id": id, "name": name, "input": input}));
                    blocks.push(Block::ToolUse { id, name, input });
                }
                Ok(Response {
                    blocks,
                    stop: Stop::ToolUse,
                    raw_content: Value::Array(raw),
                    model: "scripted".into(),
                })
            }
            Reply::Refusal => Err(Error::Refused("scripted refusal".into())),
            Reply::Fail(message) => Err(Error::Network(message)),
        }
    }

    fn label(&self) -> String {
        "scripted (tests)".into()
    }
}

// ---------------------------------------------------------------------------------------------

/// Standard base64, for images.
pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claude(model: &str) -> Claude {
        Claude {
            model: model.into(),
            auth: Auth::ApiKey("test".into()),
            base_url: "http://localhost".into(),
            agent: agent(Duration::from_secs(1)),
        }
    }

    #[test]
    fn claude_body_uses_structured_outputs_effort_strict_tools_and_fallbacks() {
        let schema = json!({"type": "object", "properties": {"a": {"type": "string"}}, "required": ["a"], "additionalProperties": false});
        let tool = Tool::new("look_up", "Look something up", schema.clone());
        let request = Request::new("sys")
            .user("hi")
            .schema(schema.clone())
            .tools(vec![tool]);
        let body = claude("claude-opus-5-5").body(&request);
        assert_eq!(body["model"], "claude-opus-5-5");
        assert_eq!(body["output_config"]["effort"], "low");
        assert_eq!(body["output_config"]["format"]["type"], "json_schema");
        assert_eq!(body["tools"][0]["strict"], true);
        assert_eq!(body["fallbacks"], "default");
        assert!(
            body.get("temperature").is_none(),
            "API 2026-10-21 rejects temperature"
        );
        let haiku = claude("claude-haiku-5-5").body(&request);
        assert!(haiku.get("fallbacks").is_none());
    }

    #[test]
    fn claude_response_keeps_thinking_blocks_and_reads_tool_calls() {
        let value = json!({"model": "claude-opus-5-5", "stop_reason": "tool_use", "content": [
            {"type": "thinking", "thinking": "", "signature": "x"},
            {"type": "text", "text": "Checking."},
            {"type": "tool_use", "id": "toolu_1", "name": "look_up", "input": {"a": "b"}}
        ]});
        let response = parse_claude(&value).unwrap();
        assert_eq!(response.stop, Stop::ToolUse);
        assert_eq!(response.text(), "Checking.");
        assert_eq!(response.tool_calls()[0].1, "look_up");
        assert_eq!(response.raw_content.as_array().unwrap().len(), 3);
    }

    #[test]
    fn refusal_is_an_error() {
        let value =
            json!({"stop_reason": "refusal", "stop_details": {"category": "cyber"}, "content": []});
        assert!(matches!(parse_claude(&value), Err(Error::Refused(_))));
    }

    #[test]
    fn output_that_never_matched_the_schema_is_not_used() {
        let value = json!({"stop_reason": "schema_enforcement_failed", "content": [{"type": "text", "text": "{\"a\": "}]});
        assert!(matches!(parse_claude(&value), Err(Error::Invalid(_))));
    }

    #[test]
    fn ollama_body_translates_tool_turns_and_images() {
        let mut request = Request::new("sys").user_with_png(&[1, 2, 3], "read this");
        request.messages.push(json!({"role": "assistant", "content": [{"type": "tool_use", "id": "t1", "name": "stock", "input": {"sku": "A"}}]}));
        request.messages.push(json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t1", "content": "12"}]}));
        let body = Ollama::from_env().body(&request);
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[1]["images"][0], base64(&[1, 2, 3]));
        assert_eq!(messages[2]["tool_calls"][0]["function"]["name"], "stock");
        assert_eq!(messages[3]["role"], "tool");
        assert_eq!(messages[3]["tool_name"], "stock");
        assert_eq!(body["model"], DEFAULT_OLLAMA_VISION_MODEL);
    }

    #[test]
    fn ollama_response_becomes_claude_blocks() {
        let value = json!({"model": "qwen3", "message": {"content": "<think>x</think>ok", "tool_calls": [{"function": {"name": "stock", "arguments": {"sku": "A"}}}]}});
        let response = parse_ollama(&value);
        assert_eq!(response.text(), "ok");
        assert_eq!(response.stop, Stop::ToolUse);
        assert_eq!(response.raw_content[1]["type"], "tool_use");
    }

    #[test]
    fn json_is_found_inside_fences_and_checked() {
        let schema = json!({"type": "object", "properties": {"n": {"type": "integer"}}, "required": ["n"], "additionalProperties": false});
        let llm = Scripted::new()
            .text("```json\n{\"n\": 3}\n```")
            .json(json!({"n": "three"}));
        assert_eq!(ask_json(&llm, "s", "u", &schema).unwrap()["n"], 3);
        assert!(matches!(
            ask_json(&llm, "s", "u", &schema),
            Err(Error::Invalid(_))
        ));
    }

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }
}
