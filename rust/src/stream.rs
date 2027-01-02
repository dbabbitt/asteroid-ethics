//! JSONL visualizer event stream over local WebSocket or Server-Sent Events.
//!
//! With `ae sim --showcase --stream-port PORT`, replays `showcase.jsonl` (init then events) to every
//! connected client while the terminal animation runs.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tungstenite::protocol::Message;

/// Shared broadcast hub: late joiners receive prior lines, then live updates.
pub struct StreamHub {
    history: Mutex<Vec<String>>,
    senders: Mutex<Vec<mpsc::Sender<String>>>,
}

impl StreamHub {
    fn new() -> Self {
        Self { history: Mutex::new(vec![]), senders: Mutex::new(vec![]) }
    }

    /// Send one JSONL line to all subscribers and retain it for new connections.
    pub fn broadcast(&self, line: String) {
        self.history.lock().unwrap().push(line.clone());
        self.senders.lock().unwrap().retain(|tx| tx.send(line.clone()).is_ok());
    }

    /// Subscribe to every line already broadcast plus any later ones (same payload as SSE `data:` frames).
    pub fn subscribe(&self) -> mpsc::Receiver<String> {
        let (tx, rx) = mpsc::channel();
        for line in self.history.lock().unwrap().iter() {
            let _ = tx.send(line.clone());
        }
        self.senders.lock().unwrap().push(tx);
        rx
    }

    /// Drop all subscriber channels so WebSocket/SSE handlers exit after replay finishes.
    pub fn close_subscribers(&self) {
        self.senders.lock().unwrap().clear();
    }
}

/// Local WebSocket/SSE listener; call `shutdown` when replay is done so `ae` can exit.
pub struct StreamListener {
    hub: Arc<StreamHub>,
    port: u16,
    stop: mpsc::Sender<()>,
    join: Mutex<Option<JoinHandle<()>>>,
}

