//! Exact-Chromium runtime harness for the Rats Workbench surfaces.
//!
//! The harness serves one production web bundle over loopback, injects a
//! bounded scenario script into `index.html`, drives the pinned Chrome for
//! Testing binary over the DevTools protocol, polls the script's bounded facts,
//! and validates only those facts. It never records raw DOM, image bytes,
//! absolute paths, ports, timestamps, or terminal cells.
//!
//! Modes:
//!
//! - `dom`: world-facing Meteorite DOM pane projection after one dispatch.
//! - `ratzilla`: standalone Ratzilla surface over the shared Workbench model.
//! - `portal`: keyboard tree selection in the embedded Ratzilla pane, one
//!   dispatch per keyboard event, with both panes reading the one model.
//! - `portal-tamper`: the same portal scenario with a forged second revision;
//!   the harness must reject it for the second-model diagnostic.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket, connect};

const USAGE: &str = "usage: workbench-browser-harness <dist-dir> <browser-command> <artifact-dir> [dom|ratzilla|portal|portal-tamper]";
const MIN_ARG_COUNT: usize = 4;
const MAX_ARG_COUNT: usize = 5;
const DIST_ARG_INDEX: usize = 1;
const BROWSER_ARG_INDEX: usize = 2;
const ARTIFACT_ARG_INDEX: usize = 3;
const MODE_ARG_INDEX: usize = 4;
const MODE_DOM: &str = "dom";
const MODE_RATZILLA: &str = "ratzilla";
const MODE_PORTAL: &str = "portal";
const MODE_PORTAL_TAMPER: &str = "portal-tamper";
const INDEX_HTML_FILE: &str = "index.html";
const FACTS_ARTIFACT_FILE: &str = "bounded-facts.json";
const STDERR_ARTIFACT_FILE: &str = "browser-stderr.log";
const CHROMIUM_PROFILE_PREFIX: &str = "rats-workbench-browser-";
const CHROMIUM_TMP_PARENT: &str = "/tmp";
const LOOPBACK_BIND_ADDR: (Ipv4Addr, u16) = (Ipv4Addr::LOCALHOST, 0);
const HTTP_HEADER_TERMINATOR: &[u8] = b"\r\n\r\n";
const HTTP_OK_STATUS: &str = "HTTP/1.1 200 OK";
const HTTP_NOT_FOUND_STATUS: &str = "HTTP/1.1 404 Not Found";
const HTTP_METHOD_NOT_ALLOWED_STATUS: &str = "HTTP/1.1 405 Method Not Allowed";
const HTTP_BAD_REQUEST_STATUS: &str = "HTTP/1.1 400 Bad Request";
const HTTP_CONNECTION_CLOSE: &str = "Connection: close";
const HTTP_GET_METHOD: &str = "GET";
const HTTP_ROOT_TARGET: &str = "/";
const HTTP_REQUEST_TARGET_PREFIX: &str = "/";
const EMPTY_QUERY_SEPARATOR: char = '?';
const PATH_SEPARATOR: char = '/';
const WINDOWS_PATH_SEPARATOR: char = '\\';
const REQUEST_BUFFER_BYTES: usize = 8192;
const HTTP_READ_TIMEOUT: Duration = Duration::from_secs(2);
const SERVER_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);
const BROWSER_TIMEOUT: Duration = Duration::from_secs(30);
const BROWSER_POLL_INTERVAL: Duration = Duration::from_millis(100);
const SCENARIO_TIMEOUT: Duration = Duration::from_secs(40);
const CDP_TIMEOUT: Duration = Duration::from_secs(30);
const CLEANUP_ATTEMPTS: usize = 5;
const CLEANUP_RETRY_DELAY: Duration = Duration::from_millis(100);
const HTML_MODULE_SCRIPT_MARKER: &str = "<script type=\"module\"";
const HTML_CONTENT_TYPE: &str = "text/html; charset=utf-8";
const JS_CONTENT_TYPE: &str = "text/javascript; charset=utf-8";
const WASM_CONTENT_TYPE: &str = "application/wasm";
const CSS_CONTENT_TYPE: &str = "text/css; charset=utf-8";
const TEXT_CONTENT_TYPE: &str = "text/plain; charset=utf-8";
const HTML_EXTENSION: &str = "html";
const JS_EXTENSION: &str = "js";
const WASM_EXTENSION: &str = "wasm";
const CSS_EXTENSION: &str = "css";
const TAMPER_PLACEHOLDER: &str = "__RATS_PORTAL_TAMPER__";
const FACTS_EXPRESSION: &str =
    "window.__workbenchFacts ? JSON.stringify(window.__workbenchFacts) : null";
const DIAGNOSTIC_EXPRESSION: &str = "(function () { function host() { return document.getElementById('workbench-embedded-ratzilla'); } function probe() { const parent = host() || document.body; const pre = document.createElement('pre'); pre.style.cssText = 'margin:0;padding:0;border:0;line-height:normal'; const span = document.createElement('span'); span.textContent = '\\u2588'; span.style.cssText = 'display:inline-block;width:1ch'; pre.appendChild(span); parent.appendChild(pre); const rect = span.getBoundingClientRect(); const style = getComputedStyle(span); const facts = {cell_width: rect.width, cell_height: rect.height, font_size: style.fontSize, font_family: style.fontFamily}; parent.removeChild(pre); return facts; } function attr(name) { const h = host(); return h ? h.getAttribute(name) : null; } return JSON.stringify({ready: document.readyState, grid: !!document.getElementById('grid'), embedded_grid: !!document.getElementById('workbench-embedded-ratzilla_ratzilla_grid'), embedded_grids: document.querySelectorAll('[id$=\"_ratzilla_grid\"]').length, embedded_grid_parent: (document.getElementById('workbench-embedded-ratzilla_ratzilla_grid') || {parentElement: null}).parentElement ? (document.getElementById('workbench-embedded-ratzilla_ratzilla_grid').parentElement.id || document.getElementById('workbench-embedded-ratzilla_ratzilla_grid').parentElement.tagName) : 'none', mounts: document.body.getAttribute('data-workbench-mounts'), backend_size: attr('data-workbench-backend-size'), host_size: attr('data-workbench-host-size'), host_client: host() ? host().clientWidth + 'x' + host().clientHeight : 'none', body_revision: document.body.getAttribute('data-workbench-revision'), scripts: document.scripts.length, injected: typeof window.__workbenchFacts, text_length: (document.body.textContent || '').length, probe: probe()}); })()";

