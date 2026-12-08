use std::env;
use std::fs;
use std::io::Read;
use std::io::Write;
use std::net::Ipv4Addr;
use std::net::SocketAddr;
use std::net::TcpListener;
use std::net::TcpStream;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::thread::{self};
use std::time::Duration;
use std::time::Instant;

use serde_json::Value;
use serde_json::json;
use tungstenite::Message;
use tungstenite::WebSocket;
use tungstenite::connect;
use tungstenite::stream::MaybeTlsStream;

#[path = "../harness/splat_scenario.rs"]
mod splat_scenario;

const TIMEOUT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(100);
const READ_TIMEOUT: Duration = Duration::from_secs(2);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_RESULT_BYTES: usize = 16_384;
const SUCCESS: &str = "success";
const INVALID: &str = "invalid";
const VAULT: &str = "vault";
const SPLAT: &str = "splat";
const FIXTURE_BYTES: &[u8] = b"RATS";

struct StaticServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    cleaned: bool,
}

struct Browser {
    child: Child,
    profile: PathBuf,
    cleaned: bool,
}

struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    runtime_errors: Vec<&'static str>,
}

impl Drop for StaticServer {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl Cdp {
    fn open(url: &str) -> Result<Self, String> {
        let (mut socket, _) = connect(url).map_err(|_| "cdp.websocket-connect-failed".to_string())?;
        match socket.get_mut() {
            MaybeTlsStream::Plain(stream) => {
                stream.set_read_timeout(Some(TIMEOUT)).map_err(|_| "cdp.timeout-configuration-failed".to_string())?
            }
            _ => return Err("cdp.non-local-transport".to_string()),
        }
        Ok(Self {
            socket,
            next_id: 1,
            runtime_errors: Vec::new(),
        })
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.socket
            .send(Message::Text(json!({"id": id, "method": method, "params": params}).to_string().into()))
            .map_err(|_| "cdp.send-failed".to_string())?;
        loop {
            let message = self.socket.read().map_err(|_| "cdp.read-failed".to_string())?;
            let Message::Text(text) = message else {
                continue;
            };
            let value: Value = serde_json::from_str(text.as_str()).map_err(|_| "cdp.invalid-json".to_string())?;
            match value.get("method").and_then(Value::as_str) {
                Some("Runtime.exceptionThrown") => self.runtime_errors.push("runtime-exception"),
                Some("Log.entryAdded")
                    if value["params"]["entry"]["level"] == "error"
                        && matches!(
                            value["params"]["entry"]["source"].as_str(),
                            Some("javascript" | "console-api")
                        ) =>
                {
                    self.runtime_errors.push("browser-log-error");
                }
                _ => {}
            }
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if value.get("error").is_some() {
                return Err(format!("cdp.command-failed:{method}"));
            }
            return value.get("result").cloned().ok_or_else(|| format!("cdp.missing-result:{method}"));
        }
    }

    fn evaluate(&mut self, expression: &str) -> Result<Value, String> {
        let result = self.call("Runtime.evaluate", json!({"expression": expression, "returnByValue": true}))?;
        if result["exceptionDetails"].is_object() {
            return Err("cdp.evaluation-exception".to_string());
        }
        Ok(result["result"]["value"].clone())
    }

    fn wait_expression(&mut self, expression: &str) -> Result<Value, String> {
        let deadline = Instant::now() + TIMEOUT;
        while Instant::now() < deadline {
            let value = self.evaluate(expression)?;
            if value != Value::Bool(false) && !value.is_null() {
                return Ok(value);
            }
            thread::sleep(POLL);
        }
        Err("scenario.marker-timeout".to_string())
    }

