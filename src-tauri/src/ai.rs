//! The AI assistant: provider presets, model lists and streamed chat replies.
//!
//! Every request is made here rather than in the webview, so API keys stay in the OS
//! keychain and in this process, and the Content Security Policy stays strict.
//! Two wire formats cover all presets: OpenAI's chat completions (OpenAI, Gemini's
//! OpenAI endpoint, OpenRouter, Mistral, Groq, DeepSeek, xAI, Ollama, LM Studio and any
//! compatible server) and Anthropic's messages API.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::ipc::Channel;

use crate::error::{Error, Result};

const KEYRING_SERVICE: &str = "Grafit";
const ANTHROPIC_VERSION: &str = "2023-06-01";
/// A long answer from a slow model can take minutes; this bounds a stuck stream.
const CHAT_TIMEOUT_SECS: u64 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wire {
    Openai,
    Anthropic,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub wire: Wire,
    /// Empty for a server the user names.
    pub base_url: &'static str,
    /// The user may change the address (local and self-hosted servers).
    pub custom_url: bool,
    /// `false` when the server usually runs without a key.
    pub needs_key: bool,
    /// Where to create a key.
    pub key_url: Option<&'static str>,
}

const PRESETS: &[Preset] = &[
    Preset {
        id: "openai",
        label: "OpenAI",
        wire: Wire::Openai,
        base_url: "https://api.openai.com/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://platform.openai.com/api-keys"),
    },
    Preset {
        id: "anthropic",
        label: "Anthropic",
        wire: Wire::Anthropic,
        base_url: "https://api.anthropic.com/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://console.anthropic.com/settings/keys"),
    },
    Preset {
        id: "gemini",
        label: "Google Gemini",
        wire: Wire::Openai,
        base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://aistudio.google.com/apikey"),
    },
    Preset {
        id: "openrouter",
        label: "OpenRouter",
        wire: Wire::Openai,
        base_url: "https://openrouter.ai/api/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://openrouter.ai/keys"),
    },
    Preset {
        id: "mistral",
        label: "Mistral",
        wire: Wire::Openai,
        base_url: "https://api.mistral.ai/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://console.mistral.ai/api-keys"),
    },
    Preset {
        id: "groq",
        label: "Groq",
        wire: Wire::Openai,
        base_url: "https://api.groq.com/openai/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://console.groq.com/keys"),
    },
    Preset {
        id: "deepseek",
        label: "DeepSeek",
        wire: Wire::Openai,
        base_url: "https://api.deepseek.com/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://platform.deepseek.com/api_keys"),
    },
    Preset {
        id: "xai",
        label: "xAI",
        wire: Wire::Openai,
        base_url: "https://api.x.ai/v1",
        custom_url: false,
        needs_key: true,
        key_url: Some("https://console.x.ai"),
    },
    Preset {
        id: "ollama",
        label: "Ollama",
        wire: Wire::Openai,
        base_url: "http://localhost:11434/v1",
        custom_url: true,
        needs_key: false,
        key_url: None,
    },
    Preset {
        id: "lmstudio",
        label: "LM Studio",
        wire: Wire::Openai,
        base_url: "http://localhost:1234/v1",
        custom_url: true,
        needs_key: false,
        key_url: None,
    },
    Preset {
        id: "compatible",
        label: "OpenAI-compatible",
        wire: Wire::Openai,
        base_url: "",
        custom_url: true,
        needs_key: false,
        key_url: None,
    },
];

pub fn preset(id: &str) -> Result<&'static Preset> {
    PRESETS
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| Error::Other(format!("Unknown AI provider: {id}")))
}

/// The address requests go to. A fixed preset ignores what the UI sends, so a page
/// script cannot point a stored key at another server.
fn base_url(p: &Preset, custom: Option<&str>) -> Result<String> {
    let url = match custom.map(str::trim).filter(|u| !u.is_empty()) {
        Some(u) if p.custom_url => u,
        _ => p.base_url,
    };
    let url = url.trim_end_matches('/');
    if url.is_empty() {
        return Err(Error::Other(
            "Enter the server address, for example http://localhost:8080/v1.".into(),
        ));
    }
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(Error::Other(
            "The server address must start with https:// or http://.".into(),
        ));
    }
    Ok(url.to_string())
}

/// Keys never travel in clear text, except to this computer.
fn key_allowed(url: &str) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    let host = url
        .trim_start_matches("http://")
        .split(['/', '?'])
        .next()
        .unwrap_or("");
    let host = host.rsplit_once(':').map_or(host, |(h, _)| h);
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