#[derive(Debug, Clone)]
struct HarnessConfig {
    dist_dir: PathBuf,
    browser_command: String,
    artifact_dir: PathBuf,
    mode: SmokeMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmokeMode {
    Dom,
    Ratzilla,
    Portal,
    PortalTamper,
}

impl SmokeMode {
    const fn label(self) -> &'static str {
        match self {
            Self::Dom => MODE_DOM,
            Self::Ratzilla => MODE_RATZILLA,
            Self::Portal => MODE_PORTAL,
            Self::PortalTamper => MODE_PORTAL_TAMPER,
        }
    }

    const fn tampers_second_model(self) -> bool {
        matches!(self, Self::PortalTamper)
    }
}

struct StaticServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct Browser {
    child: Child,
    profile: PathBuf,
}

struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    runtime_errors: Vec<String>,
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(error) => {
            eprintln!("workbench browser harness failed: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), String> {
    let config = parse_config()?;
    validate_dist(&config.dist_dir)?;
    fs::create_dir_all(&config.artifact_dir).map_err(|error| {
        format!(
            "failed to create artifact dir {}: {error}",
            config.artifact_dir.display()
        )
    })?;
    let server = start_static_server(config.dist_dir.clone(), config.mode)?;
    let url = format!("http://{}/", server.addr);
    let outcome = run_scenario(&config, &url);
    let (facts, cleanup) = match outcome {
        Ok(facts) => (Ok(facts), shutdown_session(server)),
        Err(error) => (Err(error), shutdown_session(server)),
    };
    let facts = require_cleanup(facts, cleanup)?;
    write_facts(&config.artifact_dir, &facts)?;
    println!(
        "workbench browser harness passed: mode={} url={} facts={}",
        config.mode.label(),
        url,
        config.artifact_dir.join(FACTS_ARTIFACT_FILE).display()
    );
    Ok(())
}

fn parse_config() -> Result<HarnessConfig, String> {
    let args = env::args_os().collect::<Vec<_>>();
    if args.len() < MIN_ARG_COUNT || args.len() > MAX_ARG_COUNT {
        return Err(USAGE.to_string());
    }
    Ok(HarnessConfig {
        dist_dir: PathBuf::from(&args[DIST_ARG_INDEX]),
        browser_command: args[BROWSER_ARG_INDEX].to_string_lossy().trim().to_string(),
        artifact_dir: PathBuf::from(&args[ARTIFACT_ARG_INDEX]),
        mode: parse_mode(&args)?,
    })
}

fn parse_mode(args: &[std::ffi::OsString]) -> Result<SmokeMode, String> {
    if args.len() == MIN_ARG_COUNT {
        return Ok(SmokeMode::Dom);
    }
    let mode = args[MODE_ARG_INDEX].to_string_lossy();
    match mode.trim() {
        MODE_DOM => Ok(SmokeMode::Dom),
        MODE_RATZILLA => Ok(SmokeMode::Ratzilla),
        MODE_PORTAL => Ok(SmokeMode::Portal),
        MODE_PORTAL_TAMPER => Ok(SmokeMode::PortalTamper),
        other => Err(format!(
            "unsupported workbench browser harness mode `{other}`; {USAGE}"
        )),
    }
}

fn validate_dist(dist_dir: &Path) -> Result<(), String> {
    let index_path = dist_dir.join(INDEX_HTML_FILE);
    if !index_path.is_file() {
        return Err(format!(
            "missing browser bundle artifact: {}",
            index_path.display()
        ));
    }
    Ok(())
}

fn start_static_server(dist_dir: PathBuf, mode: SmokeMode) -> Result<StaticServer, String> {
    let listener = TcpListener::bind(LOOPBACK_BIND_ADDR)
        .map_err(|error| format!("failed to bind harness server: {error}"))?;
    let addr = listener
        .local_addr()
        .map_err(|error| format!("failed to read harness server address: {error}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let handle = thread::spawn(move || serve_static_files(listener, dist_dir, mode, thread_stop));
    Ok(StaticServer {
        addr,
        stop,
        handle: Some(handle),
    })
}

fn serve_static_files(
    listener: TcpListener,
    dist_dir: PathBuf,
    mode: SmokeMode,
    stop: Arc<AtomicBool>,
) {
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(mut stream) = stream {
            let _ = handle_connection(&mut stream, &dist_dir, mode);
        }
    }
}

fn handle_connection(
    stream: &mut TcpStream,
    dist_dir: &Path,
    mode: SmokeMode,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(HTTP_READ_TIMEOUT))
        .map_err(|error| format!("failed to set read timeout: {error}"))?;
    let request = read_http_request(stream)?;
    let response = build_http_response(&request, dist_dir, mode);
    stream
        .write_all(&response)
        .map_err(|error| format!("failed to write http response: {error}"))?;
    Ok(())
}

fn read_http_request(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut request = Vec::new();
    let mut buffer = [0_u8; REQUEST_BUFFER_BYTES];
    loop {
        let bytes_read = stream
            .read(&mut buffer)
            .map_err(|error| format!("failed to read http request: {error}"))?;
        if bytes_read == 0 {
            break;
        }
        request.extend_from_slice(&buffer[..bytes_read]);
        if request
            .windows(HTTP_HEADER_TERMINATOR.len())
            .any(|window| window == HTTP_HEADER_TERMINATOR)
        {
            break;
        }
        if request.len() >= REQUEST_BUFFER_BYTES {
            break;
        }
    }
    Ok(request)
}

fn build_http_response(request: &[u8], dist_dir: &Path, mode: SmokeMode) -> Vec<u8> {
    let request_text = String::from_utf8_lossy(request);
    let Some((method, target)) = parse_request_line(&request_text) else {
        return text_response(HTTP_BAD_REQUEST_STATUS, "bad request");
    };
    if method != HTTP_GET_METHOD {
        return text_response(HTTP_METHOD_NOT_ALLOWED_STATUS, "method not allowed");
    }
    let Some(relative_path) = sanitize_request_target(target) else {
        return text_response(HTTP_BAD_REQUEST_STATUS, "bad request");
    };
    let full_path = dist_dir.join(&relative_path);
    match fs::read(&full_path) {
        Ok(bytes) => {
            let body = response_file_body(&relative_path, bytes, mode);
            binary_response(HTTP_OK_STATUS, content_type(&full_path), &body)
        }
        Err(_) => text_response(HTTP_NOT_FOUND_STATUS, "not found"),
    }
}

fn response_file_body(relative_path: &Path, bytes: Vec<u8>, mode: SmokeMode) -> Vec<u8> {
    if relative_path != Path::new(INDEX_HTML_FILE) {
        return bytes;
    }
    match String::from_utf8(bytes) {
        Ok(html) => inject_script(&html, &scenario_script(mode)).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_script(html: &str, script: &str) -> String {
    if let Some(marker_index) = html.find(HTML_MODULE_SCRIPT_MARKER) {
        format!(
            "{}{}{}",
            &html[..marker_index],
            script,
            &html[marker_index..]
        )
    } else {
        format!("{html}{script}")
    }
}

fn scenario_script(mode: SmokeMode) -> String {
    let template = match mode {
        SmokeMode::Dom => DOM_SCRIPT_TEMPLATE,
        SmokeMode::Ratzilla => RATZILLA_SCRIPT_TEMPLATE,
        SmokeMode::Portal | SmokeMode::PortalTamper => PORTAL_SCRIPT_TEMPLATE,
    };
    template.replace(
        TAMPER_PLACEHOLDER,
        if mode.tampers_second_model() {
            "true"
        } else {
            "false"
        },
    )
}

fn parse_request_line(request_text: &str) -> Option<(&str, &str)> {
    let mut lines = request_text.lines();
    let first_line = lines.next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    Some((method, target))
}

fn sanitize_request_target(target: &str) -> Option<PathBuf> {
    let target_without_query = target.split(EMPTY_QUERY_SEPARATOR).next()?;
    let relative = if target_without_query == HTTP_ROOT_TARGET {
        INDEX_HTML_FILE
    } else {
        target_without_query.strip_prefix(HTTP_REQUEST_TARGET_PREFIX)?
    };
    if relative.is_empty()
        || relative.contains(WINDOWS_PATH_SEPARATOR)
        || relative.split(PATH_SEPARATOR).any(|part| part == "..")
    {
        return None;
    }
    let path = PathBuf::from(relative);
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }
    Some(path)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(HTML_EXTENSION) => HTML_CONTENT_TYPE,
        Some(JS_EXTENSION) => JS_CONTENT_TYPE,
        Some(WASM_EXTENSION) => WASM_CONTENT_TYPE,
        Some(CSS_EXTENSION) => CSS_CONTENT_TYPE,
        _ => TEXT_CONTENT_TYPE,
    }
}

fn text_response(status: &str, body: &str) -> Vec<u8> {
    binary_response(status, TEXT_CONTENT_TYPE, body.as_bytes())
}

fn binary_response(status: &str, content_type: &str, body: &[u8]) -> Vec<u8> {
    let header = format!(
        "{status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{HTTP_CONNECTION_CLOSE}\r\n\r\n",
        body.len()
    );
    let mut response = header.into_bytes();
    response.extend_from_slice(body);
    response
}

fn run_scenario(config: &HarnessConfig, url: &str) -> Result<Value, String> {
    let mut browser = launch_browser(&config.browser_command, url, &config.artifact_dir)?;
    let session = (|| {
        let port = wait_for_debug_port(&mut browser)?;
        let websocket_url = wait_for_page(&mut browser, port, url)?;
        let mut cdp = Cdp::open(&websocket_url)?;
        cdp.enable()?;
        let facts = match cdp.wait_for_facts() {
            Ok(facts) => facts,
            Err(error) => {
                let diagnostics = cdp.evaluate(DIAGNOSTIC_EXPRESSION).unwrap_or(Value::Null);
                return Err(format!("{error}; diagnostics={diagnostics}"));
            }
        };
        let validation = validate_mode(config.mode, &facts);
        let runtime = cdp.require_no_runtime_errors();
        if validation.is_err() || runtime.is_err() {
            let diagnostics = cdp.evaluate(DIAGNOSTIC_EXPRESSION).unwrap_or(Value::Null);
            let message = match (validation, runtime) {
                (Err(validation), Err(runtime)) => format!("{validation}; {runtime}"),
                (Err(validation), Ok(())) => validation,
                (Ok(()), Err(runtime)) => runtime,
                (Ok(()), Ok(())) => unreachable!("the combined outcome was checked above"),
            };
            return Err(format!("{message}; diagnostics={diagnostics}"));
        }
        Ok(facts)
    })();
    let cleanup = browser.shutdown();
    require_cleanup(session, cleanup)
}

fn launch_browser(
    browser_command: &str,
    url: &str,
    artifact_dir: &Path,
) -> Result<Browser, String> {
    let profile = PathBuf::from(CHROMIUM_TMP_PARENT)
        .join(format!("{CHROMIUM_PROFILE_PREFIX}{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    fs::create_dir_all(&profile)
        .map_err(|error| format!("failed to create browser profile: {error}"))?;
    let log_path = artifact_dir.join(STDERR_ARTIFACT_FILE);
    let log_file = fs::File::create(&log_path)
        .map_err(|error| format!("failed to create browser log: {error}"))?;
    let child = Command::new(browser_command)
        .args([
            "--headless=new",
            "--enable-unsafe-swiftshader",
            "--use-angle=swiftshader",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--no-first-run",
            "--disable-background-networking",
            "--window-size=2048,1280",
            "--remote-debugging-port=0",
            &format!("--user-data-dir={}", profile.display()),
            url,
        ])
        .env("TMPDIR", CHROMIUM_TMP_PARENT)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file))
        .spawn();
    match child {
        Ok(child) => Ok(Browser { child, profile }),
        Err(error) => {
            let _ = fs::remove_dir_all(&profile);
            Err(format!(
                "failed to launch browser `{browser_command}`: {error}"
            ))
        }
    }
}

impl Browser {
    fn shutdown(&mut self) -> Result<(), String> {
        let _ = self.child.kill();
        let _ = self.child.wait();
        for attempt in 0..CLEANUP_ATTEMPTS {
            match fs::remove_dir_all(&self.profile) {
                Ok(()) => return Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(error) if attempt + 1 == CLEANUP_ATTEMPTS => {
                    return Err(format!(
                        "failed to clean browser profile {}: {error}",
                        self.profile.display()
                    ));
                }
                Err(_) => thread::sleep(CLEANUP_RETRY_DELAY),
            }
        }
        Ok(())
    }
}

impl StaticServer {
    fn shutdown(mut self) -> Result<(), String> {
        self.stop.store(true, Ordering::SeqCst);
        TcpStream::connect_timeout(&self.addr, SERVER_SHUTDOWN_TIMEOUT)
            .map_err(|error| format!("failed to wake harness server for cleanup: {error}"))?;
        let handle = self
            .handle
            .take()
            .ok_or_else(|| "harness server cleanup had no thread handle".to_string())?;
        handle
            .join()
            .map_err(|_| "harness server thread panicked during cleanup".to_string())
    }
}

fn shutdown_session(server: StaticServer) -> Result<(), String> {
    server.shutdown()
}

fn require_cleanup<T>(
    primary: Result<T, String>,
    cleanup: Result<(), String>,
) -> Result<T, String> {
    match (primary, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(cleanup_error)) => Err(cleanup_error),
        (Err(primary_error), Ok(())) => Err(primary_error),
        (Err(primary_error), Err(cleanup_error)) => Err(format!(
            "{primary_error}; cleanup also failed: {cleanup_error}"
        )),
    }
}

