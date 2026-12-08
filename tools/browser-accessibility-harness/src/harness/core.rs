use std::collections::{BTreeMap, BTreeSet};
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

const PINNED_BROWSER_PRODUCT: &str = "Chrome/149.0.7827.53";
const PINNED_PROTOCOL_VERSION: &str = "1.3";
const MAX_NODES: usize = 64;
const MAX_DEPTH: usize = 16;
const MAX_RELATIONS: usize = 128;
const MAX_TEXT_BYTES: usize = 8_192;
const MAX_ARTIFACT_BYTES: usize = 65_536;
const TIMEOUT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(100);
const READ_TIMEOUT: Duration = Duration::from_secs(2);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(5);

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
        let (mut socket, _) =
            connect(url).map_err(|_| "cdp.websocket-connect-failed".to_string())?;
        match socket.get_mut() {
            MaybeTlsStream::Plain(stream) => stream
                .set_read_timeout(Some(TIMEOUT))
                .map_err(|_| "cdp.timeout-configuration-failed".to_string())?,
            _ => return Err("cdp.non-local-transport".to_string()),
        }
        Ok(Self { socket, next_id: 1 })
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
            .map_err(|_| "cdp.send-failed".to_string())?;
        loop {
            let message = self
                .socket
                .read()
                .map_err(|_| "cdp.read-failed".to_string())?;
            let Message::Text(text) = message else {
                continue;
            };
            let value: Value =
                serde_json::from_str(text.as_str()).map_err(|_| "cdp.invalid-json".to_string())?;
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if value.get("error").is_some() {
                return Err(format!("cdp.command-failed:{method}"));
            }
            return value
                .get("result")
                .cloned()
                .ok_or_else(|| format!("cdp.missing-result:{method}"));
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("browser accessibility harness failed: {error}");
        std::process::exit(1);
    }
}

fn browser_package_source(command: &str) -> &'static str {
    let Ok(output) = Command::new(command).arg("--version").output() else {
        return "unknown";
    };
    if !output.status.success() {
        return "unknown";
    }
    let mut identity = String::from_utf8_lossy(&output.stdout).into_owned();
    identity.push_str(&String::from_utf8_lossy(&output.stderr));
    if identity.contains("Chrome for Testing") {
        "chrome-for-testing"
    } else if identity.contains("Chromium") {
        "nixpkgs"
    } else {
        "unknown"
    }
}

