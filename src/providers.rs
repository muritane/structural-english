//! Configured HTTP calls. Provider output is evidence, not a resolved fact.
use reqwest::{blocking::{Client, multipart}, header::{HeaderName, HeaderValue}, Method, Url};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, fs, io::Read, path::{Path, PathBuf}, process::{Child, Command, Stdio}, time::Duration};

pub const DEFAULT_PATH: &str = "config/providers.toml";
const MAX_INPUT: u64 = 32 * 1024 * 1024;
const MAX_RESPONSE: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input { None, Text, File }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Encoding { None, Raw, Json, Multipart }

fn timeout() -> u64 { 120 }
fn field() -> String { "input".into() }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Launch {
    pub windows: String,
    pub unix: String,
    pub working_dir: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub id: String,
    pub description: String,
    pub url: String,
    pub method: String,
    pub input: Input,
    pub encoding: Encoding,
    pub content_type: Option<String>,
    #[serde(default = "field")]
    pub input_field: String,
    #[serde(default)]
    pub fields: BTreeMap<String, toml::Value>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub header_env: BTreeMap<String, String>,
    pub bearer_env: Option<String>,
    pub text_pointer: Option<String>,
    #[serde(default = "timeout")]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub allow_insecure_http: bool,
    pub health_path: Option<String>,
    pub service: Option<String>,
    #[serde(default)]
    pub response_fields: BTreeMap<String, String>,
    pub launch: Option<Launch>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config { schema: u32, providers: Vec<Provider> }

pub fn parse_config(text: &str) -> Result<Vec<Provider>, String> {
    let c: Config = toml::from_str(text).map_err(|e| e.to_string())?;
    if c.schema != 1 { return Err("Unsupported provider schema".into()); }
    let mut ids = BTreeSet::new();
    for p in &c.providers {
        if p.id.trim().is_empty() || !ids.insert(&p.id) { return Err("Empty or duplicate provider id".into()); }
        p.validate().map_err(|e| format!("{}: {e}", p.id))?;
    }
    Ok(c.providers)
}

pub fn load_config(path: &str) -> Result<Vec<Provider>, String> {
    let data = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    parse_config(&data).map_err(|e| format!("{path}: {e}"))
}

impl Provider {
    fn validate(&self) -> Result<(), String> {
        let url = Url::parse(&self.url).map_err(|_| "Invalid endpoint URL")?;
        if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
            return Err("Do not put credentials or fragments in endpoint URLs".into());
        }
        let loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]" | "::1"));
        if url.scheme() != "https" && !(url.scheme() == "http" && (loopback || self.allow_insecure_http)) {
            return Err("Use HTTPS for remote providers (or explicitly allow insecure HTTP)".into());
        }
        if self.health_path.as_ref().is_some_and(|p| !p.starts_with('/') || p.starts_with("//") || p.contains('?') || p.contains('#')) {
            return Err("health_path must be a same-origin absolute path without query or fragment".into());
        }
        if self.service.is_some() && self.health_path.is_none() {
            return Err("service requires health_path".into());
        }
        if let Some(launch) = &self.launch {
            if !loopback || self.health_path.is_none() || self.service.is_none() {
                return Err("Launch requires a loopback endpoint, health_path and service identity".into());
            }
            if launch.windows.trim().is_empty() || launch.unix.trim().is_empty() || launch.working_dir.trim().is_empty() {
                return Err("Launch needs programs and working directory".into());
            }
        }
        for (pointer, ty) in &self.response_fields {
            if (!pointer.is_empty() && !pointer.starts_with('/')) ||
                !matches!(ty.as_str(), "string" | "array" | "object" | "number" | "boolean" | "null") {
                return Err(format!("Invalid response field contract: {pointer:?} = {ty:?}"));
            }
        }
        if !(1..=600).contains(&self.timeout_seconds) { return Err("Timeout must be 1–600 seconds".into()); }
        if !matches!((self.method.as_str(), self.input, self.encoding),
            ("GET", Input::None, Encoding::None) |
            ("POST", Input::Text, Encoding::Raw | Encoding::Json | Encoding::Multipart) |
            ("POST", Input::File, Encoding::Raw | Encoding::Multipart) |
            ("POST", Input::None, Encoding::None | Encoding::Json)) {
            return Err("Unsupported method/input/encoding combination".into());
        }
        if self.input_field.is_empty() || self.fields.contains_key(&self.input_field) && self.input != Input::None {
            return Err("Missing input_field or conflict with static fields".into());
        }
        if self.encoding == Encoding::Multipart && self.fields.values().any(|v| !v.is_str()) {
            return Err("Multipart static fields must be strings".into());
        }
        if !self.fields.is_empty() && !matches!(self.encoding, Encoding::Json | Encoding::Multipart) {
            return Err("Static fields require JSON or multipart encoding".into());
        }
        if self.text_pointer.as_ref().is_some_and(|s| !s.is_empty() && !s.starts_with('/')) {
            return Err("text_pointer must be a JSON Pointer".into());
        }
        for (name, value) in &self.headers {
            validate_header(name)?;
            HeaderValue::from_str(value).map_err(|_| "Invalid header value")?;
            if name.eq_ignore_ascii_case("authorization") || name.eq_ignore_ascii_case("x-api-key") {
                return Err("Use header_env or bearer_env for credentials".into());
            }
        }
        for name in self.header_env.keys() { validate_header(name)?; }
        if self.bearer_env.is_some() && self.header_env.keys().any(|n| n.eq_ignore_ascii_case("authorization")) {
            return Err("Conflicting authorization settings".into());
        }
        if let Some(value) = &self.content_type {
            HeaderValue::from_str(value).map_err(|_| "Invalid content_type")?;
        }
        Ok(())
    }
}