fn wait_for_debug_port(browser: &mut Browser) -> Result<u16, String> {
    let deadline = Instant::now() + BROWSER_TIMEOUT;
    let port_file = browser.profile.join("DevToolsActivePort");
    while Instant::now() < deadline {
        if browser
            .child
            .try_wait()
            .map_err(|error| format!("failed to poll browser lifecycle: {error}"))?
            .is_some()
        {
            return Err("browser exited before the debug port was ready".to_string());
        }
        if let Ok(text) = fs::read_to_string(&port_file)
            && let Some(port) = text
                .lines()
                .next()
                .and_then(|line| line.parse::<u16>().ok())
        {
            return Ok(port);
        }
        thread::sleep(BROWSER_POLL_INTERVAL);
    }
    Err("browser debug port timed out".to_string())
}

fn wait_for_page(browser: &mut Browser, port: u16, expected_url: &str) -> Result<String, String> {
    let deadline = Instant::now() + BROWSER_TIMEOUT;
    let expected_prefix = expected_url.trim_end_matches('/');
    while Instant::now() < deadline {
        if browser
            .child
            .try_wait()
            .map_err(|error| format!("failed to poll browser lifecycle: {error}"))?
            .is_some()
        {
            return Err("browser exited before the page target was ready".to_string());
        }
        if let Ok(body) = http_get(port, "/json/list")
            && let Ok(Value::Array(targets)) = serde_json::from_str::<Value>(&body)
        {
            for target in targets {
                if target["type"] != "page" {
                    continue;
                }
                let Some(url) = target["url"].as_str() else {
                    continue;
                };
                if !url.starts_with(expected_prefix) {
                    continue;
                }
                if let Some(websocket_url) = target["webSocketDebuggerUrl"].as_str() {
                    return Ok(websocket_url.to_string());
                }
            }
        }
        thread::sleep(BROWSER_POLL_INTERVAL);
    }
    Err("browser page target timed out".to_string())
}