// ---------- keys ----------

fn entry(provider: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, &format!("ai:{provider}"))
        .map_err(|e| Error::Other(e.to_string()))
}

fn key(provider: &str) -> Option<String> {
    entry(provider)
        .ok()?
        .get_password()
        .ok()
        .filter(|k| !k.is_empty())
}

#[tauri::command]
pub fn ai_presets() -> Vec<Preset> {
    PRESETS.to_vec()
}

#[tauri::command]
pub async fn ai_key_status(provider: String) -> Result<bool> {
    preset(&provider)?;
    tauri::async_runtime::spawn_blocking(move || key(&provider).is_some())
        .await
        .map_err(|e| Error::Other(e.to_string()))
}

#[tauri::command]
pub async fn ai_key_set(provider: String, key: Option<String>) -> Result<()> {
    preset(&provider)?;
    tauri::async_runtime::spawn_blocking(move || {
        let e = entry(&provider)?;
        match key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()) {
            Some(k) => e.set_password(&k).map_err(|e| Error::Other(e.to_string())),
            None => {
                let _ = e.delete_credential();
                Ok(())
            }
        }
    })
    .await
    .map_err(|e| Error::Other(e.to_string()))?
}

// ---------- HTTP ----------

struct Conn {
    preset: &'static Preset,
    base: String,
    key: Option<String>,
}

impl Conn {
    fn new(provider: &str, custom: Option<&str>, key: Option<String>) -> Result<Self> {
        let preset = preset(provider)?;
        let base = base_url(preset, custom)?;
        if key.is_some() && !key_allowed(&base) {
            return Err(Error::Other(
                "A key is only sent over https:// or to this computer. Use an https:// address."
                    .into(),
            ));
        }
        if key.is_none() && preset.needs_key {
            return Err(Error::Other(format!(
                "Paste your {} key in Settings → AI.",
                preset.label
            )));
        }
        Ok(Conn { preset, base, key })
    }

    fn request(
        &self,
        client: &reqwest::Client,
        method: reqwest::Method,
        path: &str,
    ) -> reqwest::RequestBuilder {
        let mut r = client
            .request(method, format!("{}{path}", self.base))
            .header("Accept", "application/json");
        match self.preset.wire {
            Wire::Anthropic => {
                r = r.header("anthropic-version", ANTHROPIC_VERSION);
                if let Some(k) = &self.key {
                    r = r.header("x-api-key", k);
                }
            }
            Wire::Openai => {
                if let Some(k) = &self.key {
                    r = r.bearer_auth(k);
                }
                if self.preset.id == "openrouter" {
                    r = r.header("X-Title", "Grafit").header(
                        "HTTP-Referer",
                        "https://github.com/ZeroDaylight0/github-GUI",
                    );
                }
            }
        }
        r
    }

    fn unreachable(&self, e: reqwest::Error) -> Error {
        if e.is_timeout() {
            return Error::Other(format!("{} took too long to answer.", self.preset.label));
        }
        if e.is_connect() && !self.preset.needs_key {
            return Error::Other(format!(
                "Could not reach {} at {}. Is it running?",
                self.preset.label, self.base
            ));
        }
        Error::Other(format!("Could not reach {}: {e}", self.preset.label))
    }

    async fn fail(&self, resp: reqwest::Response) -> Error {
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        error_for(self.preset.label, status, &text)
    }
}

/// A plain sentence for an error answer.
fn error_for(label: &str, status: u16, body: &str) -> Error {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let msg = v["error"]["message"]
        .as_str()
        .or(v["error"].as_str())
        .or(v["message"].as_str())
        .or(v[0]["error"]["message"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| body.chars().take(300).collect());
    let msg = msg.trim();
    let text = match status {
        401 | 403 => format!("{label} rejected the key. Check it in Settings → AI. {msg}"),
        404 => format!("{label} does not know this model or address. {msg}"),
        429 => format!("{label}: rate limit or quota reached. Try again later. {msg}"),
        500..=599 => format!("{label} is having trouble ({status}). {msg}"),
        _ => format!("{label} answered {status}. {msg}"),
    };
    Error::Other(text.trim().to_string())
}

// ---------- models ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: String,
    pub name: String,
    /// Context window in tokens, when the server says.
    pub context: Option<u64>,
}