fn validate_header(name: &str) -> Result<(), String> {
    HeaderName::from_bytes(name.as_bytes()).map_err(|_| "Invalid header name")?;
    if ["host", "content-length", "transfer-encoding", "connection", "content-type"].iter().any(|n| name.eq_ignore_ascii_case(n)) {
        return Err(format!("Reserved header: {name}"));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub enum Payload { None, Text(String), File(String) }

#[derive(Debug)]
pub struct Outcome {
    pub provider: String,
    pub endpoint: String,
    pub input_description: String,
    pub http_status: u16,
    pub response: Value,
    pub text: Option<String>,
    pub mapping_note: Option<String>,
}

fn read_file(path: &str) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path).map_err(|e| format!("Input file: {e}"))?;
    let mut bytes = vec![];
    file.take(MAX_INPUT + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_INPUT { return Err("File exceeds 32 MiB limit".into()); }
    Ok(bytes)
}

/// Start only after explicit user action; no shell, auto-install or remote launch.
/// Paths are resolved relative to the active configuration file and working_dir.
pub fn launch(p: &Provider, config_path: &str) -> Result<(Child, PathBuf), String> {
    p.validate()?;
    let spec = p.launch.as_ref().ok_or("No local launch configured")?;
    let config = fs::canonicalize(config_path).map_err(|e| format!("Config path: {e}"))?;
    let dir = config.parent().ok_or("Missing config parent")?.join(&spec.working_dir);
    let dir = fs::canonicalize(dir).map_err(|e| format!("Working directory: {e}"))?;
    let program = if cfg!(windows) { &spec.windows } else { &spec.unix };
    let path = PathBuf::from(program);
    let executable = if path.components().count() > 1 || path.is_absolute() {
        let path = dir.join(path);
        if !path.is_file() { return Err(format!("Interpreter not installed: {}", path.display())); }
        path
    } else { path };
    if !p.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err("Local launch id must contain ASCII letters, digits, hyphens or underscores".into());
    }
    let logs = dir.join(".provider-logs");
    fs::create_dir_all(&logs).map_err(|e| format!("Log directory: {e}"))?;
    let log_path = logs.join(format!("{}.log", p.id));
    let log = fs::File::create(&log_path).map_err(|e| format!("Provider log: {e}"))?;
    let stderr = log.try_clone().map_err(|e| e.to_string())?;
    let mut command = Command::new(executable);
    command.args(&spec.args).current_dir(dir).stdin(Stdio::null())
        .stdout(Stdio::from(log)).stderr(Stdio::from(stderr));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let child = command.spawn().map_err(|e| format!("Could not start {}: {e}", p.id))?;
    Ok((child, log_path))
}