fn http_get(port: u16, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .map_err(|error| format!("failed to connect to the browser debug port: {error}"))?;
    stream
        .set_read_timeout(Some(HTTP_READ_TIMEOUT))
        .map_err(|error| format!("failed to set the debug read timeout: {error}"))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|error| format!("failed to write the debug request: {error}"))?;
    let mut response = Vec::new();
    let mut buffer = [0_u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => response.extend_from_slice(&buffer[..count]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) && !response.is_empty() =>
            {
                break;
            }
            Err(error) => return Err(format!("failed to read the debug response: {error}")),
        }
    }
    let response = String::from_utf8(response)
        .map_err(|_| "the browser debug response was not UTF-8".to_string())?;
    response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .ok_or_else(|| "the browser debug response was not HTTP".to_string())
}

impl Cdp {
    fn open(url: &str) -> Result<Self, String> {
        let (mut socket, _) =
            connect(url).map_err(|error| format!("failed to connect to CDP: {error}"))?;
        match socket.get_mut() {
            MaybeTlsStream::Plain(stream) => stream
                .set_read_timeout(Some(CDP_TIMEOUT))
                .map_err(|error| format!("failed to set the CDP read timeout: {error}"))?,
            _ => return Err("CDP requires a plain loopback transport".to_string()),
        }
        Ok(Self {
            socket,
            next_id: 1,
            runtime_errors: Vec::new(),
        })
    }

    fn enable(&mut self) -> Result<(), String> {
        self.call("Runtime.enable", json!({}))?;
        self.call("Log.enable", json!({}))?;
        Ok(())
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.socket
            .send(Message::Text(
                json!({"id": id, "method": method, "params": params})
                    .to_string()
                    .into(),
            ))
            .map_err(|error| format!("failed to send CDP command {method}: {error}"))?;
        loop {
            let message = self
                .socket
                .read()
                .map_err(|error| format!("failed to read CDP response: {error}"))?;
            let Message::Text(text) = message else {
                continue;
            };
            let value: Value = serde_json::from_str(text.as_str())
                .map_err(|error| format!("invalid CDP JSON: {error}"))?;
            self.record_event(&value);
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if value.get("error").is_some() {
                return Err(format!("CDP command {method} failed"));
            }
            return value
                .get("result")
                .cloned()
                .ok_or_else(|| format!("CDP command {method} returned no result"));
        }
    }

