use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";
const RATZILLA_SCRIPT: &str = r#"<script>
(function () {
  let started = false;
  function start() {
    if (started) { return; }
    const grid = document.getElementById('grid');
    if (!grid || document.body.getAttribute('data-ratzilla-lifecycle') !== 'mounted') {
      setTimeout(start, 50); return;
    }
    started = true;
    if (grid.focus) { grid.focus(); }
    grid.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', code:'Enter', bubbles:true, cancelable:true, composed:true}));
    setTimeout(function () {
      document.body.setAttribute('data-delivery-text', Array.from(document.querySelectorAll('#grid span')).map(function(s){return s.textContent || '';}).join(''));
      document.body.setAttribute('data-interaction-smoke', 'done');
    }, 800);
  }
  window.addEventListener('TrunkApplicationStarted', start);
  window.addEventListener('load', start);
  setTimeout(start, 50);
})();
</script>"#;
const METEORITE_SCRIPT: &str = r#"<script>
window.addEventListener('load', function () {
  function action(name) { return document.querySelector('[data-met-runtime-action="' + name + '"] button'); }
  setTimeout(function () {
    const panel = document.querySelector('[data-met-runtime-panel="true"]');
    const theme = action('theme'); const pointer = action('pointer'); const tab = action('tab');
    if (!panel || !theme || !pointer || !tab) { document.body.setAttribute('data-interaction-smoke', 'missing-target'); return; }
    theme.click(); pointer.click(); tab.click(); panel.focus();
    panel.dispatchEvent(new KeyboardEvent('keydown', {key:'Enter', code:'Enter', bubbles:true, cancelable:true, composed:true}));
    const pilot = document.querySelector('#browser-effects-pilot');
    const input = document.querySelector('#browser-effects-import');
    if (!pilot || !input) { document.body.setAttribute('data-interaction-smoke', 'missing-effect-target'); return; }
    const invalidFile = new File([new Uint8Array([255])], 'invalid.bin', {type:'application/octet-stream'});
    const transfer = new DataTransfer(); transfer.items.add(invalidFile); input.files = transfer.files;
    input.dispatchEvent(new Event('change', {bubbles:true}));
    let attempts = 30;
    const observe = function () {
      const rejected = pilot.getAttribute('data-browser-effects-import') === 'rejected';
      const preserved = pilot.getAttribute('data-browser-effects-clipboard') === 'idle' &&
        pilot.getAttribute('data-browser-effects-export') === 'idle' &&
        pilot.getAttribute('data-browser-effects-import-bytes') === '0';
      if (rejected) {
        document.body.setAttribute('data-delivery-effect', preserved ? 'invalid-preserved' : 'invalid-mutated');
        document.body.setAttribute('data-interaction-smoke', preserved ? 'done' : 'effect-failed');
      } else if (attempts-- > 0) { setTimeout(observe, 100); }
      else { document.body.setAttribute('data-interaction-smoke', 'effect-timeout'); }
    };
    observe();
  }, 1000);
});
</script>"#;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Entrypoint {
    Ratzilla,
    Meteorite,
}

