use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::system;

#[derive(Clone, Default, Deserialize)]
pub struct Vitals {
    pub cores: u32,
    pub cpu: f64,
    pub load: f64,
    pub memory_total: u64,
    pub memory_used: u64,
    pub disk_total: u64,
    pub disk_free: u64,
}

#[derive(Clone, Default, Deserialize)]
pub struct Verdict {
    pub state: String,
    pub line: String,
    pub reasons: Vec<String>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Job {
    pub name: String,
    pub project: String,
    pub via: String,
    pub cores: f64,
    pub memory: u64,
}

#[derive(Clone, Default, Deserialize)]
pub struct Now {
    pub machine: String,
    pub about: String,
    pub vitals: Vitals,
    pub verdict: Verdict,
    pub advice: String,
    pub jobs: Vec<Job>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Row {
    pub key: String,
    pub text: String,
    pub page: String,
    #[serde(default)]
    pub ask: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Glance {
    pub state: String,
    pub line: String,
    pub keep: bool,
    pub groups: Vec<Vec<Row>>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Trend {
    pub cpu: Vec<Option<f64>>,
    pub load: Vec<Option<f64>>,
    pub memory: Vec<Option<f64>>,
    #[serde(default)]
    pub disk: Vec<Option<f64>>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Hit {
    pub id: String,
    pub from: String,
    pub title: String,
    pub about: String,
    pub excerpt: String,
    pub project: String,
    pub changed: u64,
}

#[derive(Clone, Default, Deserialize)]
pub struct Found {
    pub hits: Vec<Hit>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Page {
    pub id: String,
    pub from: String,
    pub title: String,
    pub about: String,
    pub text: String,
    pub project: String,
    pub path: String,
    pub changed: u64,
    pub own: bool,
}

#[derive(Clone, Default, Deserialize)]
pub struct Machine {
    pub name: String,
    pub system: String,
    pub role: String,
    pub can: Vec<String>,
    pub reach: String,
    pub cores: u32,
    pub memory_gb: u32,
    pub here: bool,
    pub online: Option<bool>,
    pub seen: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Fleet {
    pub machines: Vec<Machine>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Stay {
    pub what: String,
    pub why: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Peer {
    pub name: String,
    pub memories: u64,
    pub asking: bool,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Shared {
    pub state: String,
    pub line: String,
    pub why: String,
    pub moved: u64,
    pub came: Vec<String>,
    pub went: Vec<String>,
    pub old: Vec<String>,
    pub stays: Vec<Stay>,
    pub lacks: Vec<String>,
    pub machines: Vec<Peer>,
    pub running: bool,
}

#[derive(Clone, Default, Deserialize)]
pub struct Choice {
    pub why: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Placement {
    pub pick: Option<String>,
    pub line: String,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Link {
    pub name: String,
    pub on: bool,
}

#[derive(Clone, Default, Deserialize)]
pub struct Agent {
    pub name: String,
    pub links: Vec<Link>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Executor {
    pub installed: bool,
    pub running: bool,
    pub endpoint: String,
    pub apps: Vec<String>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Crew {
    pub label: String,
    pub tier: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Yoke {
    pub installed: bool,
    pub parallel: u64,
    pub orchestrators: Vec<Crew>,
    pub workers: Vec<Crew>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Links {
    pub agents: Vec<Agent>,
    pub executor: Executor,
    pub yoke: Yoke,
}

#[derive(Clone, Default, Deserialize)]
pub struct Tool {
    pub name: String,
    pub version: String,
    pub group: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Stack {
    pub tools: Vec<Tool>,
}

#[derive(Clone, Default, Deserialize)]
pub struct Context {
    pub text: String,
    pub project: String,
    pub tokens: u64,
}

#[derive(Clone, Default, Deserialize)]
pub struct Kept {
    pub id: String,
    #[serde(default)]
    pub old: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Me {
    pub text: String,
}

pub enum Failed {
    Away,
    Said(String),
}

pub fn home() -> PathBuf {
    std::env::var_os("BODY_HOME").map(PathBuf::from).unwrap_or_else(|| user().join(".body"))
}

pub fn user() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| "/".into())
}

pub fn send(request: &Value) -> std::io::Result<String> {
    send_within(request, Duration::from_secs(10))
}

fn send_within(request: &Value, patience: Duration) -> std::io::Result<String> {
    let mut line = system::Line::connect(home().join("run/body.sock"))?;
    line.set_read_timeout(Some(patience))?;
    line.set_write_timeout(Some(Duration::from_secs(2)))?;
    line.write_all(format!("{request}\n").as_bytes())?;
    let mut reply = String::new();
    line.read_to_string(&mut reply)?;
    Ok(reply)
}

pub fn tell(request: &Value) -> Result<Value, Failed> {
    let reply = send(request).map_err(|_| Failed::Away)?;
    serde_json::from_str(&reply).map_err(|_| Failed::Away)
}

pub fn glance() -> Option<Glance> {
    let reply = send_within(&json!({ "ask": "glance" }), Duration::from_millis(300)).ok()?;
    serde_json::from_str(&reply).ok()
}

pub fn ask<T: DeserializeOwned>(request: Value) -> Result<T, Failed> {
    let value = tell(&request)?;
    if let Some(error) = value.get("error").and_then(Value::as_str) {
        return Err(Failed::Said(error.to_owned()));
    }
    serde_json::from_value(value).map_err(|error| Failed::Said(error.to_string()))
}

pub fn simple<T: DeserializeOwned>(what: &str) -> Result<T, Failed> {
    ask(json!({ "ask": what }))
}

pub fn refresh() -> Result<Shared, Failed> {
    let mut shared = simple::<Shared>("refresh")?;
    for _ in 0..300 {
        if !shared.running {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
        shared = simple("shared")?;
    }
    Ok(shared)
}

pub fn program() -> PathBuf {
    match std::env::current_exe().ok().and_then(|window| system::command(&window)) {
        Some(path) if path.exists() => path,
        _ => user().join(".local/bin/body"),
    }
}

pub fn leave() -> bool {
    std::process::Command::new(program()).args(["window", "quit"]).spawn().is_ok()
}

pub fn start() -> Result<(), String> {
    let done = std::process::Command::new(program()).arg("up").output().map_err(|error| error.to_string())?;
    if done.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&done.stderr).trim().to_owned()) }
}