    fn record_event(&mut self, value: &Value) {
        match value.get("method").and_then(Value::as_str) {
            Some("Runtime.exceptionThrown") => {
                let detail = value["params"]["exceptionDetails"]["exception"]["description"]
                    .as_str()
                    .or_else(|| value["params"]["exceptionDetails"]["text"].as_str())
                    .unwrap_or("runtime-exception");
                self.runtime_errors
                    .push(format!("runtime-exception:{}", bounded_detail(detail)));
            }
            Some("Runtime.consoleAPICalled")
                if value["params"]["type"].as_str() == Some("error") =>
            {
                let detail = value["params"]["args"]
                    .as_array()
                    .and_then(|args| {
                        args.iter().find_map(|arg| {
                            arg["value"]
                                .as_str()
                                .or_else(|| arg["description"].as_str())
                        })
                    })
                    .unwrap_or("console-error");
                self.runtime_errors
                    .push(format!("console-error:{}", bounded_detail(detail)));
            }
            Some("Log.entryAdded")
                if value["params"]["entry"]["level"].as_str() == Some("error")
                    && matches!(
                        value["params"]["entry"]["source"].as_str(),
                        Some("javascript" | "console-api")
                    ) =>
            {
                self.runtime_errors.push("browser-log-error".to_string());
            }
            _ => {}
        }
    }

    fn evaluate(&mut self, expression: &str) -> Result<Value, String> {
        let result = self.call(
            "Runtime.evaluate",
            json!({"expression": expression, "returnByValue": true}),
        )?;
        if result.get("exceptionDetails").is_some() {
            return Err("the scenario expression threw".to_string());
        }
        Ok(result
            .get("result")
            .and_then(|value| value.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    fn wait_for_facts(&mut self) -> Result<Value, String> {
        let deadline = Instant::now() + SCENARIO_TIMEOUT;
        while Instant::now() < deadline {
            let value = self.evaluate(FACTS_EXPRESSION)?;
            if let Value::String(text) = value {
                return serde_json::from_str(&text)
                    .map_err(|error| format!("invalid scenario facts: {error}"));
            }
            thread::sleep(BROWSER_POLL_INTERVAL);
        }
        Err("the scenario did not publish bounded facts in time".to_string())
    }

    fn require_no_runtime_errors(&self) -> Result<(), String> {
        if self.runtime_errors.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "browser runtime errors: {}",
                self.runtime_errors.join(", ")
            ))
        }
    }
}

fn write_facts(artifact_dir: &Path, facts: &Value) -> Result<(), String> {
    let mut text = serde_json::to_string_pretty(facts)
        .map_err(|error| format!("failed to serialize bounded facts: {error}"))?;
    text.push('\n');
    let path = artifact_dir.join(FACTS_ARTIFACT_FILE);
    fs::write(&path, text)
        .map_err(|error| format!("failed to write bounded facts {}: {error}", path.display()))
}

fn validate_mode(mode: SmokeMode, facts: &Value) -> Result<(), String> {
    match mode {
        SmokeMode::Dom => validate_dom(facts),
        SmokeMode::Ratzilla => validate_ratzilla(facts),
        SmokeMode::Portal => validate_portal(facts),
        SmokeMode::PortalTamper => validate_portal_tamper(facts),
    }
}

fn require_done(facts: &Value) -> Result<(), String> {
    require_value(facts, "result", "done")
}

fn require_str<'a>(facts: &'a Value, key: &str) -> Result<&'a str, String> {
    facts
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing bounded fact `{key}`"))
}

fn require_u64(facts: &Value, key: &str) -> Result<u64, String> {
    facts
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing bounded fact `{key}`"))
}

fn require_value(facts: &Value, key: &str, expected: &str) -> Result<(), String> {
    let observed = require_str(facts, key)?;
    if observed != expected {
        return Err(format!(
            "bounded fact `{key}` expected `{expected}`, observed `{observed}`"
        ));
    }
    Ok(())
}

fn require_number(facts: &Value, key: &str, expected: u64) -> Result<(), String> {
    let observed = require_u64(facts, key)?;
    if observed != expected {
        return Err(format!(
            "bounded fact `{key}` expected {expected}, observed {observed}"
        ));
    }
    Ok(())
}

fn require_true(facts: &Value, key: &str) -> Result<(), String> {
    if facts.get(key).and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    Err(format!("bounded fact `{key}` was not true"))
}

fn require_not_none(facts: &Value, key: &str) -> Result<(), String> {
    let observed = require_str(facts, key)?;
    if observed == "none" {
        return Err(format!("bounded fact `{key}` stayed `none`"));
    }
    Ok(())
}

fn require_equal(facts: &Value, left: &str, right: &str, detail: &str) -> Result<(), String> {
    let left_value = facts
        .get(left)
        .ok_or_else(|| format!("missing bounded fact `{left}`"))?;
    let right_value = facts
        .get(right)
        .ok_or_else(|| format!("missing bounded fact `{right}`"))?;
    if left_value != right_value {
        return Err(format!(
            "{detail}: `{left}`={left_value} differs from `{right}`={right_value}"
        ));
    }
    Ok(())
}

fn bounded_detail(detail: &str) -> String {
    let joined = detail.lines().take(3).collect::<Vec<_>>().join(" | ");
    let mut bounded = joined.chars().take(400).collect::<String>();
    if bounded.is_empty() {
        bounded.push_str("unnamed");
    }
    bounded
}

/// Requires the DOM grid allocation and the live terminal buffer to match.
///
/// Ratzilla 0.3.1 panicked when `DomBackend::size` returned a window-sized
/// buffer while `DomBackend::draw` re-measured a parent-sized grid (len 2604 vs
/// index 2604). A stale buffer or a ragged grid fails this check before the
/// panic can recur.
fn require_grid_lockstep(facts: &Value) -> Result<(), String> {
    let backend = require_str(facts, "backend_size")?;
    let (width, height) = backend
        .split_once('x')
        .ok_or_else(|| format!("bounded fact `backend_size` is not `WxH`: `{backend}`"))?;
    let width = width
        .parse::<u64>()
        .map_err(|_| format!("bounded fact `backend_size` has no width: `{backend}`"))?;
    let height = height
        .parse::<u64>()
        .map_err(|_| format!("bounded fact `backend_size` has no height: `{backend}`"))?;
    if width == 0 || height == 0 {
        return Err(format!(
            "the embedded backend reported an empty buffer: `{backend}`"
        ));
    }
    require_number(facts, "backend_width", width)?;
    require_number(facts, "backend_height", height)?;
    require_number(facts, "grid_rows", height)?;
    require_number(facts, "grid_columns", width)?;
    require_number(facts, "grid_cells", width * height)
}

