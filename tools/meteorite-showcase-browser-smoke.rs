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

const USAGE: &str = "usage: meteorite-showcase-browser-smoke <dist-dir> <browser-command> <artifact-dir> [render|enter|storage-missing|storage-valid|storage-write-reload|storage-clear|storage-malformed|browser-effects|browser-effects-invalid|embedded-render|embedded-input|embedded-resize|embedded-fixture|embedded-remount|embedded-cleanup]";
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
const MODE_STORAGE_MISSING: &str = "storage-missing";
const MODE_STORAGE_VALID: &str = "storage-valid";
const MODE_STORAGE_WRITE_RELOAD: &str = "storage-write-reload";
const MODE_STORAGE_CLEAR: &str = "storage-clear";
const MODE_STORAGE_MALFORMED: &str = "storage-malformed";
const MODE_BROWSER_EFFECTS: &str = "browser-effects";
const MODE_BROWSER_EFFECTS_INVALID: &str = "browser-effects-invalid";
const MODE_EMBEDDED_RENDER: &str = "embedded-render";
const MODE_EMBEDDED_INPUT: &str = "embedded-input";
const MODE_EMBEDDED_RESIZE: &str = "embedded-resize";
const MODE_EMBEDDED_FIXTURE: &str = "embedded-fixture";
const MODE_EMBEDDED_REMOUNT: &str = "embedded-remount";
const MODE_EMBEDDED_CLEANUP: &str = "embedded-cleanup";
const INDEX_HTML_FILE: &str = "index.html";
const DOM_ARTIFACT_FILE: &str = "browser-smoke-dom.html";
const STDERR_ARTIFACT_FILE: &str = "browser-smoke-stderr.log";
const RENDERED_TEXT_ARTIFACT_FILE: &str = "browser-smoke-rendered.txt";
const WRITE_PHASE_DOM_ARTIFACT_FILE: &str = "browser-smoke-write-phase-dom.html";
const WRITE_PHASE_STDERR_ARTIFACT_FILE: &str = "browser-smoke-write-phase-stderr.log";
const CHROMIUM_PROFILE_DIR: &str = "chromium-profile";
const CHROMIUM_TMP_PARENT: &str = "/tmp";
const CHROMIUM_TMP_DIR_PREFIX: &str = "rats-meteorite-showcase-smoke-";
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
const VIRTUAL_TIME_BUDGET_MILLIS: u64 = 10_000;
const CHROMIUM_HEADLESS_ARG: &str = "--headless=new";
const CHROMIUM_DISABLE_GPU_ARG: &str = "--disable-gpu";
const CHROMIUM_NO_SANDBOX_ARG: &str = "--no-sandbox";
const CHROMIUM_DISABLE_DEV_SHM_ARG: &str = "--disable-dev-shm-usage";
const CHROMIUM_ENABLE_LOGGING_ARG: &str = "--enable-logging=stderr";
const CHROMIUM_LOG_LEVEL_ARG: &str = "--v=0";
const CHROMIUM_WINDOW_SIZE_ARG: &str = "--window-size=2048,1280";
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
const REQUIRED_RENDERED_LABELS: &[&str] = &[];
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
window.addEventListener('load', function () {
  function action(name) {
    return document.querySelector('[data-met-runtime-action="' + name + '"] button');
  }
  function panel() {
    return document.querySelector('[data-met-runtime-panel="true"]');
  }
  setTimeout(function () {
    const target = panel();
    const theme = action('theme');
    const pointer = action('pointer');
    const tab = action('tab');
    const open = action('dialog-open');
    const disabled = action('disabled');
    if (!target || !theme || !pointer || !tab || !open || !disabled) {
      document.body.setAttribute('data-interaction-smoke', 'missing-target');
      return;
    }
    theme.click();
    pointer.click();
    tab.click();
    disabled.click();
    target.focus();
    target.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Enter', code: 'Enter', bubbles: true, cancelable: true, composed: true
    }));
    open.click();
    setTimeout(function () {
      const current = panel();
      const observedOpen = current && current.getAttribute('data-met-runtime-dialog') === 'open';
      document.body.setAttribute('data-met-overlay-open-observed', observedOpen ? 'true' : 'false');
      const close = action('dialog-close');
      if (close) { close.click(); }
      setTimeout(function () {
        document.body.setAttribute('data-rendered-text', document.body.innerText || '');
        document.body.setAttribute('data-interaction-smoke', 'done');
      }, 500);
    }, 500);
  }, 1000);
});
"#;
const INTERACTION_SCRIPT_SUFFIX: &str = r#"
</script>
"#;
const STORAGE_SCENARIO_PLACEHOLDER: &str = "__RATS_STORAGE_SCENARIO__";
const EFFECTS_INVALID_PLACEHOLDER: &str = "__RATS_EFFECTS_INVALID__";
const EFFECTS_SCRIPT_TEMPLATE: &str = r#"<script>
window.addEventListener('load', function () {
  const invalid = __RATS_EFFECTS_INVALID__;
  function pilot() { return document.querySelector('#browser-effects-pilot'); }
  function marker(name) { const target = pilot(); return target && target.getAttribute(name); }
  function finish(code) { document.body.setAttribute('data-browser-effects-smoke', code); }
  function waitFor(predicate, accepted, rejected, attempts) {
    if (predicate()) { accepted(); return; }
    if (attempts === 0) { finish(rejected); return; }
    setTimeout(function () { waitFor(predicate, accepted, rejected, attempts - 1); }, 100);
  }
  setTimeout(function () {
    const target = pilot();
    const clipboard = document.querySelector('#browser-effects-clipboard');
    const input = document.querySelector('#browser-effects-import');
    const exportButton = document.querySelector('#browser-effects-export');
    if (!target || !clipboard || !input || !exportButton) { finish('missing-target'); return; }
    if (invalid) {
      const invalidFile = new File([new Uint8Array([255])], 'invalid.bin', { type: 'application/octet-stream' });
      const transfer = new DataTransfer();
      transfer.items.add(invalidFile);
      input.files = transfer.files;
      input.dispatchEvent(new Event('change', { bubbles: true }));
      waitFor(
        function () { return marker('data-browser-effects-import') === 'rejected'; },
        function () {
          const unchanged = marker('data-browser-effects-clipboard') === 'idle' &&
            marker('data-browser-effects-export') === 'idle' &&
            marker('data-browser-effects-import-bytes') === '0';
          finish(unchanged ? 'invalid-preserved' : 'invalid-mutated');
        },
        'invalid-timeout',
        30
      );
      return;
    }
    clipboard.click();
    waitFor(
      function () { return marker('data-browser-effects-clipboard') !== 'idle'; },
      function () {
        if (marker('data-browser-effects-clipboard') !== 'completed') {
          finish('clipboard-not-completed'); return;
        }
        const file = new File([new Uint8Array([82, 65, 84, 83])], 'fixture.rats', { type: 'text/plain' });
        const transfer = new DataTransfer();
        transfer.items.add(file);
        input.files = transfer.files;
        input.dispatchEvent(new Event('change', { bubbles: true }));
        waitFor(
          function () { return marker('data-browser-effects-import') !== 'idle'; },
          function () {
            if (marker('data-browser-effects-import') !== 'completed' ||
                marker('data-browser-effects-import-bytes') !== '4') {
              finish('import-not-completed'); return;
            }
            exportButton.click();
            waitFor(
              function () { return marker('data-browser-effects-export') !== 'idle'; },
              function () {
                const accepted = marker('data-browser-effects-export') === 'initiated' &&
                  marker('data-browser-effects-export-cleanup') === 'true';
                finish(accepted ? 'done' : 'export-not-cleaned');
              },
              'export-timeout',
              30
            );
          },
          'import-timeout',
          30
        );
      },
      'clipboard-timeout',
      30
    );
  }, 1500);
});
</script>
"#;
const STORAGE_SCRIPT_TEMPLATE: &str = r#"<script>
(function () {
  const scenario = '__RATS_STORAGE_SCENARIO__';
  const key = 'rats.browser.persistence.preference.v1';
  const valid = JSON.stringify({ level: 7 });
  const updated = JSON.stringify({ level: 8 });
  let setupError = false;
  let isReload = false;
  try {
    isReload = scenario === 'write-reload' && localStorage.getItem(key) === updated;
    if (!isReload) {
      if (scenario === 'valid') {
        localStorage.setItem(key, valid);
      } else if (scenario === 'malformed') {
        localStorage.setItem(key, '{malformed');
      } else if (scenario === 'clear') {
        localStorage.setItem(key, valid);
        localStorage.removeItem(key);
      } else {
        localStorage.removeItem(key);
      }
    }
  } catch (_) {
    setupError = true;
  }
  function finish(sourceClass) {
    document.body.setAttribute('data-storage-source-class', sourceClass);
    document.body.setAttribute('data-storage-runtime-smoke', 'done');
  }
  function fail(code) {
    document.body.setAttribute('data-storage-runtime-smoke', code);
  }
  function marker(name) {
    const fixture = document.querySelector('#storage-runtime-fixture');
    return fixture && fixture.getAttribute(name);
  }
  window.addEventListener('load', function () {
    setTimeout(function () {
      if (setupError || marker('data-storage-fixture-ready') !== 'true') {
        fail('setup-or-mount-failed');
        return;
      }
      try {
        if (scenario === 'valid') {
          if (marker('data-storage-fixture-value') === '7' &&
              marker('data-storage-fixture-status') === 'available' &&
              localStorage.getItem(key) === valid) finish('valid');
          else fail('valid-mismatch');
        } else if (scenario === 'malformed') {
          if (marker('data-storage-fixture-value') === '3' &&
              marker('data-storage-fixture-status') === 'decode-failed' &&
              localStorage.getItem(key) === '{malformed') finish('malformed-preserved');
          else fail('malformed-overwrite');
        } else if (scenario === 'write-reload') {
          if (isReload) {
            if (marker('data-storage-fixture-value') === '8' &&
                marker('data-storage-fixture-status') === 'available' &&
                localStorage.getItem(key) === updated) finish('written-reloaded');
            else fail('reload-mismatch');
          } else {
            const update = document.querySelector('#storage-runtime-update');
            if (!update) { fail('missing-update'); return; }
            update.click();
            setTimeout(function () {
              if (localStorage.getItem(key) !== updated) { fail('write-mismatch'); return; }
              finish('written-first');
            }, 500);
          }
        } else {
          const expectedClass = scenario === 'clear' ? 'cleared-missing' : 'missing';
          if (marker('data-storage-fixture-value') === '3' &&
              marker('data-storage-fixture-status') === 'missing' &&
              localStorage.getItem(key) === null) finish(expectedClass);
          else fail('missing-mismatch');
        }
      } catch (_) {
        fail('storage-exception');
      }
    }, 2000);
  });
})();
</script>
"#;

