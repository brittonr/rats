use std::env;
use std::ffi::OsString;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const USAGE: &str = "usage: subwayrat-web-browser-smoke <dist-dir> <browser-command> <artifact-dir> [render|enter|escape|pointer]";
const MIN_ARG_COUNT: usize = 4;
const MAX_ARG_COUNT: usize = 5;
const DIST_ARG_INDEX: usize = 1;
const BROWSER_ARG_INDEX: usize = 2;
const ARTIFACT_ARG_INDEX: usize = 3;
const MODE_ARG_INDEX: usize = 4;
const MODE_RENDER: &str = "render";
const MODE_ENTER: &str = "enter";
const MODE_ESCAPE: &str = "escape";
const MODE_POINTER: &str = "pointer";
const INDEX_HTML_FILE: &str = "index.html";
const DOM_ARTIFACT_FILE: &str = "browser-smoke-dom.html";
const STDERR_ARTIFACT_FILE: &str = "browser-smoke-stderr.log";
const RENDERED_TEXT_ARTIFACT_FILE: &str = "browser-smoke-rendered.txt";
const CHROMIUM_PROFILE_DIR: &str = "chromium-profile";
const CHROMIUM_TMP_PARENT: &str = "/tmp";
const CHROMIUM_TMP_DIR_PREFIX: &str = "rats-subwayrat-web-smoke-";
const TMPDIR_ENV: &str = "TMPDIR";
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
const VIRTUAL_TIME_BUDGET_MILLIS: u64 = 5_000;
const CHROMIUM_HEADLESS_ARG: &str = "--headless=new";
const CHROMIUM_DISABLE_GPU_ARG: &str = "--disable-gpu";
const CHROMIUM_NO_SANDBOX_ARG: &str = "--no-sandbox";
const CHROMIUM_DISABLE_DEV_SHM_ARG: &str = "--disable-dev-shm-usage";
const CHROMIUM_ENABLE_LOGGING_ARG: &str = "--enable-logging=stderr";
const CHROMIUM_LOG_LEVEL_ARG: &str = "--v=0";
const CHROMIUM_DUMP_DOM_ARG: &str = "--dump-dom";
const CHROMIUM_USER_DATA_DIR_PREFIX: &str = "--user-data-dir=";
const CHROMIUM_VIRTUAL_TIME_PREFIX: &str = "--virtual-time-budget=";
const HTML_MODULE_SCRIPT_MARKER: &str = "<script type=\"module\">";
const SPAN_OPEN_MARKER: &str = "<span";
const SPAN_CLOSE_MARKER: &str = "</span>";
const TAG_CLOSE_MARKER: char = '>';
const INTERACTION_DONE_MARKER: &str = "data-interaction-smoke=\"done\"";
const KNOWN_CHROMIUM_SRI_WARNING: &str =
    "The `integrity` attribute is currently ignored for preload destinations";
const CHROMIUM_CONSOLE_MARKER: &str = "INFO:CONSOLE";
const RUNTIME_ERROR_PATTERNS: &[&str] = &[
    "Uncaught",
    "TypeError:",
    "ReferenceError:",
    "RuntimeError:",
    "WebAssembly.instantiate",
    "Failed to load resource",
    "net::ERR",
];
const REQUIRED_RENDERED_LABELS: &[&str] = &[
    "Subwayrat Ratzilla web showcase",
    "fixtures",
    "chrome.shell",
    "Chrome shell",
    "docs/subwayrat-web-renderer.md",
    "web input",
    "last action=none",
];
const ACTION_ACTIVATE_LABEL: &str = "last action=activate; diagnostic=none; modifiers=none";
const ACTION_CANCEL_LABEL: &str = "last action=cancel; diagnostic=none; modifiers=none";
const ACTION_POINTER_ROUTE_LABEL: &str =
    "last action=pointer.route; diagnostic=none; modifiers=Ctrl+Alt+Shift";