fn validate_dom(facts: &Value) -> Result<(), String> {
    require_done(facts)?;
    require_grid_lockstep(facts)?;
    require_number(facts, "revision_before", 0)?;
    require_number(facts, "revision_after", 1)?;
    require_number(facts, "revision_delta", 1)?;
    require_number(facts, "log_length", 1)?;
    require_number(facts, "log_position", 1)?;
    require_value(facts, "mode", "live")?;
    require_value(facts, "key_owner", "dom-pane")?;
    require_number(facts, "hosts", 1)?;
    require_number(facts, "panes", 1)?;
    require_number(facts, "selected_rows", 1)?;
    require_true(facts, "row_match")?;
    if require_u64(facts, "records")? == 0 {
        return Err("the DOM pane painted no record rows".to_string());
    }
    require_not_none(facts, "table_selected")?;
    require_not_none(facts, "tree_selected")?;
    Ok(())
}

fn validate_ratzilla(facts: &Value) -> Result<(), String> {
    require_done(facts)?;
    let before = require_u64(facts, "revision_before")?;
    let after = require_u64(facts, "revision_after")?;
    require_number(facts, "revision_delta", 1)?;
    if after != before.saturating_add(1) {
        return Err(format!(
            "the standalone surface applied {after} revisions from {before}, not exactly one dispatch"
        ));
    }
    require_number(facts, "grids", 1)?;
    require_value(facts, "surface", "rat-workbench")?;
    require_value(facts, "binding", "standalone")?;
    require_not_none(facts, "table_selected")?;
    require_not_none(facts, "tree_selected")?;
    Ok(())
}

fn validate_portal(facts: &Value) -> Result<(), String> {
    require_done(facts)?;
    require_grid_lockstep(facts)?;
    require_number(facts, "events", 3)?;
    require_number(facts, "log_length", 3)?;
    require_number(facts, "hosts", 1)?;
    require_number(facts, "panes", 1)?;
    require_number(facts, "grids", 1)?;
    require_number(facts, "log_before_down", 1)?;
    require_number(facts, "log_after_down", 2)?;
    require_number(facts, "revision_before_down", 1)?;
    require_number(facts, "revision_after_down", 2)?;
    require_true(facts, "selection_changed")?;
    require_equal(
        facts,
        "revision",
        "revision_embedded",
        "portal panes reported a second model value",
    )?;
    require_equal(
        facts,
        "tree_selected",
        "tree_embedded",
        "portal panes projected different tree selections",
    )?;
    require_equal(
        facts,
        "table_selected",
        "table_embedded",
        "portal panes projected different table selections",
    )?;
    require_not_none(facts, "tree_selected")?;
    Ok(())
}

fn validate_portal_tamper(facts: &Value) -> Result<(), String> {
    match validate_portal(facts) {
        Ok(()) => Err(
            "a tampered embedded revision was accepted, so a second model value would pass"
                .to_string(),
        ),
        Err(error) if error.contains("second model value") => Ok(()),
        Err(error) => Err(format!(
            "tampered scenario failed for the wrong reason: {error}"
        )),
    }
}

const DOM_SCRIPT_TEMPLATE: &str = r#"<script>
window.addEventListener('load', function () {
  function attr(name, el) { return el ? el.getAttribute(name) : null; }
  function finish(facts) { window.__workbenchFacts = facts; }
  function waitFor(predicate, accepted, rejected, attempts) {
    if (predicate()) { accepted(); return; }
    if (attempts === 0) { rejected(); return; }
    setTimeout(function () { waitFor(predicate, accepted, rejected, attempts - 1); }, 100);
  }
  function key(target, key, code) {
    target.dispatchEvent(new KeyboardEvent('keydown', {
      key: key, code: code, bubbles: true, cancelable: true, composed: true
    }));
  }
  function gridFacts() {
    const host = document.getElementById('workbench-embedded-ratzilla');
    const grid = document.getElementById('workbench-embedded-ratzilla_ratzilla_grid');
    const backend = attr('data-workbench-backend-size', host) || '0x0';
    const parts = backend.split('x');
    const width = Number(parts[0]);
    const height = Number(parts[1]);
    let rows = 0;
    let columns = 0;
    let cells = 0;
    if (grid) {
      rows = grid.children.length;
      for (let index = 0; index < grid.children.length; index += 1) {
        const row = grid.children[index];
        if (index === 0) { columns = row.children.length; }
        cells += row.children.length;
      }
    }
    return {
      backend_size: backend,
      backend_width: width,
      backend_height: height,
      grid_rows: rows,
      grid_columns: columns,
      grid_cells: cells
    };
  }
  setTimeout(function () {
    waitFor(
      function () {
        const host = document.querySelector('[data-workbench-host="true"]');
        const grid = document.getElementById('workbench-embedded-ratzilla_ratzilla_grid');
        return host && attr('data-workbench-log-length', host) === '0' &&
          document.querySelector('[data-workbench-dom-pane="true"]') && grid;
      },
      function () {
        const host = document.querySelector('[data-workbench-host="true"]');
        const pane = document.querySelector('[data-workbench-dom-pane="true"]');
        const before = Number(attr('data-workbench-revision', host));
        key(pane, 'ArrowDown', 'ArrowDown');
        waitFor(
          function () { return attr('data-workbench-log-length', host) === '1'; },
          function () {
            const selectedRows = document.querySelectorAll('[data-workbench-record-selected="true"]');
            const tableSelected = attr('data-workbench-table-selected', host) || 'none';
            const after = Number(attr('data-workbench-revision', host));
            finish(Object.assign({
              result: 'done',
              revision_before: before,
              revision_after: after,
              revision_delta: after - before,
              log_length: Number(attr('data-workbench-log-length', host)),
              log_position: Number(attr('data-workbench-log-position', host)),
              mode: attr('data-workbench-mode', host) || 'none',
              key_owner: attr('data-workbench-key-owner', pane) || 'none',
              hosts: document.querySelectorAll('[data-workbench-host="true"]').length,
              panes: document.querySelectorAll('[data-workbench-dom-pane="true"]').length,
              records: document.querySelectorAll('[data-workbench-record]').length,
              selected_rows: selectedRows.length,
              row_match: selectedRows.length === 1 && attr('data-workbench-record', selectedRows[0]) === tableSelected,
              table_selected: tableSelected,
              tree_selected: attr('data-workbench-tree-selected', host) || 'none'
            }, gridFacts()));
          },
          function () { finish({ result: 'dispatch-timeout' }); },
          40);
      },
      function () { finish({ result: 'missing-host' }); },
      100);
  }, 300);
});
</script>
"#;