const EMBEDDED_SCENARIO_PLACEHOLDER: &str = "__RATS_EMBEDDED_SCENARIO__";
const EMBEDDED_SCRIPT_TEMPLATE: &str = r#"<script>
window.addEventListener('load', function () {
  const scenario = '__RATS_EMBEDDED_SCENARIO__';
  function host() { return document.getElementById('meteorite-ratzilla-host'); }
  function grid() { return document.getElementById('meteorite-ratzilla-host_ratzilla_grid'); }
  function control(name) { return document.querySelector('[data-ratzilla-control="' + name + '"] button'); }
  function finish(code) { document.body.setAttribute('data-embedded-ratzilla-smoke', code); }
  function scenarioAccepted(name) {
    const h = host();
    const g = grid();
    if (name === 'render') { return h && g && g.textContent.includes('Chrome command idle'); }
    if (name === 'input') { return g && g.textContent.includes('Chrome command accepted'); }
    if (name === 'resize') { return document.body.getAttribute('data-ratzilla-resize') === 'accepted'; }
    if (name === 'fixture') { return g && g.textContent.includes('Actual rat-chrome dialog viewport'); }
    if (name === 'remount') { return h && h.getAttribute('data-ratzilla-generation') === '2' && document.querySelectorAll('#meteorite-ratzilla-host_ratzilla_grid').length === 1; }
    if (name === 'cleanup') { return h && h.getAttribute('data-ratzilla-runtime') === 'unmounted' && !g; }
    return false;
  }
  function waitFor(predicate, accepted, rejected, attempts) {
    if (predicate()) { accepted(); return; }
    if (attempts === 0) { finish(rejected); return; }
    setTimeout(function () { waitFor(predicate, accepted, rejected, attempts - 1); }, 100);
  }
  setTimeout(function () {
    waitFor(
      function () { const h = host(); return h && h.getAttribute('data-ratzilla-runtime') === 'mounted' && grid(); },
      function () {
        const h = host();
        const g = grid();
        if (scenario === 'render') {
          waitFor(function () { return scenarioAccepted(scenario); }, function () { finish('done'); }, 'state-timeout', 40);
          return;
        }
        if (scenario === 'input') {
          g.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', code: 'Enter', bubbles: true, cancelable: true, composed: true}));
        } else if (scenario === 'resize') {
          h.style.width = '640px';
          h.style.minHeight = '400px';
          window.dispatchEvent(new Event('resize'));
        } else if (scenario === 'fixture') {
          const button = control('fixture-dialog.basic');
          if (!button) { finish('missing-fixture-control'); return; }
          button.click();
        } else if (scenario === 'remount') {
          const button = control('remount');
          if (!button) { finish('missing-remount-control'); return; }
          button.click();
        } else if (scenario === 'cleanup') {
          const button = control('unmount');
          if (!button) { finish('missing-unmount-control'); return; }
          button.click();
          setTimeout(function () {
            g.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', code: 'Enter', bubbles: true, cancelable: true, composed: true}));
            g.dispatchEvent(new WheelEvent('wheel', {deltaY: 2, deltaMode: WheelEvent.DOM_DELTA_LINE, bubbles: true, cancelable: true}));
          }, 200);
        }
        setTimeout(function () { finish('done'); }, 3000);
      },
      'missing-mounted-grid',
      40
    );
  }, 500);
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
    Storage(StorageScenario),
    Effects(bool),
    Embedded(EmbeddedScenario),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractionScenario {
    Enter,
    Escape,
    Pointer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmbeddedScenario {
    Render,
    Input,
    Resize,
    Fixture,
    Remount,
    Cleanup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StorageScenario {
    Missing,
    Valid,
    WriteReload,
    Clear,
    Malformed,
}

impl SmokeMode {
    fn label(self) -> &'static str {
        match self {
            Self::Render => MODE_RENDER,
            Self::Interaction(scenario) => scenario.label(),
            Self::Storage(scenario) => scenario.mode_label(),
            Self::Effects(false) => MODE_BROWSER_EFFECTS,
            Self::Effects(true) => MODE_BROWSER_EFFECTS_INVALID,
            Self::Embedded(scenario) => scenario.mode_label(),
        }
    }
}

impl EmbeddedScenario {
    fn mode_label(self) -> &'static str {
        match self {
            Self::Render => MODE_EMBEDDED_RENDER,
            Self::Input => MODE_EMBEDDED_INPUT,
            Self::Resize => MODE_EMBEDDED_RESIZE,
            Self::Fixture => MODE_EMBEDDED_FIXTURE,
            Self::Remount => MODE_EMBEDDED_REMOUNT,
            Self::Cleanup => MODE_EMBEDDED_CLEANUP,
        }
    }

    fn script_label(self) -> &'static str {
        match self {
            Self::Render => "render",
            Self::Input => "input",
            Self::Resize => "resize",
            Self::Fixture => "fixture",
            Self::Remount => "remount",
            Self::Cleanup => "cleanup",
        }
    }
}

impl StorageScenario {
    fn mode_label(self) -> &'static str {
        match self {
            Self::Missing => MODE_STORAGE_MISSING,
            Self::Valid => MODE_STORAGE_VALID,
            Self::WriteReload => MODE_STORAGE_WRITE_RELOAD,
            Self::Clear => MODE_STORAGE_CLEAR,
            Self::Malformed => MODE_STORAGE_MALFORMED,
        }
    }

    fn script_label(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Valid => "valid",
            Self::WriteReload => "write-reload",
            Self::Clear => "clear",
            Self::Malformed => "malformed",
        }
    }

    fn expected_source_class(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Valid => "valid",
            Self::WriteReload => "written-reloaded",
            Self::Clear => "cleared-missing",
            Self::Malformed => "malformed-preserved",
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

    fn javascript_dispatch(self) -> &'static str {
        let _ = self;
        ""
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

    fn cleanup(mut self, label: &str) -> Result<(), String> {
        fs::remove_dir_all(&self.path)
            .map_err(|error| format!("failed to clean {label}: {error}"))?;
        self.path = PathBuf::new();
        Ok(())
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if !self.path.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

impl StaticServer {
    fn stop(mut self) -> Result<(), String> {
        self.stop.store(true, Ordering::SeqCst);
        TcpStream::connect_timeout(&self.addr, SERVER_SHUTDOWN_TIMEOUT)
            .map_err(|error| format!("failed to wake smoke server for cleanup: {error}"))?;
        let handle = self
            .handle
            .take()
            .ok_or_else(|| "smoke server cleanup had no thread handle".to_string())?;
        handle
            .join()
            .map_err(|_| "smoke server thread panicked during cleanup".to_string())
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
    let browser_result = run_browser(&config, &url);
    let output = require_cleanup(browser_result, server.stop())?;
    validate_browser_output(&output)?;
    let dom = String::from_utf8_lossy(&output.stdout);
    validate_dom(config.mode, &dom)?;
    let rendered_text = extract_rendered_span_text(&dom);
    validate_mode_output(config.mode, &dom, &rendered_text)?;
    fs::write(
        config.artifact_dir.join(RENDERED_TEXT_ARTIFACT_FILE),
        rendered_text.as_bytes(),
    )
    .map_err(|error| format!("failed to write rendered text artifact: {error}"))?;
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
        MODE_STORAGE_MISSING => Ok(SmokeMode::Storage(StorageScenario::Missing)),
        MODE_STORAGE_VALID => Ok(SmokeMode::Storage(StorageScenario::Valid)),
        MODE_STORAGE_WRITE_RELOAD => Ok(SmokeMode::Storage(StorageScenario::WriteReload)),
        MODE_STORAGE_CLEAR => Ok(SmokeMode::Storage(StorageScenario::Clear)),
        MODE_STORAGE_MALFORMED => Ok(SmokeMode::Storage(StorageScenario::Malformed)),
        MODE_BROWSER_EFFECTS => Ok(SmokeMode::Effects(false)),
        MODE_BROWSER_EFFECTS_INVALID => Ok(SmokeMode::Effects(true)),
        MODE_EMBEDDED_RENDER => Ok(SmokeMode::Embedded(EmbeddedScenario::Render)),
        MODE_EMBEDDED_INPUT => Ok(SmokeMode::Embedded(EmbeddedScenario::Input)),
        MODE_EMBEDDED_RESIZE => Ok(SmokeMode::Embedded(EmbeddedScenario::Resize)),
        MODE_EMBEDDED_FIXTURE => Ok(SmokeMode::Embedded(EmbeddedScenario::Fixture)),
        MODE_EMBEDDED_REMOUNT => Ok(SmokeMode::Embedded(EmbeddedScenario::Remount)),
        MODE_EMBEDDED_CLEANUP => Ok(SmokeMode::Embedded(EmbeddedScenario::Cleanup)),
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
        SmokeMode::Storage(scenario) if relative_path == Path::new(INDEX_HTML_FILE) => {
            inject_storage_script_bytes(bytes, scenario)
        }
        SmokeMode::Effects(is_invalid) if relative_path == Path::new(INDEX_HTML_FILE) => {
            inject_effects_script_bytes(bytes, is_invalid)
        }
        SmokeMode::Embedded(scenario) if relative_path == Path::new(INDEX_HTML_FILE) => {
            inject_embedded_script_bytes(bytes, scenario)
        }
        SmokeMode::Interaction(_)
        | SmokeMode::Storage(_)
        | SmokeMode::Effects(_)
        | SmokeMode::Embedded(_) => bytes,
    }
}

fn inject_interaction_script_bytes(bytes: Vec<u8>, scenario: InteractionScenario) -> Vec<u8> {
    match String::from_utf8(bytes) {
        Ok(html) => inject_interaction_script(&html, scenario).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_storage_script_bytes(bytes: Vec<u8>, scenario: StorageScenario) -> Vec<u8> {
    match String::from_utf8(bytes) {
        Ok(html) => inject_script(&html, &storage_script(scenario)).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_effects_script_bytes(bytes: Vec<u8>, is_invalid: bool) -> Vec<u8> {
    match String::from_utf8(bytes) {
        Ok(html) => inject_script(&html, &effects_script(is_invalid)).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_embedded_script_bytes(bytes: Vec<u8>, scenario: EmbeddedScenario) -> Vec<u8> {
    match String::from_utf8(bytes) {
        Ok(html) => inject_script(&html, &embedded_script(scenario)).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

fn inject_interaction_script(html: &str, scenario: InteractionScenario) -> String {
    inject_script(html, &interaction_script(scenario))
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

fn interaction_script(scenario: InteractionScenario) -> String {
    format!(
        "{INTERACTION_SCRIPT_PREFIX}{}{INTERACTION_SCRIPT_SUFFIX}",
        scenario.javascript_dispatch()
    )
}

fn storage_script(scenario: StorageScenario) -> String {
    STORAGE_SCRIPT_TEMPLATE.replace(STORAGE_SCENARIO_PLACEHOLDER, scenario.script_label())
}

fn effects_script(is_invalid: bool) -> String {
    EFFECTS_SCRIPT_TEMPLATE.replace(
        EFFECTS_INVALID_PLACEHOLDER,
        if is_invalid { "true" } else { "false" },
    )
}

fn embedded_script(scenario: EmbeddedScenario) -> String {
    EMBEDDED_SCRIPT_TEMPLATE.replace(EMBEDDED_SCENARIO_PLACEHOLDER, scenario.script_label())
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
    let chromium_tmp_dir = create_chromium_tmp_dir()?;
    let chromium_profile_dir = create_clean_scratch_dir(
        config.artifact_dir.join(CHROMIUM_PROFILE_DIR),
        "chromium profile dir",
    )?;
    if matches!(config.mode, SmokeMode::Effects(false)) {
        configure_clipboard_write_permission(chromium_profile_dir.path())?;
    }
    let requires_reload = config.mode == SmokeMode::Storage(StorageScenario::WriteReload);
    let mut final_output = None;
    let phase_count = if requires_reload { 2 } else { 1 };
    for phase in 0..phase_count {
        let is_write_phase = requires_reload && phase == 0;
        let dom_path = config.artifact_dir.join(if is_write_phase {
            WRITE_PHASE_DOM_ARTIFACT_FILE
        } else {
            DOM_ARTIFACT_FILE
        });
        let stderr_path = config.artifact_dir.join(if is_write_phase {
            WRITE_PHASE_STDERR_ARTIFACT_FILE
        } else {
            STDERR_ARTIFACT_FILE
        });
        let output = run_browser_process(
            config,
            url,
            chromium_tmp_dir.path(),
            chromium_profile_dir.path(),
            &dom_path,
            &stderr_path,
        )?;
        if is_write_phase {
            validate_browser_output(&output)?;
            let dom = String::from_utf8_lossy(&output.stdout);
            validate_dom(config.mode, &dom)?;
            if !dom.contains("data-storage-source-class=\"written-first\"") {
                return Err("storage write phase did not persist its bounded value".to_string());
            }
        } else {
            final_output = Some(output);
        }
    }
    let output = final_output.ok_or_else(|| "browser produced no final output".to_string());
    let cleanup = require_cleanup(
        chromium_profile_dir.cleanup("chromium profile dir"),
        chromium_tmp_dir.cleanup("chromium tmp dir"),
    );
    require_cleanup(output, cleanup)
}

fn run_browser_process(
    config: &SmokeConfig,
    url: &str,
    tmp_dir: &Path,
    profile_dir: &Path,
    dom_path: &Path,
    stderr_path: &Path,
) -> Result<BrowserOutput, String> {
    let stdout_file = File::create(dom_path)
        .map_err(|error| format!("failed to create DOM artifact: {error}"))?;
    let stderr_file = File::create(stderr_path)
        .map_err(|error| format!("failed to create browser stderr artifact: {error}"))?;
    let virtual_time_arg = format!("{CHROMIUM_VIRTUAL_TIME_PREFIX}{VIRTUAL_TIME_BUDGET_MILLIS}");
    let user_data_dir_arg = format!("{CHROMIUM_USER_DATA_DIR_PREFIX}{}", profile_dir.display());
    let mut child = Command::new(&config.browser_command)
        .args([
            CHROMIUM_HEADLESS_ARG,
            CHROMIUM_DISABLE_GPU_ARG,
            CHROMIUM_NO_SANDBOX_ARG,
            CHROMIUM_DISABLE_DEV_SHM_ARG,
            CHROMIUM_ENABLE_LOGGING_ARG,
            CHROMIUM_LOG_LEVEL_ARG,
            CHROMIUM_WINDOW_SIZE_ARG,
            &virtual_time_arg,
            &user_data_dir_arg,
            CHROMIUM_DUMP_DOM_ARG,
            url,
        ])
        .env(TMPDIR_ENV, tmp_dir)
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
                child
                    .kill()
                    .map_err(|error| format!("failed to kill timed-out browser: {error}"))?;
                child
                    .wait()
                    .map_err(|error| format!("failed to reap timed-out browser: {error}"))?;
                return Err(format!(
                    "browser command timed out after {:?}: {}",
                    BROWSER_TIMEOUT, config.browser_command
                ));
            }
            None => thread::sleep(BROWSER_POLL_INTERVAL),
        }
    };
    let stdout =
        fs::read(dom_path).map_err(|error| format!("failed to read DOM artifact: {error}"))?;
    let stderr = fs::read(stderr_path)
        .map_err(|error| format!("failed to read browser stderr artifact: {error}"))?;
    Ok(BrowserOutput {
        status,
        stdout,
        stderr,
    })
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

fn configure_clipboard_write_permission(profile_dir: &Path) -> Result<(), String> {
    let default_dir = profile_dir.join("Default");
    fs::create_dir_all(&default_dir)
        .map_err(|error| format!("failed to create browser preference directory: {error}"))?;
    fs::write(
        default_dir.join("Preferences"),
        br#"{"profile":{"default_content_setting_values":{"clipboard":1}}}"#,
    )
    .map_err(|error| format!("failed to write bounded browser preference: {error}"))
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

fn validate_dom(mode: SmokeMode, dom: &str) -> Result<(), String> {
    let markers: &[&str] = match mode {
        SmokeMode::Render | SmokeMode::Interaction(_) => &[
            "data-met-showcase-ready=\"true\"",
            "data-met-showcase-id=\"met-showcase\"",
            "data-met-runtime-panel=\"true\"",
            "Mounted runtime evidence",
            "meteorite showcase",
        ],
        SmokeMode::Storage(_) => &[
            "data-storage-fixture-ready=\"true\"",
            "data-storage-fixture-key=\"frontend-local-preference-v1\"",
            "Meteorite browser persistence runtime fixture",
        ],
        SmokeMode::Effects(_) => &[
            "data-browser-effects-ready=\"true\"",
            "data-browser-effects-generation=\"7\"",
            "Bounded browser application effects",
        ],
        SmokeMode::Embedded(_) => &[
            "id=\"meteorite-ratzilla-host\"",
            "data-ratzilla-preflight=\"accepted\"",
            "data-meteorite-native-dom-parity=\"partial\"",
            "Embedded Subwayrat/Ratzilla terminal surface; not native Dioxus reuse",
        ],
    };
    for marker in markers {
        if !dom.contains(marker) {
            return Err(format!("rendered DOM missed required marker: {marker}"));
        }
    }
    Ok(())
}

fn validate_mode_output(mode: SmokeMode, dom: &str, rendered_text: &str) -> Result<(), String> {
    match mode {
        SmokeMode::Render => validate_rendered_text(rendered_text),
        SmokeMode::Interaction(scenario) => {
            validate_interaction_output(scenario, dom, rendered_text)
        }
        SmokeMode::Storage(scenario) => validate_storage_output(scenario, dom),
        SmokeMode::Effects(is_invalid) => validate_effects_output(is_invalid, dom),
        SmokeMode::Embedded(scenario) => validate_embedded_output(scenario, dom, rendered_text),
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
    let _ = rendered_text;
    for marker in [
        "data-met-showcase-theme=\"light\"",
        "data-met-runtime-pointer=\"1\"",
        "data-met-runtime-keyboard=\"1\"",
        "data-met-runtime-tab=\"details\"",
        "data-met-runtime-dialog=\"closed\"",
        "data-met-runtime-rejected=\"0\"",
        "data-met-overlay-open-observed=\"true\"",
    ] {
        if !dom.contains(marker) {
            return Err(format!(
                "interaction scenario `{}` missed accepted state marker `{marker}`",
                scenario.label()
            ));
        }
    }
    Ok(())
}

fn validate_storage_output(scenario: StorageScenario, dom: &str) -> Result<(), String> {
    if !dom.contains("data-storage-runtime-smoke=\"done\"") {
        return Err(format!(
            "storage scenario `{}` did not reach an accepted state",
            scenario.mode_label()
        ));
    }
    let source_marker = format!(
        "data-storage-source-class=\"{}\"",
        scenario.expected_source_class()
    );
    if !dom.contains(&source_marker) {
        return Err(format!(
            "storage scenario `{}` missed bounded source marker",
            scenario.mode_label()
        ));
    }
    Ok(())
}

fn validate_effects_output(is_invalid: bool, dom: &str) -> Result<(), String> {
    let expected = if is_invalid {
        "data-browser-effects-smoke=\"invalid-preserved\""
    } else {
        "data-browser-effects-smoke=\"done\""
    };
    if !dom.contains(expected) {
        return Err(format!(
            "browser effects scenario missed accepted outcome marker: {expected}"
        ));
    }
    Ok(())
}

fn validate_embedded_output(
    scenario: EmbeddedScenario,
    dom: &str,
    rendered_text: &str,
) -> Result<(), String> {
    if !dom.contains("data-embedded-ratzilla-smoke=\"done\"") {
        return Err(format!(
            "embedded scenario `{}` did not complete",
            scenario.mode_label()
        ));
    }
    if dom.contains("data-meteorite-native-dom-parity=\"complete\"") {
        return Err("embedded evidence relabeled native DOM parity complete".to_string());
    }
    let grid_count = dom
        .matches("id=\"meteorite-ratzilla-host_ratzilla_grid\"")
        .count();
    let (expected_grid_count, markers): (usize, &[&str]) = match scenario {
        EmbeddedScenario::Render => (
            1,
            &["data-ratzilla-runtime=\"mounted\"", "Chrome command idle"],
        ),
        EmbeddedScenario::Input => (1, &["Chrome command accepted"]),
        EmbeddedScenario::Resize => (1, &["data-ratzilla-resize=\"accepted\"", "gen=2 frame=2"]),
        EmbeddedScenario::Fixture => (
            1,
            &[
                "data-ratzilla-selected-fixture=\"dialog.basic\"",
                "Actual rat-chrome dialog viewport",
            ],
        ),
        EmbeddedScenario::Remount => (
            1,
            &[
                "data-ratzilla-generation=\"2\"",
                "data-ratzilla-generation-view=\"2\"",
                "data-ratzilla-runtime=\"mounted\"",
            ],
        ),
        EmbeddedScenario::Cleanup => (
            0,
            &[
                "data-ratzilla-runtime=\"unmounted\"",
                "data-ratzilla-runtime-view=\"unmounted\"",
                "data-ratzilla-cleanup=\"complete\"",
            ],
        ),
    };
    if grid_count != expected_grid_count {
        return Err(format!(
            "embedded scenario `{}` expected {expected_grid_count} grid(s), observed {grid_count}",
            scenario.mode_label()
        ));
    }
    for marker in markers {
        if !dom.contains(marker) && !rendered_text.contains(marker) {
            return Err(format!(
                "embedded scenario `{}` missed runtime marker `{marker}`",
                scenario.mode_label()
            ));
        }
    }
    if scenario == EmbeddedScenario::Cleanup
        && (dom.contains("data-ratzilla-input=") || dom.contains("data-ratzilla-input-diagnostic="))
    {
        return Err("post-unmount embedded input mutated runtime state".to_string());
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

    #[test]
    fn request_paths_reject_parent_and_windows_separators() {
        assert_eq!(sanitize_request_target("/../secret"), None);
        assert_eq!(sanitize_request_target("/bad\\path"), None);
        assert_eq!(
            sanitize_request_target("/"),
            Some(PathBuf::from("index.html"))
        );
    }

    #[test]
    fn content_types_cover_dioxus_bundle_roles() {
        assert_eq!(content_type(Path::new("app.wasm")), WASM_CONTENT_TYPE);
        assert_eq!(content_type(Path::new("app.js")), JS_CONTENT_TYPE);
        assert_eq!(content_type(Path::new("app.css")), CSS_CONTENT_TYPE);
    }

    #[test]
    fn interaction_validation_requires_accepted_state_not_event_delivery() {
        let incomplete = format!("<body {INTERACTION_DONE_MARKER}></body>");
        assert!(validate_interaction_output(InteractionScenario::Enter, &incomplete, "").is_err());
        let complete = format!(
            "<body {INTERACTION_DONE_MARKER} data-met-overlay-open-observed=\"true\"><div data-met-showcase-theme=\"light\" data-met-runtime-pointer=\"1\" data-met-runtime-keyboard=\"1\" data-met-runtime-tab=\"details\" data-met-runtime-dialog=\"closed\" data-met-runtime-rejected=\"0\"></div></body>"
        );
        assert!(validate_interaction_output(InteractionScenario::Enter, &complete, "").is_ok());
    }

    #[test]
    fn stale_markers_and_incomplete_interactions_fail_closed() {
        assert!(validate_dom(SmokeMode::Render, "data-met-showcase-ready=\"false\"",).is_err());
        assert!(
            validate_interaction_output(InteractionScenario::Enter, INTERACTION_DONE_MARKER, "",)
                .is_err()
        );
    }

    #[test]
    fn storage_scripts_and_receipt_markers_are_scenario_bound() {
        let script = storage_script(StorageScenario::Malformed);
        assert!(script.contains("const scenario = 'malformed'"));
        assert!(!script.contains(STORAGE_SCENARIO_PLACEHOLDER));
        let accepted =
            "data-storage-runtime-smoke=\"done\" data-storage-source-class=\"malformed-preserved\"";
        assert!(validate_storage_output(StorageScenario::Malformed, accepted).is_ok());
        assert!(validate_storage_output(StorageScenario::Valid, accepted).is_err());
    }

    #[test]
    fn effects_scripts_and_validation_distinguish_success_from_rejection() {
        assert!(effects_script(false).contains("const invalid = false"));
        assert!(effects_script(true).contains("const invalid = true"));
        assert!(validate_effects_output(false, "data-browser-effects-smoke=\"done\"").is_ok());
        assert!(
            validate_effects_output(true, "data-browser-effects-smoke=\"invalid-preserved\"",)
                .is_ok()
        );
        assert!(validate_effects_output(false, "data-browser-effects-smoke=\"idle\"").is_err());
    }

    #[test]
    fn embedded_validation_rejects_descriptor_only_duplicate_leaked_and_parity_relabeling() {
        let script = embedded_script(EmbeddedScenario::Remount);
        assert!(script.contains("const scenario = 'remount'"));
        assert!(!script.contains(EMBEDDED_SCENARIO_PLACEHOLDER));

        let descriptor_only =
            "data-embedded-ratzilla-smoke=\"done\" data-ratzilla-runtime=\"mounted\"";
        assert!(
            validate_embedded_output(
                EmbeddedScenario::Render,
                descriptor_only,
                "Chrome command idle"
            )
            .is_err()
        );
        let duplicate = format!(
            "data-embedded-ratzilla-smoke=\"done\" data-ratzilla-runtime=\"mounted\" {0} {0}",
            "id=\"meteorite-ratzilla-host_ratzilla_grid\""
        );
        assert!(
            validate_embedded_output(EmbeddedScenario::Render, &duplicate, "Chrome command idle")
                .is_err()
        );
        let relabeled = format!(
            "data-embedded-ratzilla-smoke=\"done\" data-ratzilla-runtime=\"mounted\" {} data-meteorite-native-dom-parity=\"complete\"",
            "id=\"meteorite-ratzilla-host_ratzilla_grid\""
        );
        assert!(
            validate_embedded_output(EmbeddedScenario::Render, &relabeled, "Chrome command idle")
                .is_err()
        );
        let leaked = "data-embedded-ratzilla-smoke=\"done\" data-ratzilla-runtime=\"unmounted\" data-ratzilla-runtime-view=\"unmounted\" data-ratzilla-cleanup=\"complete\" data-ratzilla-input=\"wheel:1\"";
        assert!(validate_embedded_output(EmbeddedScenario::Cleanup, leaked, "").is_err());
    }

    #[test]
    fn clipboard_permission_profile_is_bounded_and_content_free() {
        let scratch = create_clean_scratch_dir(
            std::env::temp_dir().join(format!(
                "rats-effects-permission-test-{}",
                std::process::id()
            )),
            "test profile",
        )
        .expect("test profile");
        configure_clipboard_write_permission(scratch.path()).expect("bounded preference");
        let preference = fs::read_to_string(scratch.path().join("Default/Preferences"))
            .expect("preference exists");
        assert!(preference.contains("\"clipboard\":1"));
        assert!(!preference.contains("clipboard_payload"));
        scratch.cleanup("test profile").expect("cleanup");
    }

    #[test]
    fn browser_errors_console_output_and_cleanup_fail_closed() {
        assert!(!runtime_error_lines("Uncaught RuntimeError: failed").is_empty());
        assert!(!unexpected_console_lines("INFO:CONSOLE unexpected").is_empty());
        let cleanup_error = require_cleanup(Ok(()), Err("seeded cleanup failure".to_string()));
        assert_eq!(cleanup_error, Err("seeded cleanup failure".to_string()));
        let combined = require_cleanup::<()>(
            Err("seeded runtime failure".to_string()),
            Err("seeded cleanup failure".to_string()),
        );
        assert!(
            combined
                .expect_err("both failures remain non-passing")
                .contains("cleanup also failed")
        );
    }
}