fn json_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "null", Value::Bool(_) => "boolean", Value::Number(_) => "number",
        Value::String(_) => "string", Value::Array(_) => "array", Value::Object(_) => "object",
    }
}

fn check_response(p: &Provider, value: &Value) -> Result<(), String> {
    for (pointer, expected) in &p.response_fields {
        match value.pointer(pointer) {
            Some(found) if json_type(found) == expected.as_str() => (),
            Some(found) => return Err(format!("Response contract: {pointer} expected {expected}, found {}", json_type(found))),
            None => return Err(format!("Response contract: missing {pointer}")),
        }
    }
    if let Some(pointer) = &p.text_pointer {
        if value.pointer(pointer).and_then(Value::as_str).is_none() {
            return Err(format!("Response contract: text mapping {pointer:?} is missing or not a string"));
        }
    }
    Ok(())
}

#[derive(Debug)]
pub struct HealthReport {
    pub ready: bool,
    pub detail: String,
}

/// A health probe sends no user source or file. For our adapter protocol it
/// also compares the advertised operation with the configured contract.
pub fn probe(p: &Provider) -> Result<HealthReport, String> {
    p.validate()?;
    let path = p.health_path.as_ref().ok_or("No health endpoint configured")?;
    let mut url = Url::parse(&p.url).map_err(|e| e.to_string())?;
    let operation_path = url.path().to_owned();
    url.set_path(path);
    url.set_query(None);
    let mut request = p.clone();
    request.url = url.to_string();
    request.method = "GET".into();
    request.input = Input::None;
    request.encoding = Encoding::None;
    request.content_type = None;
    request.fields.clear();
    request.text_pointer = None;
    request.response_fields.clear();
    request.health_path = None;
    request.service = None;
    request.launch = None;
    request.timeout_seconds = 10;
    let outcome = invoke_raw(&request, Payload::None)?;
    verify_health(p, &operation_path, &outcome.response)
}

fn verify_health(p: &Provider, operation_path: &str, v: &Value) -> Result<HealthReport, String> {
    if let Some(service) = &p.service {
        if v["schema"].as_u64() != Some(1) || v["service"].as_str() != Some(service.as_str()) {
            return Err(format!("Health contract: expected schema 1 and service {service:?}"));
        }
        let contracts = v["contracts"].as_array().ok_or("Health contract: missing contracts array")?;
        let input = match p.input { Input::None => "none", Input::Text => "text", Input::File => "file" };
        let encoding = match p.encoding { Encoding::None => "none", Encoding::Raw => "raw", Encoding::Json => "json", Encoding::Multipart => "multipart" };
        let contract = contracts.iter().find(|c|
            c["path"].as_str() == Some(operation_path) &&
            c["method"].as_str() == Some(p.method.as_str()) &&
            c["input"].as_str() == Some(input) &&
            c["encoding"].as_str() == Some(encoding) &&
            c["content_type"].as_str() == p.content_type.as_deref()
        ).ok_or("Health contract: configured path, method, input, encoding or content type not advertised")?;
        let fields = contract["response_fields"].as_object().ok_or("Health contract: missing response_fields")?;
        for (pointer, expected) in &p.response_fields {
            if fields.get(pointer).and_then(Value::as_str) != Some(expected.as_str()) {
                return Err(format!("Health contract: {pointer} = {expected} not advertised"));
            }
        }
        if let Some(pointer) = &p.text_pointer {
            if fields.get(pointer).and_then(Value::as_str) != Some("string") {
                return Err(format!("Health contract: text mapping {pointer:?} not advertised as string"));
            }
        }
        let ready = v["ready"].as_bool().ok_or("Health contract: missing ready boolean")?;
        let detail = if ready { "Reachable; advertised contract matches; dependency checks passed".into() }
            else { format!("Not ready: {}", v["problems"]) };
        Ok(HealthReport { ready, detail })
    } else {
        Ok(HealthReport { ready: true, detail: "Health endpoint returned JSON; operation contract not advertised or verified".into() })
    }
}