const RATZILLA_SCRIPT_TEMPLATE: &str = r#"<script>
window.addEventListener('load', function () {
  function attr(name, el) { return el ? el.getAttribute(name) : null; }
  function finish(facts) { window.__workbenchFacts = facts; }
  function waitFor(predicate, accepted, rejected, attempts) {
    if (predicate()) { accepted(); return; }
    if (attempts === 0) { rejected(); return; }
    setTimeout(function () { waitFor(predicate, accepted, rejected, attempts - 1); }, 100);
  }
  function key(target, key, code) {
    target.dispatchEvent(new KeyboardEvent('keydown', {
      key: key, code: code, bubbles: true, cancelable: true, composed: true
    }));
  }
  setTimeout(function () {
    waitFor(
      function () {
        const grid = document.getElementById('grid');
        return grid && attr('data-workbench-revision', document.body) !== null;
      },
      function () {
        const grid = document.getElementById('grid');
        const before = Number(attr('data-workbench-revision', document.body));
        key(grid, 'ArrowDown', 'ArrowDown');
        waitFor(
          function () {
            return Number(attr('data-workbench-revision', document.body)) === before + 1;
          },
          function () {
            const after = Number(attr('data-workbench-revision', document.body));
            finish({
              result: 'done',
              revision_before: before,
              revision_after: after,
              revision_delta: after - before,
              grids: document.querySelectorAll('div[id="grid"]').length,
              surface: attr('data-workbench-surface', document.body) || 'none',
              binding: attr('data-workbench-binding', document.body) || 'none',
              table_selected: attr('data-workbench-table-selected', document.body) || 'none',
              tree_selected: attr('data-workbench-tree-selected', document.body) || 'none'
            });
          },
          function () { finish({ result: 'dispatch-timeout' }); },
          40);
      },
      function () { finish({ result: 'missing-grid' }); },
      100);
  }, 300);
});
</script>
"#;

const PORTAL_SCRIPT_TEMPLATE: &str = r#"<script>
window.addEventListener('load', function () {
  const tamper = __RATS_PORTAL_TAMPER__;
  function attr(name, el) { return el ? el.getAttribute(name) : null; }
  function finish(facts) { window.__workbenchFacts = facts; }
  function waitFor(predicate, accepted, rejected, attempts) {
    if (predicate()) { accepted(); return; }
    if (attempts === 0) { rejected(); return; }
    setTimeout(function () { waitFor(predicate, accepted, rejected, attempts - 1); }, 100);
  }
  function key(target, key, code) {
    target.dispatchEvent(new KeyboardEvent('keydown', {
      key: key, code: code, bubbles: true, cancelable: true, composed: true
    }));
  }
  function gridFacts() {
    const host = document.getElementById('workbench-embedded-ratzilla');
    const grid = document.getElementById('workbench-embedded-ratzilla_ratzilla_grid');
    const backend = attr('data-workbench-backend-size', host) || '0x0';
    const parts = backend.split('x');
    const width = Number(parts[0]);
    const height = Number(parts[1]);
    let rows = 0;
    let columns = 0;
    let cells = 0;
    if (grid) {
      rows = grid.children.length;
      for (let index = 0; index < grid.children.length; index += 1) {
        const row = grid.children[index];
        if (index === 0) { columns = row.children.length; }
        cells += row.children.length;
      }
    }
    return {
      backend_size: backend,
      backend_width: width,
      backend_height: height,
      grid_rows: rows,
      grid_columns: columns,
      grid_cells: cells
    };
  }
  function host() { return document.querySelector('[data-workbench-host="true"]'); }
  function embedded() { return document.getElementById('workbench-embedded-ratzilla'); }
  function grid() { return document.getElementById('workbench-embedded-ratzilla_ratzilla_grid'); }
  setTimeout(function () {
    waitFor(
      function () {
        const h = host();
        const e = embedded();
        return h && e && grid() &&
          attr('data-workbench-log-length', h) === '0' &&
          attr('data-workbench-revision', e) === '0';
      },
      function () {
        const h = host();
        const e = embedded();
        const g = grid();
        key(g, 'Tab', 'Tab');
        waitFor(
          function () { return attr('data-workbench-log-length', h) === '1'; },
          function () {
            const treeBefore = attr('data-workbench-tree-selected', h) || 'none';
            const logBeforeDown = Number(attr('data-workbench-log-length', h));
            const revisionBeforeDown = Number(attr('data-workbench-revision', h));
            key(g, 'ArrowDown', 'ArrowDown');
            waitFor(
              function () { return attr('data-workbench-log-length', h) === '2'; },
              function () {
                const treeAfter = attr('data-workbench-tree-selected', h) || 'none';
                const logAfterDown = Number(attr('data-workbench-log-length', h));
                const revisionAfterDown = Number(attr('data-workbench-revision', h));
                key(g, ' ', 'Space');
                waitFor(
                  function () { return attr('data-workbench-log-length', h) === '3'; },
                  function () {
                    if (tamper) { e.setAttribute('data-workbench-revision', '99'); }
                    finish(Object.assign({
                      result: 'done',
                      events: 3,
                      log_length: Number(attr('data-workbench-log-length', h)),
                      hosts: document.querySelectorAll('[data-workbench-host="true"]').length,
                      panes: document.querySelectorAll('[data-workbench-dom-pane="true"]').length,
                      grids: document.querySelectorAll('[id$="_ratzilla_grid"]').length,
                      log_before_down: logBeforeDown,
                      log_after_down: logAfterDown,
                      revision_before_down: revisionBeforeDown,
                      revision_after_down: revisionAfterDown,
                      selection_changed: treeBefore !== treeAfter,
                      revision: Number(attr('data-workbench-revision', h)),
                      revision_embedded: Number(attr('data-workbench-revision', e)),
                      tree_selected: attr('data-workbench-tree-selected', h) || 'none',
                      tree_embedded: attr('data-workbench-tree-selected', e) || 'none',
                      table_selected: attr('data-workbench-table-selected', h) || 'none',
                      table_embedded: attr('data-workbench-table-selected', e) || 'none'
                    }, gridFacts()));
                  },
                  function () { finish({ result: 'dispatch-timeout-space' }); },
                  40);
              },
              function () { finish({ result: 'dispatch-timeout-down' }); },
              40);
          },
          function () { finish({ result: 'dispatch-timeout-tab' }); },
          40);
      },
      function () { finish({ result: 'missing-host' }); },
      100);
  }, 300);
});
</script>
"#;