/// Models that cannot chat: embeddings, speech, images, moderation.
fn chat_model(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    const SKIP: &[&str] = &[
        "embed",
        "whisper",
        "tts",
        "dall-e",
        "moderation",
        "transcribe",
        "imagen",
        "image-",
        "-image",
        "aqa",
        "realtime",
        "audio",
        "davinci",
        "babbage",
        "guard",
        "veo-",
    ];
    !SKIP.iter().any(|s| id.contains(s))
}

fn parse_models(wire: Wire, v: &Value) -> Vec<Model> {
    let empty = vec![];
    let list = v["data"]
        .as_array()
        .or(v["models"].as_array())
        .or(v.as_array())
        .unwrap_or(&empty);
    let mut out: Vec<(i64, Model)> = list
        .iter()
        .filter_map(|m| {
            let raw = m["id"].as_str().or(m["name"].as_str())?;
            let id = raw.strip_prefix("models/").unwrap_or(raw).to_string();
            if !chat_model(&id) {
                return None;
            }
            let name = m["display_name"]
                .as_str()
                .or(m["displayName"].as_str())
                .or(m["name"].as_str().filter(|n| !n.starts_with("models/")))
                .unwrap_or(&id)
                .to_string();
            let created = match wire {
                Wire::Anthropic => m["created_at"]
                    .as_str()
                    .and_then(|s| s.get(..10))
                    .map(|d| d.replace('-', "").parse::<i64>().unwrap_or(0))
                    .unwrap_or(0),
                Wire::Openai => m["created"].as_i64().unwrap_or(0),
            };
            let context = m["context_length"]
                .as_u64()
                .or(m["context_window"].as_u64())
                .or(m["inputTokenLimit"].as_u64());
            Some((created, Model { id, name, context }))
        })
        .collect();
    // Newest first; servers without dates keep a stable alphabetical order.
    out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    out.dedup_by(|a, b| a.1.id == b.1.id);
    out.into_iter().map(|(_, m)| m).collect()
}

#[tauri::command]
pub async fn ai_models(provider: String, base_url: Option<String>) -> Result<Vec<Model>> {
    let k = {
        let p = provider.clone();
        tauri::async_runtime::spawn_blocking(move || key(&p))
            .await
            .map_err(|e| Error::Other(e.to_string()))?
    };
    let conn = Conn::new(&provider, base_url.as_deref(), k)?;
    let client = crate::net::client(20)?;
    let path = match conn.preset.wire {
        Wire::Anthropic => "/models?limit=1000",
        Wire::Openai => "/models",
    };
    let resp = conn
        .request(&client, reqwest::Method::GET, path)
        .send()
        .await
        .map_err(|e| conn.unreachable(e))?;
    if !resp.status().is_success() {
        return Err(conn.fail(resp).await);
    }
    let v: Value = resp
        .json()
        .await
        .map_err(|e| Error::Other(format!("Unexpected model list: {e}")))?;
    Ok(parse_models(conn.preset.wire, &v))
}

// ---------- chat ----------

#[derive(Debug, Clone, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatRequest {
    pub provider: String,
    pub base_url: Option<String>,
    pub model: String,
    pub system: Option<String>,
    pub messages: Vec<Message>,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum ChatEvent {
    /// Part of the answer.
    Text {
        text: String,
    },
    /// Part of the model's visible reasoning, for models that share it.
    Reasoning {
        text: String,
    },
    Done {
        stopped: bool,
        input_tokens: Option<u64>,
        output_tokens: Option<u64>,
    },
    Error {
        message: String,
    },
}

/// Splits a server-sent event stream into `data:` payloads.
#[derive(Default)]
struct Sse {
    buf: Vec<u8>,
}

impl Sse {
    fn push(&mut self, chunk: &[u8]) -> Vec<String> {
        self.buf.extend_from_slice(chunk);
        let mut out = vec![];
        while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.buf.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(d) = line.strip_prefix("data:") {
                out.push(d.trim_start().to_string());
            }
        }
        out
    }
}

#[derive(Default)]
struct Usage {
    input: Option<u64>,
    output: Option<u64>,
}