    fn click(&mut self, selector: &str) -> Result<(), String> {
        let expression = format!(
            "(() => {{ const e=document.querySelector({selector:?}); if(!e) return null; const r=e.getBoundingClientRect(); return {{x:r.left+r.width/2,y:r.top+r.height/2}}; }})()"
        );
        let point = self.evaluate(&expression)?;
        let x = point["x"].as_f64().ok_or_else(|| "scenario.target-missing".to_string())?;
        let y = point["y"].as_f64().ok_or_else(|| "scenario.target-missing".to_string())?;
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mousePressed","x":x,"y":y,"button":"left","clickCount":1}),
        )?;
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mouseReleased","x":x,"y":y,"button":"left","clickCount":1}),
        )?;
        Ok(())
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("browser effects harness failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("--self-test") {
        return self_test();
    }
    if args.get(1).map(String::as_str) == Some("--hash") {
        if args.len() != 3 {
            return Err("hash.usage".to_string());
        }
        let bytes = fs::read(&args[2]).map_err(|_| "hash.read-failed".to_string())?;
        println!("{}", blake3::hash(&bytes).to_hex());
        return Ok(());
    }
    if args.len() != 5 {
        return Err("usage: browser-effects-harness <dist> <browser> <success|invalid|vault> <result>".to_string());
    }
    let dist = PathBuf::from(&args[1]);
    let browser_command = &args[2];
    let scenario = &args[3];
    if !matches!(scenario.as_str(), SUCCESS | INVALID | VAULT | SPLAT) {
        return Err("scenario.unsupported".to_string());
    }
    let result_path = PathBuf::from(&args[4]);
    if result_path.exists() {
        fs::remove_file(&result_path).map_err(|_| "result.stale-remove-failed".to_string())?;
    }
    let mut server = start_server(dist)?;
    let url = format!("http://{}/", server.addr);
    let (mut browser, websocket_url) = match launch_browser_session(browser_command, &url) {
        Ok(session) => session,
        Err(error) => {
            server.shutdown()?;
            return Err(error);
        }
    };
    let capture =
        Cdp::open(&websocket_url).and_then(|mut cdp| run_scenario(&mut cdp, scenario, &url, &browser.profile));
    let browser_cleanup = browser.shutdown();
    let server_cleanup = server.shutdown();
    browser_cleanup?;
    server_cleanup?;
    let value = capture?;
    let bytes = serde_json::to_vec_pretty(&value).map_err(|_| "result.encode-failed".to_string())?;
    if bytes.len() > MAX_RESULT_BYTES {
        return Err("result.capacity-exceeded".to_string());
    }
    if let Some(parent) = result_path.parent() {
        fs::create_dir_all(parent).map_err(|_| "result.directory-failed".to_string())?;
    }
    fs::write(result_path, bytes).map_err(|_| "result.write-failed".to_string())
}

