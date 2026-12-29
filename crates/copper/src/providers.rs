//! AI providers: what an agent thinks with. They belong to a device, and are added on it
//! (discussion 2026-12-29, 10.1–10.4): Claude Code, when it is installed here, and local
//! servers that speak OpenAI's chat API (llama.cpp, Ollama…). What a local server reads
//! stays on this device. Nothing here goes into the backup; no keys are kept.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::feed::llm::{self, Answer};
use crate::feed::{Role, Usage};

pub const CLAUDE: &str = "claude";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    /// `claude`, or a local server's name (`qwen`).
    pub id: String,
    /// A local server's address; empty for Claude Code.
    #[serde(default)]
    pub address: String,
    /// The model it runs, for a local server.
    #[serde(default)]
    pub model: String,
}

impl Provider {
    pub fn claude() -> Provider {
        Provider { id: CLAUDE.into(), ..Default::default() }
    }

    pub fn is_local(&self) -> bool {
        !self.address.is_empty()
    }

    pub fn name(&self) -> String {
        if self.is_local() {
            self.id.clone()
        } else {
            "Claude Code".into()
        }
    }

    /// Can it search and read the web on its own?
    pub fn reads_web(&self) -> bool {
        !self.is_local()
    }

    /// The models to choose from.
    pub fn models(&self) -> Vec<String> {
        if self.is_local() {
            vec![self.model.clone()]
        } else {
            crate::feed::MODELS.iter().map(|m| m.to_string()).collect()
        }
    }
}

fn path() -> PathBuf {
    crate::feed::dir().parent().map(|d| d.join("providers.json")).unwrap_or_default()
}

/// The local servers added here.
fn locals() -> Vec<Provider> {
    std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(v: &[Provider]) -> Result<()> {
    let p = path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v)?)?;
    Ok(std::fs::rename(tmp, p)?)
}

/// This device's providers: Claude Code when it is here, then the local servers. Runs
/// `claude --version`: off the UI thread.
pub fn list() -> Vec<Provider> {
    llm::available().then(Provider::claude).into_iter().chain(locals()).collect()
}

pub fn find(id: &str) -> Option<Provider> {
    if id == CLAUDE || id.is_empty() {
        return Some(Provider::claude());
    }
    locals().into_iter().find(|p| p.id == id)
}

/// `127.0.0.1:8080/v1/` → `http://127.0.0.1:8080`.
pub fn address(text: &str) -> Result<String> {
    let t = text.trim().trim_end_matches('/').trim_end_matches("/v1").trim_end_matches('/');
    let t = if t.contains("://") { t.to_owned() } else { format!("http://{t}") };
    let host = t.strip_prefix("http://").or_else(|| t.strip_prefix("https://")).unwrap_or("");
    if host.is_empty() || host.contains(char::is_whitespace) || host.contains('@') {
        bail!("an address looks like http://127.0.0.1:8080");
    }
    Ok(t)
}