pub fn invoke(p: &Provider, payload: Payload) -> Result<Outcome, String> {
    p.validate()?;
    if p.health_path.is_some() {
        let report = probe(p)?;
        if !report.ready { return Err(report.detail); }
    }
    let outcome = invoke_raw(p, payload)?;
    check_response(p, &outcome.response)?;
    Ok(outcome)
}

fn invoke_raw(p: &Provider, payload: Payload) -> Result<Outcome, String> {
    p.validate()?;
    let input_description = match (&payload, p.input) {
        (Payload::None, Input::None) => "No input".into(),
        (Payload::Text(t), Input::Text) => {
            if t.len() as u64 > MAX_INPUT { return Err("Text exceeds 32 MiB limit".into()); }
            format!("Text: {} UTF-8 bytes", t.len())
        }
        (Payload::File(path), Input::File) => format!("File: {path}"),
        _ => return Err("Payload does not match provider input contract".into()),
    };
    let client = Client::builder()
        .timeout(Duration::from_secs(p.timeout_seconds))
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build().map_err(|e| e.without_url().to_string())?;
    let method = Method::from_bytes(p.method.as_bytes()).map_err(|e| e.to_string())?;
    let mut req = client.request(method, &p.url);
    for (name, value) in &p.headers {
        req = req.header(HeaderName::from_bytes(name.as_bytes()).map_err(|e| e.to_string())?, value.as_str());
    }
    for (name, var) in &p.header_env {
        let value = std::env::var(var).map_err(|_| format!("Missing environment variable {var}"))?;
        let mut value = HeaderValue::from_str(&value).map_err(|_| format!("Invalid header in {var}"))?;
        value.set_sensitive(true);
        req = req.header(HeaderName::from_bytes(name.as_bytes()).map_err(|e| e.to_string())?, value);
    }
    if let Some(var) = &p.bearer_env {
        let secret = std::env::var(var).map_err(|_| format!("Missing environment variable {var}"))?;
        let mut value = HeaderValue::from_str(&format!("Bearer {secret}")).map_err(|_| "Invalid bearer token")?;
        value.set_sensitive(true);
        req = req.header(reqwest::header::AUTHORIZATION, value);
    }
    req = match p.encoding {
        Encoding::None => req,
        Encoding::Raw => {
            let bytes = match payload {
                Payload::Text(t) => t.into_bytes(),
                Payload::File(path) => read_file(&path)?,
                Payload::None => return Err("Raw body needs input".into()),
            };
            let ct = p.content_type.as_deref().unwrap_or(if p.input == Input::Text { "text/plain; charset=utf-8" } else { "application/octet-stream" });
            req.header(reqwest::header::CONTENT_TYPE, ct).body(bytes)
        }
        Encoding::Json => {
            let mut fields = Map::new();
            for (k,v) in &p.fields { fields.insert(k.clone(), serde_json::to_value(v).map_err(|e| e.to_string())?); }
            if let Payload::Text(t) = payload { fields.insert(p.input_field.clone(), Value::String(t)); }
            req.json(&fields)
        }
        Encoding::Multipart => {
            let mut form = multipart::Form::new();
            for (k,v) in &p.fields { form = form.text(k.clone(), v.as_str().unwrap_or_default().to_owned()); }
            match payload {
                Payload::Text(t) => form = form.text(p.input_field.clone(), t),
                Payload::File(path) => {
                    let name = Path::new(&path).file_name().and_then(|v| v.to_str()).unwrap_or("input").to_owned();
                    let part = multipart::Part::bytes(read_file(&path)?).file_name(name)
                        .mime_str(p.content_type.as_deref().unwrap_or("application/octet-stream")).map_err(|e| e.to_string())?;
                    form = form.part(p.input_field.clone(), part);
                }
                Payload::None => return Err("Multipart needs input".into()),
            }
            req.multipart(form)
        }
    };
    let response = req.send().map_err(|e| e.without_url().to_string())?;
    let status = response.status();
    let mut data = Vec::new();
    response.take(MAX_RESPONSE + 1).read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_RESPONSE { return Err("Response exceeds 8 MiB limit".into()); }
    // Preserve error details in a bounded excerpt. Never treat them as observations.
    if !status.is_success() {
        let detail: String = String::from_utf8_lossy(&data).chars().take(1000).collect();
        return Err(format!("HTTP {status}: {detail}"));
    }
    let response: Value = serde_json::from_slice(&data).map_err(|e| format!("Expected JSON response: {e}"))?;
    let (text, mapping_note) = match &p.text_pointer {
        None => (None, None),
        Some(ptr) => match response.pointer(ptr).and_then(Value::as_str) {
            Some(s) => (Some(s.to_owned()), None),
            None => (None, Some(format!("Text mapping {ptr:?} is absent or not a string; JSON retained"))),
        }
    };
    Ok(Outcome { provider: p.id.clone(), endpoint: p.url.clone(), input_description,
        http_status: status.as_u16(), response, text, mapping_note })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, net::TcpListener};
    #[test]
    fn config_is_valid() {
        assert_eq!(parse_config(include_str!("../config/providers.toml")).unwrap().len(), 4);
    }
    #[test]
    fn local_http_json_and_pointer() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            let (mut socket, _) = server.accept().unwrap();
            socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut request = Vec::new();
            let mut b = [0; 1];
            while !request.ends_with(b"\r\n\r\n") {
                socket.read_exact(&mut b).unwrap(); request.push(b[0]);
            }
            let body = br#"{"text":"I can help.","observations":[]}"#;
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            socket.write_all(body).unwrap();
        });
        let config = format!(r#"schema = 1
[[providers]]
id = "test"
description = "test"
url = "http://{address}/"
method = "GET"
input = "none"
encoding = "none"
text_pointer = "/text"
"#);
        let p = parse_config(&config).unwrap().pop().unwrap();
        let result = invoke(&p, Payload::None).unwrap();
        assert_eq!(result.text.as_deref(), Some("I can help."));
        assert_eq!(result.http_status, 200);
        worker.join().unwrap();
    }
    #[test]
    fn advertised_health_checks_identity_shape_and_readiness() {
        let config = parse_config(include_str!("../config/providers.toml")).unwrap();
        let echo = &config[0];
        let mut health = serde_json::json!({
            "schema": 1, "service": "echo", "ready": true, "problems": [],
            "contracts": [{"path": "/echo", "method": "POST", "input": "text",
                "encoding": "raw", "content_type": "text/plain; charset=utf-8",
                "response_fields": {"/text": "string", "/source_sha256": "string"}}]
        });
        assert!(verify_health(echo, "/echo", &health).unwrap().ready);
        assert!(verify_health(echo, "/wrong", &health).is_err());
        health["ready"] = serde_json::json!(false);
        health["problems"] = serde_json::json!(["missing dependency"]);
        let report = verify_health(echo, "/echo", &health).unwrap();
        assert!(!report.ready);
        assert!(report.detail.contains("missing dependency"));
        health["contracts"][0]["response_fields"]["/text"] = serde_json::json!("number");
        assert!(verify_health(echo, "/echo", &health).is_err());
        health["service"] = serde_json::json!("other");
        assert!(verify_health(echo, "/echo", &health).is_err());
    }
    #[test]
    fn response_contract_rejects_missing_or_wrong_type() {
        let config = parse_config(include_str!("../config/providers.toml")).unwrap();
        let echo = &config[0];
        assert!(check_response(echo, &serde_json::json!({"text": "I", "source_sha256": "abc"})).is_ok());
        assert!(check_response(echo, &serde_json::json!({"text": 4, "source_sha256": "abc"})).is_err());
        assert!(check_response(echo, &serde_json::json!({"text": "I"})).is_err());
    }
    #[test]
    fn refuses_remote_plain_http_by_default() {
        let data = include_str!("../config/providers.toml").replace("127.0.0.1", "example.com");
        assert!(parse_config(&data).is_err());
    }
}