fn run_scenario(cdp: &mut Cdp, scenario: &str, origin: &str, profile: &Path) -> Result<Value, String> {
    cdp.call("Runtime.enable", json!({}))?;
    cdp.call("Log.enable", json!({}))?;
    if scenario == SPLAT {
        return splat_scenario::run_splat_scenario(cdp);
    }
    cdp.wait_expression(
        "document.querySelector('#browser-effects-pilot')?.getAttribute('data-browser-effects-ready') === 'true'",
    )
    .map_err(|error| format!("scenario.mount:{error}"))?;
    let version = cdp.call("Browser.getVersion", json!({}))?;
    let facts = if scenario == SUCCESS {
        cdp.call(
            "Browser.setPermission",
            json!({
                "permission": {"name": "clipboard-write"},
                "setting": "granted",
                "origin": origin.trim_end_matches('/')
            }),
        )?;
        cdp.click("#browser-effects-clipboard")?;
        cdp.wait_expression(
            "document.querySelector('#browser-effects-pilot')?.getAttribute('data-browser-effects-clipboard') === 'completed'",
        )
        .map_err(|error| format!("scenario.clipboard:{error}"))?;
        set_input_file(cdp, profile, "fixture.rats", FIXTURE_BYTES)?;
        let import_outcome = cdp
            .wait_expression(
                "(() => { const value=document.querySelector('#browser-effects-pilot')?.getAttribute('data-browser-effects-import'); return value && value !== 'idle' ? value : false; })()",
            )
            .map_err(|error| format!("scenario.import:{error}"))?;
        if import_outcome != Value::String("completed".to_string()) {
            return Err(format!("scenario.import-outcome:{import_outcome}"));
        }
        cdp.click("#browser-effects-export")?;
        cdp.wait_expression(
            "document.querySelector('#browser-effects-pilot')?.getAttribute('data-browser-effects-export-cleanup') === 'true'",
        )
        .map_err(|error| format!("scenario.export:{error}"))?;
        json!({
            "clipboard": "completed",
            "import": "completed",
            "import_bytes": 4,
            "import_media_class": "bounded-text-fixture",
            "export": "initiated",
            "export_cleanup": "pass"
        })
    } else if scenario == INVALID {
        set_input_file(cdp, profile, "invalid.bin", &[255])?;
        cdp.wait_expression(
            "document.querySelector('#browser-effects-pilot')?.getAttribute('data-browser-effects-import') === 'rejected'",
        )?;
        let unchanged = cdp.evaluate(
            "(() => { const e=document.querySelector('#browser-effects-pilot'); return e?.getAttribute('data-browser-effects-clipboard') === 'idle' && e?.getAttribute('data-browser-effects-export') === 'idle' && e?.getAttribute('data-browser-effects-import-bytes') === '0'; })()",
        )?;
        if unchanged != Value::Bool(true) {
            return Err("scenario.invalid-mutated-state".to_string());
        }
        json!({"invalid_import": "rejected", "prior_state": "preserved", "mechanism_fallbacks": 0})
    } else {
        run_vault_scenario(cdp)?
    };
    if !cdp.runtime_errors.is_empty() {
        return Err(format!("scenario.console-or-runtime-error:{}", cdp.runtime_errors.join(",")));
    }
    Ok(json!({
        "schema": "rats.browser-effects-harness-result.v1",
        "scenario": scenario,
        "browser_product": version["product"],
        "protocol_version": version["protocolVersion"],
        "adapter": "met-showcase.browser-effects.v1",
        "facts": facts,
        "console_runtime": "pass"
    }))
}