#[cfg(test)]
mod tests {
    use super::{
        SmokeMode, require_grid_lockstep, validate_dom, validate_mode, validate_portal,
        validate_portal_tamper, validate_ratzilla,
    };
    use serde_json::{Value, json};

    fn dom_facts() -> Value {
        json!({
            "result": "done",
            "revision_before": 0,
            "revision_after": 1,
            "revision_delta": 1,
            "log_length": 1,
            "log_position": 1,
            "mode": "live",
            "key_owner": "dom-pane",
            "hosts": 1,
            "panes": 1,
            "records": 4,
            "selected_rows": 1,
            "row_match": true,
            "table_selected": "rec-1",
            "tree_selected": "2",
            "backend_size": "93x28",
            "backend_width": 93,
            "backend_height": 28,
            "grid_rows": 28,
            "grid_columns": 93,
            "grid_cells": 2604
        })
    }

    fn portal_facts() -> Value {
        json!({
            "result": "done",
            "events": 3,
            "log_length": 3,
            "hosts": 1,
            "panes": 1,
            "grids": 1,
            "log_before_down": 1,
            "log_after_down": 2,
            "revision_before_down": 1,
            "revision_after_down": 2,
            "selection_changed": true,
            "revision": 3,
            "revision_embedded": 3,
            "tree_selected": "2",
            "tree_embedded": "2",
            "table_selected": "rec-1",
            "table_embedded": "rec-1",
            "backend_size": "93x28",
            "backend_width": 93,
            "backend_height": 28,
            "grid_rows": 28,
            "grid_columns": 93,
            "grid_cells": 2604
        })
    }

    #[test]
    fn grid_lockstep_rejects_the_stale_window_buffer() {
        let mut facts = portal_facts();
        facts["backend_size"] = json!("203x55");
        facts["backend_width"] = json!(203);
        facts["backend_height"] = json!(55);
        let error = require_grid_lockstep(&facts).expect_err("a stale buffer must fail");
        assert!(error.contains("grid_rows"), "{error}");
    }

    #[test]
    fn grid_lockstep_rejects_a_ragged_grid() {
        let mut facts = portal_facts();
        facts["grid_cells"] = json!(2603);
        let error = require_grid_lockstep(&facts).expect_err("a ragged grid must fail");
        assert!(error.contains("grid_cells"), "{error}");
    }

    #[test]
    fn grid_lockstep_rejects_an_empty_buffer() {
        let mut facts = portal_facts();
        facts["backend_size"] = json!("0x0");
        facts["backend_width"] = json!(0);
        facts["backend_height"] = json!(0);
        assert!(require_grid_lockstep(&facts).is_err());
    }

    #[test]
    fn dom_validation_accepts_the_mounted_projection() {
        assert!(validate_dom(&dom_facts()).is_ok());
    }

    #[test]
    fn dom_validation_rejects_a_second_dispatch() {
        let mut facts = dom_facts();
        facts["log_length"] = json!(2);
        assert!(validate_dom(&facts).is_err());
    }

    #[test]
    fn dom_validation_rejects_a_stale_row_match() {
        let mut facts = dom_facts();
        facts["row_match"] = json!(false);
        assert!(validate_dom(&facts).is_err());
    }

    #[test]
    fn ratzilla_validation_accepts_the_standalone_surface() {
        let facts = json!({
            "result": "done",
            "revision_before": 1,
            "revision_after": 2,
            "revision_delta": 1,
            "grids": 1,
            "surface": "rat-workbench",
            "binding": "standalone",
            "table_selected": "rec-1",
            "tree_selected": "2"
        });
        assert!(validate_ratzilla(&facts).is_ok());
        let mut relabeled = facts;
        relabeled["binding"] = json!("portal-embedded");
        assert!(validate_ratzilla(&relabeled).is_err());
    }

    #[test]
    fn portal_validation_accepts_one_dispatch_per_event() {
        assert!(validate_portal(&portal_facts()).is_ok());
    }

    #[test]
    fn portal_validation_rejects_a_second_model_value() {
        let mut facts = portal_facts();
        facts["revision_embedded"] = json!(99);
        let error = validate_portal(&facts).expect_err("second model must fail");
        assert!(error.contains("second model value"));
        assert!(validate_portal_tamper(&facts).is_ok());
    }

    #[test]
    fn portal_validation_rejects_a_duplicate_dispatch() {
        let mut facts = portal_facts();
        facts["revision_after_down"] = json!(3);
        assert!(validate_portal(&facts).is_err());
    }

    #[test]
    fn tamper_validation_rejects_an_untampered_run() {
        assert!(validate_portal_tamper(&portal_facts()).is_err());
    }

    #[test]
    fn mode_dispatch_routes_every_mode() {
        assert!(validate_mode(SmokeMode::Dom, &dom_facts()).is_ok());
        assert!(validate_mode(SmokeMode::Portal, &portal_facts()).is_ok());
    }
}