fn run() -> Result<(), String> {
    let args = env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("--self-test") {
        return self_test();
    }
    if args.len() != 6 {
        return Err(
            "usage: browser-accessibility-harness <dist> <browser> <manifest> <matrix> <receipt>"
                .to_string(),
        );
    }
    let dist = PathBuf::from(&args[1]);
    let browser_command = &args[2];
    let manifest_path = PathBuf::from(&args[3]);
    let matrix_path = PathBuf::from(&args[4]);
    let receipt_path = PathBuf::from(&args[5]);
    let pending_receipt_path = receipt_path.with_extension("pending");
    for stale_path in [&receipt_path, &pending_receipt_path] {
        if stale_path.exists() {
            fs::remove_file(stale_path).map_err(|_| "receipt.stale-remove-failed".to_string())?;
        }
    }
    let manifest: Value = serde_json::from_slice(
        &fs::read(&manifest_path).map_err(|_| "manifest.read-failed".to_string())?,
    )
    .map_err(|_| "manifest.invalid-json".to_string())?;
    validate_manifest(&manifest)?;
    let matrix_bytes = fs::read(&matrix_path).map_err(|_| "matrix.read-failed".to_string())?;
    validate_matrix(&matrix_bytes)?;
    let matrix_hash = blake3::hash(&matrix_bytes).to_hex().to_string();
    let mut server = start_server(dist)?;
    let url = format!("http://{}/", server.addr);
    let (mut browser, websocket_url) = match launch_browser_session(browser_command, &url) {
        Ok(session) => session,
        Err(error) => {
            server.shutdown()?;
            return Err(error);
        }
    };
    let capture_result =
        Cdp::open(&websocket_url).and_then(|mut cdp| capture_browser_runtime(&mut cdp, &manifest));
    let browser_cleanup = browser.shutdown();
    let server_cleanup = server.shutdown();
    browser_cleanup?;
    server_cleanup?;
    let capture = capture_result?;
    let package_source = browser_package_source(browser_command);
    let body = json!({
        "schema": "meteorite-browser-accessibility-runtime-v1",
        "evidence_class": "browser-accessibility-tree-runtime",
        "renderer_target": manifest["renderer_target"],
        "adapter": manifest["adapter"],
        "browser": {
            "product": capture.browser_identity["product"],
            "protocol_version": capture.browser_identity["protocolVersion"],
            "package_source": package_source,
            "headless_mode": "new",
        },
        "fixtures": capture.fixtures,
        "mounted_board": capture.mounted_board,
        "mounted_dependency_graph": capture.mounted_dependency_graph,
        "mounted_tabs": capture.mounted_tabs,
        "mounted_knowledge_graph": capture.mounted_knowledge_graph,
        "mounted_code_view": capture.mounted_code_view,
        "mounted_diff_view": capture.mounted_diff_view,
        "mounted_log_view": capture.mounted_log_view,
        "mounted_listbox": capture.mounted_listbox,
        "mounted_navigation_rail": capture.mounted_navigation_rail,
        "mounted_table_edit": capture.mounted_table_edit,
        "mounted_rich_icon": capture.mounted_rich_icon,
        "mounted_data_table": capture.mounted_data_table,
        "mounted_record_views": capture.mounted_record_views,
        "mounted_render_progress": capture.mounted_render_progress,
        "mounted_story_comparison": capture.mounted_story_comparison,
        "mounted_theme_scope": capture.mounted_theme_scope,
        "mounted_motion": capture.mounted_motion,
        "mounted_modal": capture.mounted_modal,
        "mounted_menu": capture.mounted_menu,
        "mounted_command_palette": capture.mounted_command_palette,
        "mounted_tree": capture.mounted_tree,
        "capability_status": {
            "matrix_hash": matrix_hash,
            "required_direct_facts": "pass",
            "hidden_ignored": "pass",
            "browser_focus_join": "pass",
            "rejected_snapshot_empty": "pass",
            "rejected_snapshot_diagnostic": capture.rejected_diagnostic.clone(),
            "action_authority_effects": 0,
        },
        "diagnostics": [{
            "code": "fixture-rejection-proved",
            "semantic_diagnostic": capture.rejected_diagnostic,
        }],
        "limitations": [
            "not screen-reader usability or assistive action delivery",
            "not WCAG conformance or accessibility certification",
            "not native, AccessKit, cross-browser, cross-platform, speech, or braille evidence",
            "browser focus observation is not physical keyboard focus proof",
            "mounted tabs input is browser-automation delivery, not hardware input or screen-reader behavior",
            "mounted knowledge graph input is browser-automation delivery, not document-effect authorization or screen-reader behavior",
            "mounted table input is browser-automation delivery, not application edit authorization or cross-browser behavior",
            "mounted render progress input is browser-automation delivery, not render-backend authorization or backend pixels",
            "story comparison timing is observed browser-automation frame timing, not GPU cost or physical input latency",
            "theme scope evidence is Chromium computed-style observation, not cross-browser or portal-stacking proof",
            "mounted motion frame hashes are a pinned Chromium encoded-frame class, not display timing, cross-browser, or visual-fidelity evidence",
            "mounted code view input is browser-automation delivery, not clipboard writing, file download, syntax-grammar correctness, or screen-reader behavior",
            "mounted diff view input is browser-automation delivery, not comparison recomputation, revision admission, comment posting, or review approval",
            "mounted log view input is browser-automation delivery, not transport acquisition, cursor admission, stream-source validation, or completion inference",
            "mounted menu input is browser-automation delivery, not trigger focus restoration, submenu traversal, or screen-reader behavior",
            "mounted command palette input is browser-automation delivery, not action authorization, provider resolution, or ranking quality",
            "mounted tree input is browser-automation delivery, not drag-and-drop, virtualized row recycling, or screen-reader behavior"
        ]
    });
    let canonical = serde_json::to_vec(&body).map_err(|_| "receipt.encode-failed".to_string())?;
    let receipt = json!({
        "body": body,
        "artifact_hash": blake3::hash(&canonical).to_hex().to_string(),
    });
    let bytes =
        serde_json::to_vec_pretty(&receipt).map_err(|_| "receipt.encode-failed".to_string())?;
    if bytes.len() > MAX_ARTIFACT_BYTES {
        return Err("receipt.artifact-overflow".to_string());
    }
    if let Some(parent) = receipt_path.parent() {
        fs::create_dir_all(parent).map_err(|_| "receipt.directory-failed".to_string())?;
    }
    fs::write(&pending_receipt_path, bytes).map_err(|_| "receipt.write-failed".to_string())?;
    fs::rename(pending_receipt_path, receipt_path)
        .map_err(|_| "receipt.publish-failed".to_string())?;
    Ok(())
}