const HTML_CONTENT_TYPE: &str = "text/html; charset=utf-8";
const JS_CONTENT_TYPE: &str = "text/javascript; charset=utf-8";
const WASM_CONTENT_TYPE: &str = "application/wasm";
const CSS_CONTENT_TYPE: &str = "text/css; charset=utf-8";
const TEXT_CONTENT_TYPE: &str = "text/plain; charset=utf-8";
const HTML_EXTENSION: &str = "html";
const JS_EXTENSION: &str = "js";
const WASM_EXTENSION: &str = "wasm";
const CSS_EXTENSION: &str = "css";
const INTERACTION_SCRIPT_PREFIX: &str = r#"<script>
window.addEventListener('TrunkApplicationStarted', function () {
  const INITIAL_WAIT_MS = 100;
  const SNAPSHOT_WAIT_MS = 1000;
  const POINTER_OFFSET_PX = 10;
  const PRIMARY_BUTTON = 0;
  const PRIMARY_BUTTONS = 1;
  const RELEASED_BUTTONS = 0;
  const MODIFIER_ACTIVE = true;
  function interactionGrid() {
    return document.getElementById('grid') || document.body;
  }
  function renderedText() {
    return Array.from(document.querySelectorAll('#grid span')).map(function (span) {
      return span.textContent || '';
    }).join('');
  }
  function finishInteraction() {
    document.body.setAttribute('data-rendered-text', renderedText());
    document.body.setAttribute('data-interaction-smoke', 'done');
  }
  function dispatchKeyboard(grid, key, code) {
    if (grid.focus) {
      grid.focus();
    }
    grid.dispatchEvent(new KeyboardEvent('keydown', {
      key: key,
      code: code,
      bubbles: true,
      cancelable: true,
      composed: true,
    }));
  }
  function dispatchPrimaryPointer(grid) {
    const rect = grid.getBoundingClientRect();
    const x = rect.left + POINTER_OFFSET_PX;
    const y = rect.top + POINTER_OFFSET_PX;
    grid.dispatchEvent(new MouseEvent('mousedown', {
      bubbles: true,
      cancelable: true,
      composed: true,
      button: PRIMARY_BUTTON,
      buttons: PRIMARY_BUTTONS,
      ctrlKey: MODIFIER_ACTIVE,
      altKey: MODIFIER_ACTIVE,
      shiftKey: MODIFIER_ACTIVE,
      clientX: x,
      clientY: y,
    }));
    grid.dispatchEvent(new MouseEvent('mouseup', {
      bubbles: true,
      cancelable: true,
      composed: true,
      button: PRIMARY_BUTTON,
      buttons: RELEASED_BUTTONS,
      ctrlKey: MODIFIER_ACTIVE,
      altKey: MODIFIER_ACTIVE,
      shiftKey: MODIFIER_ACTIVE,
      clientX: x,
      clientY: y,
    }));
    grid.dispatchEvent(new MouseEvent('click', {
      bubbles: true,
      cancelable: true,
      composed: true,
      button: PRIMARY_BUTTON,
      buttons: PRIMARY_BUTTONS,
      ctrlKey: MODIFIER_ACTIVE,
      altKey: MODIFIER_ACTIVE,
      shiftKey: MODIFIER_ACTIVE,
      clientX: x,
      clientY: y,
    }));
  }
  setTimeout(function () {
    const grid = interactionGrid();
"#;
const INTERACTION_SCRIPT_SUFFIX: &str = r#"
    setTimeout(finishInteraction, SNAPSHOT_WAIT_MS);
  }, INITIAL_WAIT_MS);
});
</script>
"#;

#[derive(Debug, Clone)]
struct SmokeConfig {
    dist_dir: PathBuf,
    browser_command: String,
    artifact_dir: PathBuf,
    mode: SmokeMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmokeMode {
    Render,
    Interaction(InteractionScenario),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractionScenario {
    Enter,
    Escape,
    Pointer,
}

impl SmokeMode {
    fn label(self) -> &'static str {
        match self {
            Self::Render => MODE_RENDER,
            Self::Interaction(scenario) => scenario.label(),
        }
    }
}

impl InteractionScenario {
    fn label(self) -> &'static str {
        match self {
            Self::Enter => MODE_ENTER,
            Self::Escape => MODE_ESCAPE,
            Self::Pointer => MODE_POINTER,
        }
    }

    fn expected_rendered_label(self) -> &'static str {
        match self {
            Self::Enter => ACTION_ACTIVATE_LABEL,
            Self::Escape => ACTION_CANCEL_LABEL,
            Self::Pointer => ACTION_POINTER_ROUTE_LABEL,
        }
    }

    fn javascript_dispatch(self) -> &'static str {
        match self {
            Self::Enter => "    dispatchKeyboard(grid, 'Enter', 'Enter');",
            Self::Escape => "    dispatchKeyboard(grid, 'Escape', 'Escape');",
            Self::Pointer => "    dispatchPrimaryPointer(grid);",
        }
    }
}