fn run_vault_scenario(cdp: &mut Cdp) -> Result<Value, String> {
    if let Err(error) = cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultReady === 'true' && document.querySelectorAll('[data-vault-fixture-id]').length === 39 && document.querySelector('#arlan-vault-raster-canvas')?.dataset.vaultCanvasStatus === 'painted' && document.querySelector('#arlan-vault-material-canvas')?.dataset.vaultWebglStatus === 'mounted'",
    ) {
        let status = cdp.evaluate(
            "JSON.stringify({ready:document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultReady,rows:document.querySelectorAll('[data-vault-fixture-id]').length,canvas:document.querySelector('#arlan-vault-raster-canvas')?.dataset.vaultCanvasStatus,webgl:document.querySelector('#arlan-vault-material-canvas')?.dataset.vaultWebglStatus})",
        )?;
        return Err(format!("vault.mount:{error}:{status}"));
    }
    let unique = cdp.evaluate(
        "new Set(Array.from(document.querySelectorAll('[data-vault-fixture-id]'), element => element.dataset.vaultFixtureId)).size",
    )?;
    if unique.as_u64() != Some(39) {
        return Err("vault.fixture-identity-join".to_string());
    }
    cdp.evaluate("document.querySelector('#arlan-vault-reduced-motion')?.click()")?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultState === 'reduced-motion' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultScheduling === 'quiescent'",
    ).map_err(|error| format!("vault.reduced:{error}"))?;
    let lost = cdp.evaluate(
        "document.querySelector('#arlan-vault-material-canvas')?.dispatchEvent(new Event('webglcontextlost',{cancelable:true}))",
    )?;
    if lost != Value::Bool(false) {
        return Err("vault.context-loss-not-cancelled".to_string());
    }
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-material-canvas')?.dataset.vaultWebglStatus === 'context-lost' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultState === 'context-lost' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultScheduling === 'quiescent' && document.querySelector('#arlan-vault-graphics-diagnostic')?.textContent === 'context-lost-static-fallback'",
    )
    .map_err(|error| format!("vault.lost:{error}"))?;
    cdp.evaluate(
        "document.querySelector('#arlan-vault-material-canvas')?.dispatchEvent(new Event('webglcontextrestored'))",
    )?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultContextGeneration === '2' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultState === 'reduced-motion' && document.querySelector('#arlan-vault-material-canvas')?.dataset.vaultWebglStatus === 'mounted' && document.querySelector('#arlan-vault-graphics-diagnostic')?.textContent === 'graphics-ready'",
    ).map_err(|error| format!("vault.restored:{error}"))?;
    cdp.evaluate("document.querySelector('#arlan-vault-capability')?.click()")?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultState === 'capability-denied'",
    )
    .map_err(|error| format!("vault.denied:{error}"))?;
    cdp.evaluate("document.querySelector('#arlan-vault-cleanup')?.click()")?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-cleanup-marker')?.dataset.arlanVaultCleanup === 'pass' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultMounted === 'false' && document.querySelectorAll('[data-vault-fixture-id]').length === 0",
    ).map_err(|error| format!("vault.cleanup:{error}"))?;
    cdp.evaluate("document.querySelector('#arlan-vault-remount')?.click()")?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultMounted === 'true' && document.querySelectorAll('[data-vault-fixture-id]').length === 39",
    ).map_err(|error| format!("vault.remount:{error}"))?;
    cdp.evaluate("document.querySelector('#arlan-vault-capability')?.click()")?;
    cdp.evaluate("document.querySelector('#arlan-vault-reduced-motion')?.click()")?;
    cdp.wait_expression(
        "document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultState === 'normal' && document.querySelector('#arlan-vault-gallery')?.dataset.arlanVaultScheduling === 'active' && document.querySelector('#arlan-vault-material-canvas')?.dataset.vaultWebglStatus === 'mounted'",
    ).map_err(|error| format!("vault.final:{error}"))?;
    let visible_unsupported = cdp.evaluate(
        "Array.from(document.querySelectorAll('[data-vault-fixture-id] output')).filter(element => element.textContent.includes('unsupported')).length",
    )?;
    if visible_unsupported.as_u64() != Some(39) {
        return Err("vault.unsupported-state-hidden".to_string());
    }
    Ok(json!({
        "fixture_count": 39,
        "fixture_identity_join": "pass",
        "shared_projection": "raster-material-interactive",
        "reduced_motion": "quiescent",
        "capability_denial": "visible",
        "unsupported_rows": 39,
        "cleanup": "pass",
        "remount": "pass",
        "runtime_grade": "mounted-dom-css-representative",
        "canvas_2d": "painted",
        "webgl_setup": "compiled-linked-cleared",
        "context_loss_event": "quiescent-fallback-fresh-remount",
        "gpu_visual_grade": "runtime-no-visual-parity"
    }))
}

fn set_input_file(cdp: &mut Cdp, profile: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    let fixture = profile.join(name);
    fs::write(&fixture, bytes).map_err(|_| "scenario.fixture-write-failed".to_string())?;
    let document = cdp.call("DOM.getDocument", json!({"depth": 1}))?;
    let root = document["root"]["nodeId"].as_u64().ok_or_else(|| "scenario.document-node-missing".to_string())?;
    let input = cdp.call("DOM.querySelector", json!({"nodeId": root, "selector": "#browser-effects-import"}))?;
    let node = input["nodeId"]
        .as_u64()
        .filter(|node| *node > 0)
        .ok_or_else(|| "scenario.file-input-missing".to_string())?;
    cdp.call("DOM.setFileInputFiles", json!({"nodeId": node, "files": [fixture.to_string_lossy()]}))?;
    Ok(())
}