/// Events in one `data:` payload. `Err` carries an error the server sent mid-stream.
fn parse_data(
    wire: Wire,
    data: &str,
    usage: &mut Usage,
) -> std::result::Result<Vec<ChatEvent>, String> {
    if data == "[DONE]" {
        return Ok(vec![]);
    }
    let Ok(v) = serde_json::from_str::<Value>(data) else {
        return Ok(vec![]);
    };
    if let Some(e) = v.get("error").filter(|e| !e.is_null()) {
        return Err(e["message"]
            .as_str()
            .or(e.as_str())
            .unwrap_or("The server reported an error")
            .to_string());
    }
    let mut out = vec![];
    match wire {
        Wire::Openai => {
            let d = &v["choices"][0]["delta"];
            for (field, reasoning) in [
                ("reasoning_content", true),
                ("reasoning", true),
                ("content", false),
            ] {
                if let Some(t) = d[field].as_str().filter(|t| !t.is_empty()) {
                    let text = t.to_string();
                    out.push(if reasoning {
                        ChatEvent::Reasoning { text }
                    } else {
                        ChatEvent::Text { text }
                    });
                }
            }
            if let Some(u) = v.get("usage").filter(|u| u.is_object()) {
                usage.input = u["prompt_tokens"].as_u64().or(usage.input);
                usage.output = u["completion_tokens"].as_u64().or(usage.output);
            }
        }
        Wire::Anthropic => match v["type"].as_str() {
            Some("content_block_delta") => {
                let d = &v["delta"];
                match d["type"].as_str() {
                    Some("text_delta") => out.push(ChatEvent::Text {
                        text: d["text"].as_str().unwrap_or("").to_string(),
                    }),
                    Some("thinking_delta") => out.push(ChatEvent::Reasoning {
                        text: d["thinking"].as_str().unwrap_or("").to_string(),
                    }),
                    _ => {}
                }
            }
            Some("message_start") => {
                usage.input = v["message"]["usage"]["input_tokens"].as_u64();
            }
            Some("message_delta") => {
                usage.output = v["usage"]["output_tokens"].as_u64().or(usage.output);
            }
            _ => {}
        },
    }
    Ok(out)
}

fn body(wire: Wire, req: &ChatRequest) -> Value {
    let messages: Vec<Value> = req
        .messages
        .iter()
        .filter(|m| m.role == "user" || m.role == "assistant")
        .map(|m| json!({ "role": m.role, "content": m.content }))
        .collect();
    let system = req.system.as_deref().filter(|s| !s.trim().is_empty());
    match wire {
        Wire::Anthropic => {
            let mut b = json!({
                "model": req.model,
                "max_tokens": req.max_tokens.unwrap_or(4096),
                "messages": messages,
                "stream": true,
            });
            if let Some(s) = system {
                b["system"] = json!(s);
            }
            b
        }
        Wire::Openai => {
            let mut all = vec![];
            if let Some(s) = system {
                all.push(json!({ "role": "system", "content": s }));
            }
            all.extend(messages);
            let mut b = json!({ "model": req.model, "messages": all, "stream": true });
            if let Some(m) = req.max_tokens {
                b["max_tokens"] = json!(m);
            }
            b
        }
    }
}

/// Streams one answer, calling `on` for every event. Returns after `Done` or `Error`.
async fn stream_chat(req: ChatRequest, key: Option<String>, mut on: impl FnMut(ChatEvent)) {
    let res: Result<Usage> = async {
        if req.model.trim().is_empty() {
            return Err(Error::Other("Choose a model in Settings → AI.".into()));
        }
        let conn = Conn::new(&req.provider, req.base_url.as_deref(), key)?;
        let client = crate::net::client(CHAT_TIMEOUT_SECS)?;
        let path = match conn.preset.wire {
            Wire::Anthropic => "/messages",
            Wire::Openai => "/chat/completions",
        };
        let mut resp = conn
            .request(&client, reqwest::Method::POST, path)
            .header("Accept", "text/event-stream")
            .json(&body(conn.preset.wire, &req))
            .send()
            .await
            .map_err(|e| conn.unreachable(e))?;
        if !resp.status().is_success() {
            return Err(conn.fail(resp).await);
        }
        let mut sse = Sse::default();
        let mut usage = Usage::default();
        while let Some(chunk) = resp.chunk().await.map_err(|e| conn.unreachable(e))? {
            for data in sse.push(&chunk) {
                for ev in parse_data(conn.preset.wire, &data, &mut usage).map_err(Error::Other)? {
                    on(ev);
                }
            }
        }
        Ok(usage)
    }
    .await;
    on(match res {
        Ok(u) => ChatEvent::Done {
            stopped: false,
            input_tokens: u.input,
            output_tokens: u.output,
        },
        Err(e) => ChatEvent::Error {
            message: e.to_string(),
        },
    });
}