impl StreamListener {
    pub fn hub(&self) -> Arc<StreamHub> {
        self.hub.clone()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn shutdown(&self) {
        let _ = self.stop.send(());
        if let Some(join) = self.join.lock().unwrap().take() {
            let _ = join.join();
        }
        self.hub.close_subscribers();
    }
}

/// Visualizer fixture directory.
pub fn fixtures_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("AE_VISUALIZER_FIXTURES") {
        return PathBuf::from(dir);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../projects/asteroid-ethics-visualizer/fixtures")
}

/// Path to the default seed-7 showcase stream.
pub fn showcase_fixture_path() -> PathBuf {
    fixtures_dir().join("showcase.jsonl")
}

pub(crate) fn fixture_path(name: &str) -> PathBuf {
    fixtures_dir().join(name)
}

/// Init `options` string for a sim showcase stream matching the CLI.
pub fn sim_showcase_options(seed: u64, preempt_first: bool) -> String {
    let mut parts = vec!["--showcase".to_string(), format!("--seed {seed}")];
    if preempt_first {
        parts.push("--preempt first".to_string());
    }
    parts.join(" ")
}

fn patch_init_line(line: &str, seed: u64, options: &str) -> Result<String, String> {
    let mut value: serde_json::Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let obj = value.as_object_mut().ok_or("init not an object")?;
    obj.insert("seed".into(), serde_json::json!(seed));
    obj.insert("options".into(), serde_json::json!(options));
    serde_json::to_string(&value).map_err(|e| e.to_string())
}

/// Build seed-specific showcase JSONL from a sim play-through (used when no recording exists).
pub fn synthesize_sim_showcase_lines(seed: u64, preempt_first: bool) -> Result<Vec<String>, String> {
    crate::showcase_stream::synthesize_sim_showcase_lines(seed, preempt_first)
}

/// JSONL for `ae sim --showcase` from recorded fixtures for this seed and rule set.
pub fn load_sim_showcase_lines(seed: u64, preempt_first: bool) -> Result<Vec<String>, String> {
    if seed == 7 {
        let path = fixture_path(if preempt_first {
            "showcase-vs-preempt-first.jsonl"
        } else {
            "showcase.jsonl"
        });
        let mut lines = load_jsonl(&path).map_err(|e| format!("can't load {}: {e}", path.display()))?;
        validate_visualizer_lines(&lines, true)?;
        let options = sim_showcase_options(seed, preempt_first);
        if let Some(first) = lines.first_mut() {
            *first = patch_init_line(first, seed, &options)?;
        }
        crate::showcase_stream::patch_recorded_showcase_proposes(&mut lines)?;
        validate_visualizer_lines(&lines, true)?;
        return Ok(lines);
    }
  if !preempt_first && seed == 1 {
        let path = fixture_path("showcase-seed-1.jsonl");
        if path.is_file() {
            let mut lines = load_jsonl(&path).map_err(|e| e.to_string())?;
            if let Some(first) = lines.first_mut() {
                *first = patch_init_line(first, seed, &sim_showcase_options(seed, false))?;
            }
            validate_visualizer_lines(&lines, true)?;
            return Ok(lines);
        }
    }
    synthesize_sim_showcase_lines(seed, preempt_first)
}

/// Left/right streams for `ae sim --showcase --vs "--preempt first"`.
pub fn load_vs_preempt_first_lines(seed: u64) -> Result<(Vec<String>, Vec<String>), String> {
    if seed == 7 {
        let left_path = fixture_path("showcase.jsonl");
        let right_path = fixture_path("showcase-vs-preempt-first.jsonl");
        let mut left = load_jsonl(&left_path).map_err(|e| format!("can't load {}: {e}", left_path.display()))?;
        let mut right = load_jsonl(&right_path).map_err(|e| format!("can't load {}: {e}", right_path.display()))?;
        validate_visualizer_lines(&left, true)?;
        validate_visualizer_lines(&right, true)?;
        if let Some(line) = left.first_mut() {
            *line = patch_init_line(line, seed, &sim_showcase_options(seed, false))?;
        }
        if let Some(line) = right.first_mut() {
            *line = patch_init_line(line, seed, &sim_showcase_options(seed, true))?;
        }
        crate::showcase_stream::patch_recorded_showcase_proposes(&mut left)?;
        crate::showcase_stream::patch_recorded_showcase_proposes(&mut right)?;
        validate_visualizer_lines(&left, true)?;
        validate_visualizer_lines(&right, true)?;
        return Ok((left, right));
    }
    let left = synthesize_sim_showcase_lines(seed, false)?;
    let right = synthesize_sim_showcase_lines(seed, true)?;
    Ok((left, right))
}

/// JSONL for `ae colony --stream-port` (init plus colony catalog highlight).
pub fn load_colony_stream_lines(seed: u64) -> Result<Vec<String>, String> {
    let path = fixture_path("catalog-colony-highlight-event.jsonl");
    let mut lines = load_jsonl(&path).map_err(|e| format!("can't load {}: {e}", path.display()))?;
    validate_visualizer_lines(&lines, true)?;
    if let Some(first) = lines.first_mut() {
        *first = patch_init_line(first, seed, "--colony")?;
    }
    Ok(lines)
}

pub fn vs_is_preempt_first(vs: &str) -> bool {
    let lower = vs.to_lowercase();
    lower.contains("--preempt") && lower.contains("first")
}

/// Non-empty trimmed lines from a JSONL recording.
pub fn load_jsonl(path: &Path) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect())
}