impl Browser {
    fn shutdown(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        if self.child.try_wait().map_err(|_| "browser.cleanup-status-failed".to_string())?.is_none() {
            self.child.kill().map_err(|_| "browser.cleanup-kill-failed".to_string())?;
        }
        self.child.wait().map_err(|_| "browser.cleanup-wait-failed".to_string())?;
        let deadline = Instant::now() + CLEANUP_TIMEOUT;
        loop {
            match fs::remove_dir_all(&self.profile) {
                Ok(()) => break,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Err(_) if Instant::now() < deadline => thread::sleep(POLL),
                Err(_) => return Err("browser.cleanup-profile-failed".to_string()),
            }
        }
        self.cleaned = true;
        Ok(())
    }
}

impl StaticServer {
    fn shutdown(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        self.stop.store(true, Ordering::SeqCst);
        TcpStream::connect_timeout(&self.addr, READ_TIMEOUT)
            .map_err(|_| "fixture.cleanup-wakeup-failed".to_string())?;
        if let Some(handle) = self.handle.take() {
            handle.join().map_err(|_| "fixture.cleanup-join-failed".to_string())?;
        }
        self.cleaned = true;
        Ok(())
    }
}

fn launch_browser_session(command: &str, url: &str) -> Result<(Browser, String), String> {
    let mut browser = launch_browser(command, url)?;
    let result = wait_for_debug_port(&mut browser).and_then(|port| wait_for_page(&mut browser, port, url));
    match result {
        Ok(websocket_url) => Ok((browser, websocket_url)),
        Err(error) => {
            browser.shutdown()?;
            Err(error)
        }
    }
}

fn launch_browser(command: &str, url: &str) -> Result<Browser, String> {
    let profile_root = PathBuf::from("/tmp");
    let profile = profile_root.join(format!("rats-browser-effects-{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    fs::create_dir_all(&profile).map_err(|_| "browser.profile-failed".to_string())?;
    let child = Command::new(command)
        .args([
            "--headless=new",
            "--enable-unsafe-swiftshader",
            "--use-angle=swiftshader",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--remote-debugging-port=0",
            &format!("--user-data-dir={}", profile.display()),
            url,
        ])
        .env("TMPDIR", &profile_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match child {
        Ok(child) => Ok(Browser {
            child,
            profile,
            cleaned: false,
        }),
        Err(_) => {
            fs::remove_dir_all(profile).map_err(|_| "browser.unavailable-cleanup-failed".to_string())?;
            Err("browser.unavailable".to_string())
        }
    }
}

fn wait_for_debug_port(browser: &mut Browser) -> Result<u16, String> {
    let deadline = Instant::now() + TIMEOUT;
    let port_file = browser.profile.join("DevToolsActivePort");
    while Instant::now() < deadline {
        if browser.child.try_wait().map_err(|_| "browser.lifecycle-check-failed".to_string())?.is_some() {
            return Err("browser.exited-before-debug-ready".to_string());
        }
        if let Ok(text) = fs::read_to_string(&port_file)
            && let Some(port) = text.lines().next().and_then(|line| line.parse::<u16>().ok())
        {
            return Ok(port);
        }
        thread::sleep(POLL);
    }
    Err("browser.debug-port-timeout".to_string())
}

fn wait_for_page(browser: &mut Browser, port: u16, expected_url: &str) -> Result<String, String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if browser.child.try_wait().map_err(|_| "browser.lifecycle-check-failed".to_string())?.is_some() {
            return Err("browser.exited-before-page-ready".to_string());
        }
        if let Ok(body) = http_get(port, "/json/list")
            && let Ok(targets) = serde_json::from_str::<Value>(&body)
            && let Some(url) = targets.as_array().and_then(|targets| {
                targets.iter().find_map(|target| {
                    (target["type"] == "page"
                        && target["url"]
                            .as_str()
                            .is_some_and(|actual| actual.starts_with(expected_url.trim_end_matches('/'))))
                    .then(|| target["webSocketDebuggerUrl"].as_str().map(ToString::to_string))
                    .flatten()
                })
            })
        {
            return Ok(url);
        }
        thread::sleep(POLL);
    }
    Err("browser.page-timeout".to_string())
}

fn http_get(port: u16, path: &str) -> Result<String, String> {
    let mut stream =
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).map_err(|_| "browser.debug-connect-failed".to_string())?;
    stream.set_read_timeout(Some(READ_TIMEOUT)).map_err(|_| "browser.debug-timeout".to_string())?;
    write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")
        .map_err(|_| "browser.debug-request-failed".to_string())?;
    let mut response = Vec::new();
    let mut buffer = [0_u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => response.extend_from_slice(&buffer[..count]),
            Err(error)
                if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut)
                    && !response.is_empty() =>
            {
                break;
            }
            Err(_) => return Err("browser.debug-response-failed".to_string()),
        }
    }
    let response = String::from_utf8(response).map_err(|_| "browser.debug-response-invalid".to_string())?;
    response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .ok_or_else(|| "browser.debug-http-invalid".to_string())
}