type Stops = Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>;

fn stops() -> &'static Stops {
    static S: OnceLock<Stops> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// Streams an answer into `on_event`. Resolves when the answer is complete or stopped.
#[tauri::command]
pub async fn ai_chat(id: String, request: ChatRequest, on_event: Channel<ChatEvent>) -> Result<()> {
    let k = {
        let p = request.provider.clone();
        tauri::async_runtime::spawn_blocking(move || key(&p))
            .await
            .map_err(|e| Error::Other(e.to_string()))?
    };
    let (tx, rx) = tokio::sync::oneshot::channel();
    stops().lock().unwrap().insert(id.clone(), tx);
    let events = on_event.clone();
    tokio::select! {
        _ = stream_chat(request, k, |ev| {
            let _ = events.send(ev);
        }) => {}
        _ = rx => {
            let _ = on_event.send(ChatEvent::Done { stopped: true, input_tokens: None, output_tokens: None });
        }
    }
    stops().lock().unwrap().remove(&id);
    Ok(())
}

/// Stops an answer that is still streaming; the request is dropped mid-flight.
#[tauri::command]
pub fn ai_cancel(id: String) {
    if let Some(tx) = stops().lock().unwrap().remove(&id) {
        let _ = tx.send(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn fixed_presets_ignore_a_custom_address() {
        let openai = preset("openai").unwrap();
        assert_eq!(
            base_url(openai, Some("https://evil.example/v1")).unwrap(),
            "https://api.openai.com/v1"
        );
        let ollama = preset("ollama").unwrap();
        assert_eq!(
            base_url(ollama, Some("http://gpu-box:11434/v1/")).unwrap(),
            "http://gpu-box:11434/v1"
        );
        assert!(base_url(preset("compatible").unwrap(), None).is_err());
        assert!(base_url(preset("compatible").unwrap(), Some("ftp://x")).is_err());
    }

    #[test]
    fn keys_only_go_over_https_or_to_this_computer() {
        assert!(key_allowed("https://api.example.com/v1"));
        assert!(key_allowed("http://localhost:11434/v1"));
        assert!(key_allowed("http://127.0.0.1:8080"));
        assert!(!key_allowed("http://gpu-box:11434/v1"));
        assert!(!key_allowed("http://localhost.evil.com/v1"));
        assert!(Conn::new("compatible", Some("http://10.0.0.5/v1"), Some("k".into())).is_err());
        assert!(Conn::new("compatible", Some("http://10.0.0.5/v1"), None).is_ok());
        assert!(Conn::new("openai", None, None).is_err());
    }

    #[test]
    fn sse_lines_split_across_chunks() {
        let mut s = Sse::default();
        assert!(s.push(b"data: {\"a\"").is_empty());
        assert_eq!(
            s.push(b":1}\r\n\r\nevent: x\ndata: [DONE]\n"),
            vec!["{\"a\":1}", "[DONE]"]
        );
    }

    #[test]
    fn openai_and_anthropic_deltas() {
        let mut u = Usage::default();
        let ev = parse_data(
            Wire::Openai,
            r#"{"choices":[{"delta":{"reasoning_content":"hm","content":"Hi"}}]}"#,
            &mut u,
        )
        .unwrap();
        assert_eq!(
            ev,
            vec![
                ChatEvent::Reasoning { text: "hm".into() },
                ChatEvent::Text { text: "Hi".into() }
            ]
        );
        parse_data(
            Wire::Openai,
            r#"{"choices":[],"usage":{"prompt_tokens":5,"completion_tokens":7}}"#,
            &mut u,
        )
        .unwrap();
        assert_eq!((u.input, u.output), (Some(5), Some(7)));

        let mut u = Usage::default();
        let ev = parse_data(
            Wire::Anthropic,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#,
            &mut u,
        )
        .unwrap();
        assert_eq!(
            ev,
            vec![ChatEvent::Text {
                text: "Hello".into()
            }]
        );
        let err = parse_data(
            Wire::Anthropic,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            &mut u,
        );
        assert_eq!(err, Err("Overloaded".into()));
    }

    #[test]
    fn model_lists_from_each_api() {
        let openai = json!({"data":[
            {"id":"gpt-old","created":1},
            {"id":"text-embedding-3-small","created":9},
            {"id":"gpt-new","created":5},
            {"id":"whisper-1","created":3}
        ]});
        let ids: Vec<_> = parse_models(Wire::Openai, &openai)
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, vec!["gpt-new", "gpt-old"]);

        let gemini =
            json!({"data":[{"id":"models/gemini-pro"},{"id":"models/text-embedding-004"}]});
        assert_eq!(parse_models(Wire::Openai, &gemini)[0].id, "gemini-pro");

        let anthropic = json!({"data":[
            {"id":"claude-a","display_name":"Model A","created_at":"2024-01-01T00:00:00Z"},
            {"id":"claude-b","display_name":"Model B","created_at":"2025-06-01T00:00:00Z"}
        ]});
        let m = parse_models(Wire::Anthropic, &anthropic);
        assert_eq!(
            (m[0].id.as_str(), m[0].name.as_str()),
            ("claude-b", "Model B")
        );

        let openrouter = json!({"data":[{"id":"x/y","name":"X: Y","context_length":128000}]});
        assert_eq!(
            parse_models(Wire::Openai, &openrouter)[0].context,
            Some(128000)
        );
    }

    #[test]
    fn error_answers_read_as_sentences() {
        let e = error_for(
            "OpenAI",
            401,
            r#"{"error":{"message":"Incorrect API key"}}"#,
        );
        assert!(e.to_string().contains("rejected the key"));
        assert!(e.to_string().contains("Incorrect API key"));
        let e = error_for(
            "Gemini",
            400,
            r#"[{"error":{"message":"API key not valid"}}]"#,
        );
        assert!(e.to_string().contains("API key not valid"));
    }

    /// A tiny server that answers one request with a canned SSE stream.
    fn serve_once(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/v1", l.local_addr().unwrap().port());
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut req = vec![0u8; 65536];
            let mut got = 0;
            // Read headers and the JSON body (small).
            loop {
                let n = s.read(&mut req[got..]).unwrap();
                got += n;
                let text = String::from_utf8_lossy(&req[..got]).to_string();
                if let Some(i) = text.find("\r\n\r\n") {
                    let len = text[..i]
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    if got >= i + 4 + len {
                        break;
                    }
                }
                if n == 0 {
                    break;
                }
            }
            let head =
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
            s.write_all(head.as_bytes()).unwrap();
            for part in answer.split_inclusive("\n\n") {
                s.write_all(part.as_bytes()).unwrap();
                s.flush().unwrap();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            String::from_utf8_lossy(&req[..got]).to_string()
        });
        (url, h)
    }

    #[test]
    fn streams_a_reply_from_a_compatible_server() {
        let (url, server) = serve_once(concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\n",
            "data: [DONE]\n\n"
        ));
        let req = ChatRequest {
            provider: "compatible".into(),
            base_url: Some(url),
            model: "local-model".into(),
            system: Some("Be brief".into()),
            messages: vec![Message {
                role: "user".into(),
                content: "Hi".into(),
            }],
            max_tokens: None,
        };
        let mut events = vec![];
        tauri::async_runtime::block_on(stream_chat(req, Some("secret".into()), |e| events.push(e)));
        let text: String = events
            .iter()
            .filter_map(|e| match e {
                ChatEvent::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(text, "Hello");
        assert!(matches!(
            events.last(),
            Some(ChatEvent::Done { stopped: false, .. })
        ));
        let raw = server.join().unwrap();
        assert!(raw.starts_with("POST /v1/chat/completions"));
        assert!(
            raw.to_ascii_lowercase()
                .contains("authorization: bearer secret")
        );
        assert!(raw.contains("\"role\":\"system\""));
        assert!(raw.contains("\"stream\":true"));
    }

    #[test]
    fn a_mid_stream_error_ends_the_reply() {
        let (url, server) = serve_once(concat!(
            "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":3}}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"A\"}}\n\n",
            "data: {\"type\":\"error\",\"error\":{\"message\":\"Overloaded\"}}\n\n"
        ));
        let mut events = vec![];
        let req = ChatRequest {
            provider: "compatible".into(),
            base_url: Some(url),
            model: "m".into(),
            system: None,
            messages: vec![],
            max_tokens: None,
        };
        tauri::async_runtime::block_on(stream_chat(req, None, |e| events.push(e)));
        server.join().unwrap();
        // The compatible preset reads OpenAI deltas; the error event still ends the reply.
        assert_eq!(
            events.last(),
            Some(&ChatEvent::Error {
                message: "Overloaded".into()
            })
        );
    }
}