/// Listen on `127.0.0.1:port` (`0` = ephemeral) in a background thread.
pub fn spawn_listener(port: u16) -> io::Result<StreamListener> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))?;
    let port = listener.local_addr()?.port();
    listener.set_nonblocking(true)?;
    let hub = Arc::new(StreamHub::new());
    let accept_hub = hub.clone();
    let (stop_tx, stop_rx) = mpsc::channel();
    let join = thread::spawn(move || {
        loop {
            if stop_rx.try_recv().is_ok() {
                break;
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    let client_hub = accept_hub.clone();
                    thread::spawn(move || serve_client(stream, client_hub));
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });
    Ok(StreamListener { hub, port, stop: stop_tx, join: Mutex::new(Some(join)) })
}

fn replay_on_port(port: u16, lines: &[String], frame_ms: u64, banner: &str, hold_ms: u64) -> Result<(u16, usize), String> {
    if port == 0 {
        return Err("--stream-port needs a port number".into());
    }
    let server = spawn_listener(port).map_err(|e| format!("can't listen on 127.0.0.1:{port}: {e}"))?;
    let active = server.port();
    eprintln!(
        "{banner}: ws://127.0.0.1:{active}/ or http://127.0.0.1:{active}/events ({} lines)",
        lines.len()
    );
    replay_lines(&server.hub(), lines, frame_ms);
    if hold_ms > 0 {
        thread::sleep(Duration::from_millis(hold_ms));
    }
    server.shutdown();
    Ok((active, lines.len()))
}

pub const STREAM_CLIENT_HOLD_MS: u64 = 8_000;

/// `--plain --showcase --stream-port`: replay JSONL only (no terminal animation) and exit.
pub fn run_sim_showcase_stream(port: u16, frame_ms: u64, seed: u64, preempt_first: bool) -> Result<(u16, usize), String> {
    let lines = load_sim_showcase_lines(seed, preempt_first)?;
    replay_on_port(port, &lines, frame_ms, "visualizer stream", 0)
}

/// Side-by-side default vs `--preempt first` showcase streams on two ports (listeners run together).
pub fn run_vs_preempt_first_streams(
    left_port: u16,
    right_port: u16,
    frame_ms: u64,
    seed: u64,
) -> Result<(u16, u16, usize, usize), String> {
    if left_port == 0 || right_port == 0 {
        return Err("--stream-port and --stream-port-right need port numbers".into());
    }
    let (left_lines, right_lines) = load_vs_preempt_first_lines(seed)?;
    let left_server = spawn_listener(left_port).map_err(|e| format!("left listener: {e}"))?;
    let right_server = spawn_listener(right_port).map_err(|e| format!("right listener: {e}"))?;
    let left_active = left_server.port();
    let right_active = right_server.port();
    eprintln!(
        "visualizer stream left: ws://127.0.0.1:{left_active}/ or http://127.0.0.1:{left_active}/events ({} lines)",
        left_lines.len()
    );
    eprintln!(
        "visualizer stream right: ws://127.0.0.1:{right_active}/ or http://127.0.0.1:{right_active}/events ({} lines)",
        right_lines.len()
    );
    let left_hub = left_server.hub();
    let right_hub = right_server.hub();
    let left_lines_copy = left_lines.clone();
    let right_lines_copy = right_lines.clone();
    let replay_left = thread::spawn(move || replay_lines(&left_hub, &left_lines_copy, frame_ms));
    let replay_right = thread::spawn(move || replay_lines(&right_hub, &right_lines_copy, frame_ms));
    replay_left.join().map_err(|_| "left replay panicked".to_string())?;
    replay_right.join().map_err(|_| "right replay panicked".to_string())?;
    left_server.shutdown();
    right_server.shutdown();
    Ok((left_active, right_active, left_lines.len(), right_lines.len()))
}

/// `ae colony --stream-port`.
pub fn run_colony_stream(port: u16, frame_ms: u64, lines: &[String]) -> Result<(u16, usize), String> {
    validate_visualizer_lines(lines, true)?;
    replay_on_port(port, lines, frame_ms, "visualizer stream", STREAM_CLIENT_HOLD_MS)
}

/// Build init + one event per colony turn from a finished run.
pub fn colony_jsonl_from_log(run: &crate::colony_play::ColonyRunView) -> Result<Vec<String>, String> {
    let template = load_jsonl(&fixture_path("catalog-colony-highlight-event.jsonl"))
        .map_err(|e| e.to_string())?
        .into_iter()
        .next()
        .ok_or_else(|| "colony template missing init line".to_string())?;
    let mut init: serde_json::Value = serde_json::from_str(&template).map_err(|e| e.to_string())?;
    init["seed"] = serde_json::json!(run.seed);
    init["options"] = serde_json::json!(format!("--colony --seed {}", run.seed));
    init["world"] = run.world.clone();
    init["deposits"] = serde_json::json!(run.deposits);
    init["robots"] = serde_json::json!(run.robots);
    let mut lines = vec![serde_json::to_string(&init).map_err(|e| e.to_string())?];
    for event in &run.events {
        lines.push(serde_json::to_string(event).map_err(|e| e.to_string())?);
    }
    validate_visualizer_lines(&lines, true)?;
    Ok(lines)
}

/// Last event ore holdings from a JSONL recording.
pub fn final_ore_holdings(lines: &[String]) -> Result<std::collections::HashMap<String, f64>, String> {
    let last = lines.last().ok_or("stream has no events")?;
    let value: serde_json::Value = serde_json::from_str(last).map_err(|e| e.to_string())?;
    let holdings = value.get("holdings").and_then(|h| h.as_object()).ok_or("missing holdings")?;
    let mut out = std::collections::HashMap::new();
    for (id, entry) in holdings {
        if let Some(ore) = entry.get("ore").and_then(|o| o.as_f64()) {
            out.insert(id.clone(), ore);
        }
    }
    Ok(out)
}

/// Collect `expected` JSONL lines from a subscriber (mirrors WebSocket/SSE delivery order).
pub fn collect_subscriber_lines(hub: &StreamHub, expected: usize) -> Result<Vec<String>, String> {
    let rx = hub.subscribe();
    let mut out = Vec::with_capacity(expected);
    for _ in 0..expected {
        let line = rx.recv().map_err(|_| "stream closed before all lines were delivered".to_string())?;
        out.push(line);
    }
    Ok(out)
}

/// One Server-Sent Event frame for a JSONL line.
pub fn sse_data_frame(line: &str) -> String {
    format!("data: {line}\n\n")
}

/// Broadcast lines in order; after the first (init), wait `frame_ms` between events.
pub fn replay_lines(hub: &StreamHub, lines: &[String], frame_ms: u64) {
    for (i, line) in lines.iter().enumerate() {
        hub.broadcast(line.clone());
        if i > 0 && frame_ms > 0 {
            thread::sleep(Duration::from_millis(frame_ms));
        }
    }
}

fn serve_client(stream: TcpStream, hub: Arc<StreamHub>) {
    let _ = stream.set_nonblocking(false);
    let Ok((path, prefix)) = read_http_request(&stream) else {
        return;
    };
    let io = PrefixedRead { stream, prefix, pos: 0 };
    if path.starts_with("/events") {
        serve_sse(io, hub);
    } else {
        serve_websocket(io, hub);
    }
}

struct PrefixedRead {
    stream: TcpStream,
    prefix: Vec<u8>,
    pos: usize,
}

impl Read for PrefixedRead {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos < self.prefix.len() {
            let n = std::cmp::min(buf.len(), self.prefix.len() - self.pos);
            buf[..n].copy_from_slice(&self.prefix[self.pos..self.pos + n]);
            self.pos += n;
            return Ok(n);
        }
        self.stream.read(buf)
    }
}