fn start_server(dist: PathBuf) -> Result<StaticServer, String> {
    if !dist.join("index.html").is_file() {
        return Err("fixture.bundle-missing".to_string());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| "fixture.server-bind-failed".to_string())?;
    let addr = listener.local_addr().map_err(|_| "fixture.server-address-failed".to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let handle = thread::spawn(move || serve(listener, &dist, &thread_stop));
    Ok(StaticServer {
        addr,
        stop,
        handle: Some(handle),
        cleaned: false,
    })
}

fn serve(listener: TcpListener, dist: &Path, stop: &AtomicBool) {
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(mut stream) = stream {
            let _ = serve_one(&mut stream, dist);
        }
    }
}

fn serve_one(stream: &mut TcpStream, dist: &Path) -> Result<(), String> {
    stream.set_read_timeout(Some(READ_TIMEOUT)).map_err(|_| "fixture.server-timeout".to_string())?;
    let mut buffer = [0_u8; 8192];
    let count = stream.read(&mut buffer).map_err(|_| "fixture.server-read".to_string())?;
    let request = String::from_utf8_lossy(&buffer[..count]);
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| "fixture.server-request".to_string())?;
    // A static route ignores the query string and fragment: the splat timing
    // phase is served from `/?splat_1m=1&splat_only=1m`.
    let path_target = target.split(['?', '#']).next().unwrap_or(target);
    let relative = if path_target == "/" {
        PathBuf::from("index.html")
    } else {
        PathBuf::from(path_target.trim_start_matches('/'))
    };
    if relative.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err("fixture.server-path".to_string());
    }
    let path = dist.join(&relative);
    let (status, body) = match fs::read(&path) {
        Ok(body) => ("200 OK", body),
        Err(_) => ("404 Not Found", b"not found".to_vec()),
    };
    let content_type = match path.extension().and_then(|value| value.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        _ => "application/octet-stream",
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .map_err(|_| "fixture.server-write".to_string())?;
    stream.write_all(&body).map_err(|_| "fixture.server-write".to_string())
}

fn self_test() -> Result<(), String> {
    if MAX_RESULT_BYTES < FIXTURE_BYTES.len() || SUCCESS == INVALID || VAULT == SUCCESS {
        return Err("self-test.constants".to_string());
    }
    let unsafe_paths = [Path::new("../secret"), Path::new("/absolute")];
    if unsafe_paths
        .iter()
        .any(|path| path.components().all(|component| matches!(component, Component::Normal(_))))
    {
        return Err("self-test.path-policy".to_string());
    }
    let bounded = json!({"scenario":"success","facts":{"import_bytes":4}});
    let encoded = serde_json::to_vec(&bounded).map_err(|_| "self-test.encode".to_string())?;
    if encoded.len() >= MAX_RESULT_BYTES || String::from_utf8_lossy(&encoded).contains("RATS") {
        return Err("self-test.privacy".to_string());
    }
    Ok(())
}