#[derive(Debug)]
struct BrowserOutput {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

struct StaticServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

impl Drop for StaticServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&self.addr, SERVER_SHUTDOWN_TIMEOUT);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(error) => {
            eprintln!("browser smoke failed: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), String> {
    let config = parse_config(env::args_os().collect())?;
    validate_dist(&config.dist_dir)?;
    fs::create_dir_all(&config.artifact_dir).map_err(|error| {
        format!(
            "failed to create artifact dir {}: {error}",
            config.artifact_dir.display()
        )
    })?;
    let server = start_static_server(config.dist_dir.clone(), config.mode)?;
    let url = format!("http://{}/", server.addr);
    let output = run_browser(&config, &url)?;
    validate_browser_output(&output)?;
    let dom = String::from_utf8_lossy(&output.stdout);
    validate_dom(&dom)?;
    let rendered_text = extract_rendered_span_text(&dom);
    fs::write(
        config.artifact_dir.join(RENDERED_TEXT_ARTIFACT_FILE),
        rendered_text.as_bytes(),
    )
    .map_err(|error| format!("failed to write rendered text artifact: {error}"))?;
    validate_mode_output(config.mode, &dom, &rendered_text)?;
    println!(
        "browser smoke passed: mode={} url={url} dom={} stderr={} rendered={}",
        config.mode.label(),
        config.artifact_dir.join(DOM_ARTIFACT_FILE).display(),
        config.artifact_dir.join(STDERR_ARTIFACT_FILE).display(),
        config
            .artifact_dir
            .join(RENDERED_TEXT_ARTIFACT_FILE)
            .display()
    );
    Ok(())
}

fn parse_config(args: Vec<OsString>) -> Result<SmokeConfig, String> {
    if args.len() < MIN_ARG_COUNT || args.len() > MAX_ARG_COUNT {
        return Err(USAGE.to_string());
    }
    Ok(SmokeConfig {
        dist_dir: PathBuf::from(&args[DIST_ARG_INDEX]),
        browser_command: args[BROWSER_ARG_INDEX].to_string_lossy().trim().to_string(),
        artifact_dir: PathBuf::from(&args[ARTIFACT_ARG_INDEX]),
        mode: parse_mode(&args)?,
    })
}

fn parse_mode(args: &[OsString]) -> Result<SmokeMode, String> {
    if args.len() == MIN_ARG_COUNT {
        return Ok(SmokeMode::Render);
    }
    let mode = args[MODE_ARG_INDEX].to_string_lossy();
    parse_mode_label(mode.trim())
}

fn parse_mode_label(mode: &str) -> Result<SmokeMode, String> {
    match mode {
        MODE_RENDER => Ok(SmokeMode::Render),
        MODE_ENTER => Ok(SmokeMode::Interaction(InteractionScenario::Enter)),
        MODE_ESCAPE => Ok(SmokeMode::Interaction(InteractionScenario::Escape)),
        MODE_POINTER => Ok(SmokeMode::Interaction(InteractionScenario::Pointer)),
        other => Err(format!("unsupported browser smoke mode `{other}`; {USAGE}")),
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
        .map_err(|error| format!("failed to bind smoke server: {error}"))?;
    let addr = listener
        .local_addr()
        .map_err(|error| format!("failed to read smoke server address: {error}"))?;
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
    match mode {
        SmokeMode::Render => bytes,
        SmokeMode::Interaction(scenario) if relative_path == Path::new(INDEX_HTML_FILE) => {
            inject_interaction_script_bytes(bytes, scenario)
        }
        SmokeMode::Interaction(_) => bytes,
    }
}

fn inject_interaction_script_bytes(bytes: Vec<u8>, scenario: InteractionScenario) -> Vec<u8> {
    match String::from_utf8(bytes) {
        Ok(html) => inject_interaction_script(&html, scenario).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_interaction_script(html: &str, scenario: InteractionScenario) -> String {
    let script = interaction_script(scenario);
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

fn interaction_script(scenario: InteractionScenario) -> String {
    format!(
        "{INTERACTION_SCRIPT_PREFIX}{}{INTERACTION_SCRIPT_SUFFIX}",
        scenario.javascript_dispatch()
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

fn run_browser(config: &SmokeConfig, url: &str) -> Result<BrowserOutput, String> {
    let dom_path = config.artifact_dir.join(DOM_ARTIFACT_FILE);
    let stderr_path = config.artifact_dir.join(STDERR_ARTIFACT_FILE);
    let chromium_tmp_dir = create_chromium_tmp_dir()?;
    let chromium_profile_dir = create_clean_scratch_dir(
        config.artifact_dir.join(CHROMIUM_PROFILE_DIR),
        "chromium profile dir",
    )?;
    let stdout_file = File::create(&dom_path)
        .map_err(|error| format!("failed to create DOM artifact: {error}"))?;
    let stderr_file = File::create(&stderr_path)
        .map_err(|error| format!("failed to create browser stderr artifact: {error}"))?;
    let virtual_time_arg = format!("{CHROMIUM_VIRTUAL_TIME_PREFIX}{VIRTUAL_TIME_BUDGET_MILLIS}");
    let user_data_dir_arg = format!(
        "{CHROMIUM_USER_DATA_DIR_PREFIX}{}",
        chromium_profile_dir.path().display()
    );
    let mut child = Command::new(&config.browser_command)
        .args([
            CHROMIUM_HEADLESS_ARG,
            CHROMIUM_DISABLE_GPU_ARG,
            CHROMIUM_NO_SANDBOX_ARG,
            CHROMIUM_DISABLE_DEV_SHM_ARG,
            CHROMIUM_ENABLE_LOGGING_ARG,
            CHROMIUM_LOG_LEVEL_ARG,
            &virtual_time_arg,
            &user_data_dir_arg,
            CHROMIUM_DUMP_DOM_ARG,
            url,
        ])
        .env(TMPDIR_ENV, chromium_tmp_dir.path())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .map_err(|error| {
            format!(
                "failed to launch browser command `{}`: {error}",
                config.browser_command
            )
        })?;
    let started = Instant::now();
    let status = loop {
        match child
            .try_wait()
            .map_err(|error| format!("failed to poll browser: {error}"))?
        {
            Some(status) => break status,
            None if started.elapsed() >= BROWSER_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "browser command timed out after {:?}: {}",
                    BROWSER_TIMEOUT, config.browser_command
                ));
            }
            None => thread::sleep(BROWSER_POLL_INTERVAL),
        }
    };
    let stdout =
        fs::read(&dom_path).map_err(|error| format!("failed to read DOM artifact: {error}"))?;
    let stderr = fs::read(&stderr_path)
        .map_err(|error| format!("failed to read browser stderr artifact: {error}"))?;
    Ok(BrowserOutput {
        status,
        stdout,
        stderr,
    })
}

fn create_chromium_tmp_dir() -> Result<ScratchDir, String> {
    create_clean_scratch_dir(
        PathBuf::from(CHROMIUM_TMP_PARENT)
            .join(format!("{CHROMIUM_TMP_DIR_PREFIX}{}", std::process::id())),
        "chromium tmp dir",
    )
}

fn create_clean_scratch_dir(path: PathBuf, label: &str) -> Result<ScratchDir, String> {
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path)
        .map_err(|error| format!("failed to create {label} {}: {error}", path.display()))?;
    Ok(ScratchDir { path })
}

fn validate_browser_output(output: &BrowserOutput) -> Result<(), String> {
    if !output.status.success() {
        return Err(format!("browser exited with status {}", output.status));
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let console_failures = unexpected_console_lines(&stderr);
    if !console_failures.is_empty() {
        return Err(format!(
            "unexpected browser console output: {}",
            console_failures.join(" | ")
        ));
    }
    let runtime_failures = runtime_error_lines(&stderr);
    if !runtime_failures.is_empty() {
        return Err(format!(
            "browser runtime error output: {}",
            runtime_failures.join(" | ")
        ));
    }
    Ok(())
}

fn validate_dom(dom: &str) -> Result<(), String> {
    if !dom.contains("id=\"grid\"") {
        return Err("rendered DOM did not contain the Ratzilla grid".to_string());
    }
    Ok(())
}

fn validate_mode_output(mode: SmokeMode, dom: &str, rendered_text: &str) -> Result<(), String> {
    match mode {
        SmokeMode::Render => validate_rendered_text(rendered_text),
        SmokeMode::Interaction(scenario) => {
            validate_interaction_output(scenario, dom, rendered_text)
        }
    }
}

fn validate_rendered_text(rendered_text: &str) -> Result<(), String> {
    let missing = missing_required_labels(rendered_text);
    if !missing.is_empty() {
        return Err(format!(
            "rendered DOM text missed expected labels: {}",
            missing.join(", ")
        ));
    }
    Ok(())
}

fn validate_interaction_output(
    scenario: InteractionScenario,
    dom: &str,
    rendered_text: &str,
) -> Result<(), String> {
    if !dom.contains(INTERACTION_DONE_MARKER) {
        return Err(format!(
            "interaction scenario `{}` did not complete before DOM dump",
            scenario.label()
        ));
    }
    let expected = scenario.expected_rendered_label();
    if !rendered_text.contains(expected) {
        return Err(format!(
            "interaction scenario `{}` missed expected rendered label `{expected}`",
            scenario.label()
        ));
    }
    Ok(())
}

fn missing_required_labels(rendered_text: &str) -> Vec<&'static str> {
    REQUIRED_RENDERED_LABELS
        .iter()
        .copied()
        .filter(|label| !rendered_text.contains(label))
        .collect()
}

fn extract_rendered_span_text(dom: &str) -> String {
    let mut rendered = String::new();
    let mut cursor = 0;
    while let Some(relative_span_start) = dom[cursor..].find(SPAN_OPEN_MARKER) {
        let span_start = cursor + relative_span_start;
        let Some(relative_tag_end) = dom[span_start..].find(TAG_CLOSE_MARKER) else {
            break;
        };
        let text_start = span_start + relative_tag_end + TAG_CLOSE_MARKER.len_utf8();
        let Some(relative_span_end) = dom[text_start..].find(SPAN_CLOSE_MARKER) else {
            break;
        };
        let span_end = text_start + relative_span_end;
        rendered.push_str(&decode_html_entities(&dom[text_start..span_end]));
        cursor = span_end + SPAN_CLOSE_MARKER.len();
    }
    rendered
}

fn decode_html_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn unexpected_console_lines(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|line| line.contains(CHROMIUM_CONSOLE_MARKER))
        .filter(|line| !line.contains(KNOWN_CHROMIUM_SRI_WARNING))
        .map(str::to_string)
        .collect()
}

fn runtime_error_lines(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|line| {
            RUNTIME_ERROR_PATTERNS
                .iter()
                .any(|pattern| line.contains(pattern))
        })
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_SPAN_DOM: &str =
        r#"<div id="grid"><span>Subwayrat &amp; Ratzilla</span><span>&lt;ready&gt;</span></div>"#;
    const KNOWN_CONSOLE_WARNING: &str = r#"[1:1:INFO:CONSOLE:43] "The `integrity` attribute is currently ignored for preload destinations that do not support subresource integrity.""#;
    const UNEXPECTED_CONSOLE_ERROR: &str =
        r#"[1:1:INFO:CONSOLE:1] "Uncaught Error: smoke failure", source: http://127.0.0.1/ (1)"#;
    const SAMPLE_HTML: &str = r#"<!doctype html><html><head><script type="module">init();</script></head><body></body></html>"#;

    #[test]
    fn config_parser_defaults_to_render_mode() {
        let config = parse_config(vec![
            OsString::from("smoke"),
            OsString::from("dist"),
            OsString::from("chromium"),
            OsString::from("artifacts"),
        ])
        .expect("default render mode config parses");

        assert_eq!(config.mode, SmokeMode::Render);
    }

    #[test]
    fn config_parser_accepts_interaction_modes() {
        let config = parse_config(vec![
            OsString::from("smoke"),
            OsString::from("dist"),
            OsString::from("chromium"),
            OsString::from("artifacts"),
            OsString::from(MODE_POINTER),
        ])
        .expect("pointer interaction mode config parses");

        assert_eq!(
            config.mode,
            SmokeMode::Interaction(InteractionScenario::Pointer)
        );
    }

    #[test]
    fn config_parser_rejects_unsupported_mode() {
        let error = parse_mode_label("double-click").expect_err("unsupported mode is rejected");

        assert!(error.contains("unsupported browser smoke mode"));
    }

    #[test]
    fn span_text_extraction_decodes_entities() {
        let rendered = extract_rendered_span_text(SAMPLE_SPAN_DOM);

        assert_eq!(rendered, "Subwayrat & Ratzilla<ready>");
    }

    #[test]
    fn interaction_script_is_injected_before_module_script() {
        let injected = inject_interaction_script(SAMPLE_HTML, InteractionScenario::Escape);
        let script_index = injected
            .find("dispatchKeyboard(grid, 'Escape', 'Escape')")
            .expect("injected script includes escape dispatch");
        let module_index = injected
            .find(HTML_MODULE_SCRIPT_MARKER)
            .expect("module script marker remains present");

        assert!(script_index < module_index);
    }

    #[test]
    fn interaction_script_falls_back_to_appending_when_marker_is_missing() {
        let injected = inject_interaction_script("<body></body>", InteractionScenario::Pointer);

        assert!(injected.contains("dispatchPrimaryPointer(grid)"));
    }

    #[test]
    fn required_label_check_accepts_complete_smoke_text() {
        let rendered = REQUIRED_RENDERED_LABELS.join(" ");

        assert!(missing_required_labels(&rendered).is_empty());
    }

    #[test]
    fn required_label_check_rejects_missing_widget_text() {
        let rendered = "Subwayrat Ratzilla web showcase fixtures web input last action=none";

        assert_eq!(
            missing_required_labels(rendered),
            vec![
                "chrome.shell",
                "Chrome shell",
                "docs/subwayrat-web-renderer.md"
            ]
        );
    }

    #[test]
    fn interaction_validation_accepts_expected_actions() {
        let dom = format!("<body {INTERACTION_DONE_MARKER}></body>");

        validate_interaction_output(InteractionScenario::Enter, &dom, ACTION_ACTIVATE_LABEL)
            .expect("enter action validates");
        validate_interaction_output(InteractionScenario::Escape, &dom, ACTION_CANCEL_LABEL)
            .expect("escape action validates");
        validate_interaction_output(
            InteractionScenario::Pointer,
            &dom,
            ACTION_POINTER_ROUTE_LABEL,
        )
        .expect("pointer action validates");
    }

    #[test]
    fn interaction_validation_rejects_incomplete_or_wrong_action() {
        let complete_dom = format!("<body {INTERACTION_DONE_MARKER}></body>");
        let missing_done = "<body></body>";

        assert!(
            validate_interaction_output(
                InteractionScenario::Enter,
                missing_done,
                ACTION_ACTIVATE_LABEL
            )
            .is_err()
        );
        assert!(
            validate_interaction_output(
                InteractionScenario::Escape,
                &complete_dom,
                ACTION_ACTIVATE_LABEL
            )
            .is_err()
        );
    }

    #[test]
    fn request_target_sanitizer_accepts_root_and_assets() {
        assert_eq!(
            sanitize_request_target("/"),
            Some(PathBuf::from(INDEX_HTML_FILE))
        );
        assert_eq!(
            sanitize_request_target("/rat-ratzilla_bg.wasm?cache=1"),
            Some(PathBuf::from("rat-ratzilla_bg.wasm"))
        );
    }

    #[test]
    fn request_target_sanitizer_rejects_traversal_and_windows_paths() {
        assert_eq!(sanitize_request_target("/../Cargo.toml"), None);
        assert_eq!(sanitize_request_target("/nested/.."), None);
        assert_eq!(sanitize_request_target("/nested\\asset.js"), None);
    }

    #[test]
    fn response_body_injects_only_interaction_index_html() {
        let html = SAMPLE_HTML.as_bytes().to_vec();
        let js = "console.log('ok');".as_bytes().to_vec();
        let injected = response_file_body(
            Path::new(INDEX_HTML_FILE),
            html,
            SmokeMode::Interaction(InteractionScenario::Enter),
        );
        let unchanged = response_file_body(
            Path::new("rat-ratzilla.js"),
            js.clone(),
            SmokeMode::Interaction(InteractionScenario::Enter),
        );

        assert!(
            String::from_utf8(injected)
                .expect("injected html is utf8")
                .contains("dispatchKeyboard(grid, 'Enter', 'Enter')")
        );
        assert_eq!(unchanged, js);
    }

    #[test]
    fn console_filter_ignores_known_chromium_integrity_warning() {
        assert!(unexpected_console_lines(KNOWN_CONSOLE_WARNING).is_empty());
    }

    #[test]
    fn console_filter_rejects_unexpected_browser_console_output() {
        assert_eq!(
            unexpected_console_lines(UNEXPECTED_CONSOLE_ERROR),
            vec![UNEXPECTED_CONSOLE_ERROR.to_string()]
        );
    }

    #[test]
    fn runtime_error_filter_rejects_uncaught_browser_errors() {
        assert_eq!(
            runtime_error_lines(UNEXPECTED_CONSOLE_ERROR),
            vec![UNEXPECTED_CONSOLE_ERROR.to_string()]
        );
    }
}