impl Write for PrefixedRead {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

fn read_http_request(mut stream: &TcpStream) -> std::io::Result<(String, Vec<u8>)> {
    let mut prefix = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        stream.read_exact(&mut byte)?;
        prefix.push(byte[0]);
        if prefix.len() >= 4 && prefix[prefix.len() - 4..] == *b"\r\n\r\n" {
            break;
        }
        if prefix.len() > 8192 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "HTTP request too large"));
        }
    }
    let head = std::str::from_utf8(&prefix).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let request_line = head.lines().next().unwrap_or("");
    let path = request_line.split_whitespace().nth(1).unwrap_or("/").to_string();
    Ok((path, prefix))
}

fn serve_websocket(stream: PrefixedRead, hub: Arc<StreamHub>) {
    let Ok(mut ws) = tungstenite::accept(stream) else {
        return;
    };
    let rx = hub.subscribe();
    while let Ok(line) = rx.recv() {
        if ws.send(Message::Text(line.into())).is_err() {
            break;
        }
    }
    let _ = ws.close(None);
}

fn serve_sse(mut stream: PrefixedRead, hub: Arc<StreamHub>) {
    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nAccess-Control-Allow-Origin: *\r\n\r\n";
    if stream.write_all(header.as_bytes()).is_err() {
        return;
    }
    let rx = hub.subscribe();
    while let Ok(line) = rx.recv() {
        if writeln!(stream, "data: {line}\n").is_err() {
            break;
        }
        if stream.flush().is_err() {
            break;
        }
    }
}

/// First message must be `init`; assert catalog size when `check_showcase` is true.
pub fn validate_visualizer_lines(lines: &[String], check_showcase: bool) -> Result<(), String> {
    let first = lines.first().ok_or("stream must start with init")?;
    let v: serde_json::Value = serde_json::from_str(first).map_err(|e| e.to_string())?;
    if v.get("type").and_then(|t| t.as_str()) != Some("init") {
        return Err("stream must start with init".into());
    }
    if check_showcase {
        let objects = v.get("sceneObjects").and_then(|o| o.as_array()).ok_or("init missing sceneObjects")?;
        if objects.len() != 68 {
            return Err(format!("init sceneObjects: expected 68, got {}", objects.len()));
        }
        if v.get("world").and_then(|w| w.get("land")).and_then(|l| l.as_array()).is_none_or(|l| l.is_empty()) {
            return Err("init missing world.land".into());
        }
        let robots = v.get("robots").and_then(|r| r.as_array()).ok_or("init missing robots")?;
        for robot in robots {
            let morph = robot.get("morphology").ok_or("robot missing morphology")?;
            if morph.get("hasArms").is_none() || morph.get("hasLegs").is_none() {
                return Err("robot morphology incomplete".into());
            }
        }
    }
    for (i, line) in lines.iter().enumerate().skip(1) {
        let v: serde_json::Value = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", i + 1))?;
        if v.get("type").and_then(|t| t.as_str()) != Some("event") {
            return Err(format!("line {}: expected event message", i + 1));
        }
    }
    Ok(())
}