impl Entrypoint {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "rat-ratzilla" => Ok(Self::Ratzilla),
            "met-showcase" => Ok(Self::Meteorite),
            other => Err(format!("unsupported entrypoint `{other}`")),
        }
    }

    fn script(self) -> &'static str {
        match self {
            Self::Ratzilla => RATZILLA_SCRIPT,
            Self::Meteorite => METEORITE_SCRIPT,
        }
    }

    fn validate(self, output: &str) -> Result<(), String> {
        if !output.contains("data-interaction-smoke") || !output.contains("done") {
            return Err("interaction completion was not observed".into());
        }
        match self {
            Self::Ratzilla => {
                for marker in [
                    "data-ratzilla-lifecycle",
                    "mounted",
                    "data-ratzilla-core-input",
                    "data-ratzilla-fixture-state",
                    "accepted=1",
                ] {
                    if !output.contains(marker) {
                        return Err(format!("Ratzilla output missed `{marker}`"));
                    }
                }
            }
            Self::Meteorite => {
                for marker in [
                    "data-met-showcase-ready",
                    "data-met-runtime-pointer",
                    "data-met-runtime-keyboard",
                    "data-met-runtime-tab",
                    "details",
                    "data-delivery-effect",
                    "invalid-preserved",
                ] {
                    if !output.contains(marker) {
                        return Err(format!("Meteorite output missed `{marker}`"));
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Config {
    dist: PathBuf,
    engine: String,
    entrypoint: Entrypoint,
    base_path: String,
    artifact_dir: PathBuf,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("browser delivery smoke failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let config = parse_config()?;
    fs::create_dir_all(&config.artifact_dir).map_err(|error| error.to_string())?;
    if !config.dist.join("index.html").is_file() {
        return Err("bundle has no index.html".into());
    }

    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let address = listener.local_addr().map_err(|error| error.to_string())?;
    listener
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let server_stop = Arc::clone(&stop);
    let server_requests = Arc::clone(&requests);
    let dist = config.dist.clone();
    let base_path = config.base_path.clone();
    let script = config.entrypoint.script();
    let server = thread::spawn(move || {
        serve(
            listener,
            &dist,
            &base_path,
            script,
            server_stop,
            server_requests,
        )
    });

    let url = format!(
        "http://{address}{}{suffix}",
        config.base_path,
        suffix = if config.base_path.ends_with('/') {
            ""
        } else {
            "/"
        }
    );
    let output = match config.engine.as_str() {
        "chromium" => run_chromium(&url, &config.artifact_dir)?,
        "firefox" => run_firefox(&url, config.entrypoint, &config.artifact_dir)?,
        other => return Err(format!("unsupported engine `{other}`")),
    };
    fs::write(
        config.artifact_dir.join("candidate-result.txt"),
        bounded(&output, 65_536),
    )
    .map_err(|error| error.to_string())?;
    config.entrypoint.validate(&output)?;

    stop.store(true, Ordering::SeqCst);
    server
        .join()
        .map_err(|_| "server thread panicked".to_string())??;
    let requests = requests
        .lock()
        .map_err(|_| "request log poisoned".to_string())?;
    if !requests.iter().any(|request| request.ends_with(".wasm"))
        || !requests.iter().any(|request| request.ends_with(".js"))
    {
        return Err(format!("runtime requests lacked JS or WASM: {requests:?}"));
    }
    fs::write(
        config.artifact_dir.join("requests.txt"),
        requests.join("\n") + "\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        config.artifact_dir.join("result.txt"),
        bounded(&output, 16_384),
    )
    .map_err(|error| error.to_string())?;
    println!(
        "browser delivery smoke passed: entrypoint={:?} engine={} base={} requests={}",
        config.entrypoint,
        config.engine,
        config.base_path,
        requests.len()
    );
    Ok(())
}

fn parse_config() -> Result<Config, String> {
    let arguments = env::args().collect::<Vec<_>>();
    if arguments.len() != 6 {
        return Err("usage: browser-delivery-smoke <dist> <chromium|firefox> <rat-ratzilla|met-showcase> </base> <artifact-dir>".into());
    }
    let dist = PathBuf::from(&arguments[1]);
    let base_path = if arguments[4] == "/" {
        "/".to_string()
    } else {
        arguments[4].trim_end_matches('/').to_string()
    };
    if !base_path.starts_with('/') || base_path.contains("..") || base_path.contains("//") {
        return Err("base path must be an absolute URL path without traversal".into());
    }
    Ok(Config {
        dist,
        engine: arguments[2].clone(),
        entrypoint: Entrypoint::parse(&arguments[3])?,
        base_path,
        artifact_dir: PathBuf::from(&arguments[5]),
    })
}

fn serve(
    listener: TcpListener,
    dist: &Path,
    base_path: &str,
    script: &str,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
) -> Result<(), String> {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if let Err(error) = respond(&mut stream, dist, base_path, script, &requests) {
                    eprintln!("delivery server request failed: {error}");
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

fn respond(
    stream: &mut TcpStream,
    dist: &Path,
    base_path: &str,
    script: &str,
    requests: &Arc<Mutex<Vec<String>>>,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|error| error.to_string())?;
    let mut buffer = [0_u8; 16_384];
    let count = stream
        .read(&mut buffer)
        .map_err(|error| error.to_string())?;
    let request = String::from_utf8_lossy(&buffer[..count]);
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let target = target.split('?').next().unwrap_or(target);
    if target == "/favicon.ico" {
        stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    let prefix = format!("{}/", base_path.trim_end_matches('/'));
    let relative = if target == base_path || target == prefix {
        "index.html"
    } else {
        target
            .strip_prefix(&prefix)
            .ok_or_else(|| format!("request escaped configured base: {target}"))?
    };
    if Path::new(relative)
        .components()
        .any(|component| !matches!(component, Component::Normal(_) | Component::CurDir))
    {
        return Err(format!("unsafe request target: {target}"));
    }
    let path = dist.join(relative);
    if relative == "favicon.ico" && !path.is_file() {
        stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
    let mut body = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if relative == "index.html" {
        let html = String::from_utf8(body).map_err(|error| error.to_string())?;
        body = html
            .replace("</body>", &format!("{script}</body>"))
            .into_bytes();
    }
    let mime = mime_type(&path)?;
    requests
        .lock()
        .map_err(|_| "request log poisoned".to_string())?
        .push(relative.to_string());
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nContent-Security-Policy: {CSP}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(headers.as_bytes())
        .and_then(|()| stream.write_all(&body))
        .map_err(|error| error.to_string())
}

fn mime_type(path: &Path) -> Result<&'static str, String> {
    match path.extension().and_then(|value| value.to_str()) {
        Some("html") => Ok("text/html; charset=utf-8"),
        Some("js") => Ok("text/javascript; charset=utf-8"),
        Some("wasm") => Ok("application/wasm"),
        Some("css") => Ok("text/css; charset=utf-8"),
        Some("woff2") => Ok("font/woff2"),
        extension => Err(format!("unclassified media type: {extension:?}")),
    }
}

fn run_chromium(url: &str, artifact_dir: &Path) -> Result<String, String> {
    let profile = artifact_dir.join("chromium-profile");
    let output = Command::new("chromium")
        .env("TMPDIR", "/tmp")
        .args([
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-default-apps",
            "--disable-domain-reliability",
            "--disable-sync",
            "--metrics-recording-only",
            "--no-first-run",
            "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
            "--virtual-time-budget=12000",
            "--dump-dom",
            &format!("--user-data-dir={}", profile.display()),
            url,
        ])
        .output()
        .map_err(|error| format!("failed to start Chromium: {error}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    fs::write(
        artifact_dir.join("browser.stderr"),
        bounded(&stderr, 16_384),
    )
    .map_err(|error| error.to_string())?;
    let _ = fs::remove_dir_all(&profile);
    if !output.status.success() {
        return Err(format!(
            "Chromium exited with {}: {}",
            output.status,
            bounded(&stderr, 2048)
        ));
    }
    reject_runtime_errors(&stderr)?;
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

fn run_firefox(url: &str, entrypoint: Entrypoint, artifact_dir: &Path) -> Result<String, String> {
    let port_listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let port = port_listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    drop(port_listener);
    let stderr_path = artifact_dir.join("geckodriver.stderr");
    let stderr_file = fs::File::create(&stderr_path).map_err(|error| error.to_string())?;
    let mut driver = Command::new("geckodriver")
        .env("TMPDIR", "/tmp")
        .args([
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--log",
            "fatal",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .map_err(|error| format!("failed to start geckodriver: {error}"))?;
    let address = format!("127.0.0.1:{port}");
    wait_for_driver(&address)?;
    let session_response = webdriver_request(
        &address,
        "POST",
        "/session",
        r#"{"capabilities":{"alwaysMatch":{"browserName":"firefox","acceptInsecureCerts":false,"moz:firefoxOptions":{"args":["-headless"],"prefs":{"browser.shell.checkDefaultBrowser":false,"datareporting.policy.dataSubmissionEnabled":false,"network.captive-portal-service.enabled":false,"toolkit.telemetry.enabled":false}}}}}"#,
    )?;
    let session = json_string_field(&session_response, "sessionId").ok_or_else(|| {
        format!(
            "Firefox session response lacked sessionId: {}",
            bounded(&session_response, 1024)
        )
    })?;
    webdriver_request(
        &address,
        "POST",
        &format!("/session/{session}/url"),
        &format!(r#"{{"url":"{url}"}}"#),
    )?;
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut result = String::new();
    while Instant::now() < deadline {
        result = webdriver_request(
            &address,
            "POST",
            &format!("/session/{session}/execute/sync"),
            r#"{"script":"return document.body ? (document.body.getAttribute('data-interaction-smoke') || '') + '|' + document.body.outerHTML : '';","args":[]}"#,
        )?;
        if result.contains("\"value\":\"done|") {
            break;
        }
        thread::sleep(Duration::from_millis(200));
    }
    if entrypoint == Entrypoint::Ratzilla {
        let cleanup = webdriver_request(
            &address,
            "POST",
            &format!("/session/{session}/execute/sync"),
            r#"{"script":"window.dispatchEvent(new CustomEvent('rats-ratzilla-unmount')); return document.body.outerHTML;","args":[]}"#,
        )?;
        thread::sleep(Duration::from_millis(200));
        let cleanup = webdriver_request(
            &address,
            "POST",
            &format!("/session/{session}/execute/sync"),
            r#"{"script":"return document.body.outerHTML;","args":[]}"#,
        )
        .unwrap_or(cleanup);
        if !cleanup.contains("data-ratzilla-lifecycle")
            || !cleanup.contains("unmounted")
            || !cleanup.contains("listeners=0")
        {
            let _ = webdriver_request(&address, "DELETE", &format!("/session/{session}"), "");
            let _ = driver.kill();
            return Err(format!(
                "Firefox did not observe Ratzilla cleanup: {}",
                bounded(&cleanup, 2_048)
            ));
        }
    }
    let _ = webdriver_request(&address, "DELETE", &format!("/session/{session}"), "");
    let _ = driver.kill();
    let status = driver.wait().map_err(|error| error.to_string())?;
    let stderr = fs::read_to_string(&stderr_path).unwrap_or_default();
    if stderr.contains("FATAL") || stderr.contains("panicked") {
        return Err(format!(
            "Firefox/geckodriver failed after {status}: {}",
            bounded(&stderr, 2048)
        ));
    }
    Ok(result)
}

fn wait_for_driver(address: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if webdriver_request(address, "GET", "/status", "").is_ok() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("geckodriver did not become ready".into())
}

fn webdriver_request(
    address: &str,
    method: &str,
    path: &str,
    body: &str,
) -> Result<String, String> {
    let mut stream = TcpStream::connect(address).map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .map_err(|error| error.to_string())?;
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|error| error.to_string())?;
    let (headers, response_body) = response
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed WebDriver response".to_string())?;
    if !headers.starts_with("HTTP/1.1 200") {
        return Err(format!(
            "WebDriver request {method} {path} failed: {}",
            bounded(&response, 2048)
        ));
    }
    Ok(response_body.to_string())
}

fn json_string_field(input: &str, field: &str) -> Option<String> {
    let marker = format!("\"{field}\":\"");
    let start = input.find(&marker)? + marker.len();
    let end = input[start..].find('"')? + start;
    Some(input[start..end].to_string())
}

fn reject_runtime_errors(stderr: &str) -> Result<(), String> {
    for marker in [
        "Uncaught",
        "RuntimeError:",
        "WebAssembly.instantiate",
        "net::ERR",
        "panicked at",
    ] {
        if stderr.contains(marker) {
            return Err(format!(
                "browser stderr contained `{marker}`: {}",
                bounded(stderr, 2048)
            ));
        }
    }
    Ok(())
}

fn bounded(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}