fn http(url: &str, body: Option<&Value>, seconds: u32) -> Result<Value> {
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "--max-time", &seconds.to_string(), "-H", "Content-Type: application/json"]);
    if body.is_some() {
        cmd.args(["--data-binary", "@-"]);
    }
    let mut child = cmd.arg("--").arg(url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("curl is not installed")?;
    if let (Some(mut i), Some(b)) = (child.stdin.take(), body) {
        i.write_all(b.to_string().as_bytes())?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!("no answer from {url} ({})", String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: "));
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| anyhow!("{url} did not answer with JSON"))?;
    if let Some(e) = v.get("error").filter(|e| !e.is_null()) {
        bail!("{}", e["message"].as_str().or(e.as_str()).unwrap_or("the server answered with an error"));
    }
    Ok(v)
}

/// The models a local server offers.
pub fn models(address: &str) -> Result<Vec<String>> {
    let v = http(&format!("{address}/v1/models"), None, 8)?;
    let m: Vec<String> = v["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(str::to_owned)).collect();
    if m.is_empty() {
        bail!("{address} offers no models");
    }
    Ok(m)
}

/// A short name for a model: `/models/Qwen3-8B-Q4_K_M.gguf` → `qwen3-8b-q4_k_m`.
fn short(model: &str) -> String {
    let base = model.rsplit('/').next().unwrap_or(model).trim_end_matches(".gguf").to_lowercase();
    base.chars().take(40).collect()
}

/// Try a server with a test question; the seconds it took. Blocks.
pub fn test(p: &Provider) -> Result<f32> {
    let t = Instant::now();
    let schema = json!({"type":"object","properties":{"answer":{"type":"integer"}},"required":["answer"]});
    let a = call(p, &p.model, "Answer only through the requested JSON.", "What is 2 + 3?", &schema, false, Role::Chat)?;
    if a.value["answer"].as_i64() != Some(5) {
        bail!("it answered, but wrongly ({})", a.value);
    }
    Ok(t.elapsed().as_secs_f32())
}

/// Add a local server once it answered a test question: it, and the seconds it took.
pub fn add(address_text: &str, model: &str) -> Result<(Provider, f32)> {
    let address = address(address_text)?;
    let offered = models(&address)?;
    let model = match model {
        "" => offered[0].clone(),
        m => offered.iter().find(|o| *o == m || short(o) == m).cloned().ok_or_else(|| anyhow!("no model {m} there: it offers {}", offered.join(", ")))?,
    };
    let mut v = locals();
    v.retain(|p| !(p.address == address && p.model == model));
    let base = short(&model);
    let mut id = base.clone();
    let mut n = 2;
    while id == CLAUDE || v.iter().any(|p| p.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    let p = Provider { id, address, model };
    let took = test(&p)?;
    v.push(p.clone());
    save(&v)?;
    Ok((p, took))
}

pub fn remove(id: &str) -> Result<()> {
    let mut v = locals();
    let n = v.len();
    v.retain(|p| p.id != id);
    if v.len() == n {
        bail!("no local server named {id} here");
    }
    save(&v)
}

/// One question to `p`: `system` its rules, the answer shaped by `schema`. `web` lets it
/// search and read pages, when it can. Blocks.
pub fn call(p: &Provider, model: &str, system: &str, prompt: &str, schema: &Value, web: bool, role: Role) -> Result<Answer> {
    if !p.is_local() {
        return llm::call_as(role, model, system, prompt, schema, web);
    }
    let model = if model.is_empty() { &p.model } else { model };
    let system = format!("{system}\nAnswer with one JSON object that follows this schema, and nothing else: {schema}");
    let v = http(
        &format!("{}/v1/chat/completions", p.address),
        Some(&json!({
            "model": model,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": prompt}],
            "response_format": {"type": "json_schema", "json_schema": {"name": "answer", "strict": true, "schema": schema}},
            "stream": false,
        })),
        600,
    )?;
    let text = v["choices"][0]["message"]["content"].as_str().unwrap_or_default();
    let value = json_in(text).ok_or_else(|| anyhow!("{} answered outside the schema", p.name()))?;
    Ok(Answer {
        value,
        usage: Usage {
            at: crate::feed::now(),
            channel: String::new(),
            role: role.name().into(),
            model: p.id.clone(),
            input: v["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
            output: v["usage"]["completion_tokens"].as_u64().unwrap_or(0),
            cost: 0.,
        },
    })
}

/// The JSON object in a local model's text: some think aloud or fence it.
fn json_in(text: &str) -> Option<Value> {
    let text = text.rsplit("</think>").next().unwrap_or(text);
    let (a, b) = (text.find('{')?, text.rfind('}')?);
    serde_json::from_str::<Value>(text.get(a..=b)?).ok().filter(Value::is_object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_cleaned() {
        assert_eq!(address("127.0.0.1:8080/v1/").unwrap(), "http://127.0.0.1:8080");
        assert_eq!(address(" https://ai.local ").unwrap(), "https://ai.local");
        assert!(address("").is_err());
        assert!(address("two words").is_err());
        assert!(address("http://user:secret@host").is_err());
    }

    #[test]
    fn json_is_found_in_what_local_models_say() {
        assert_eq!(json_in("<think>{hm}</think>```json\n{\"a\":1}\n```").unwrap()["a"], 1);
        assert!(json_in("no json").is_none());
        assert_eq!(short("/models/Qwen3-8B-Q4.gguf"), "qwen3-8b-q4");
    }

    #[test]
    fn a_local_server_answers() {
        // A server that speaks just enough of the API.
        use std::io::{BufRead, BufReader, Read};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for s in l.incoming().take(2) {
                let mut s = s.unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut first, mut len) = (String::new(), 0usize);
                r.read_line(&mut first).unwrap();
                loop {
                    let mut h = String::new();
                    r.read_line(&mut h).unwrap();
                    if let Some(n) = h.to_lowercase().strip_prefix("content-length:") {
                        len = n.trim().parse().unwrap();
                    }
                    if h.trim().is_empty() {
                        break;
                    }
                }
                let mut b = vec![0; len];
                r.read_exact(&mut b).unwrap();
                let body = if first.contains("/v1/models") {
                    json!({"data":[{"id":"qwen"}]})
                } else {
                    assert_eq!(serde_json::from_slice::<Value>(&b).unwrap()["model"], "qwen");
                    json!({"choices":[{"message":{"content":"{\"answer\":5}"}}],"usage":{"prompt_tokens":7,"completion_tokens":2}})
                }
                .to_string();
                write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        assert_eq!(models(&addr).unwrap(), vec!["qwen".to_owned()]);
        let p = Provider { id: "qwen".into(), address: addr, model: "qwen".into() };
        assert!(test(&p).unwrap() < 8.);
    }
}
