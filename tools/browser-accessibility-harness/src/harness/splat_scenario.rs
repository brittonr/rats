//! Mounted-browser runtime scenario for the `met-splat` WebGL2 canvas.
//!
//! Two measurement phases carry the evidence:
//!
//! - The timing phase loads `?splat_1m=1&splat_only=1m`, which mounts only
//!   `met-splat-gaussians-1m` (the opt-in one-million-Gaussian fixture). The
//!   worker sort and main-thread frame budget are measured with no other splat
//!   animation-frame loop on the page.
//! - The triangle phase loads the default `?splat_1m=1` page and carries the
//!   Gaussian, soft-triangle, mesh, context-loss, listener and painted-frame
//!   facts. A software `readPixels` of one million overlapping quads costs tens
//!   of seconds under SwiftShader, so the pixel assertions run on the smaller
//!   checked scenes whose readback stays inside the harness timeout.
//!
//! Every returned value is a bounded JSON object; no paths, timestamps, pids,
//! raw DOM or screenshots leave the page.
//!
//! Both phases navigate the served dist with an explicit query string, so the
//! page mounts exactly what a visitor with those flags would see. The factors
//! merge into one bounded receipt body.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::Cdp;

const BIG_CANVAS: &str = "met-splat-gaussians-1m";
const SMALL_CANVAS: &str = "met-splat-gaussians";
const MESH_CANVAS: &str = "met-splat-mesh";
const SOFT_CANVAS: &str = "met-splat-soft-triangles";
const SORT_WINDOW_MS: u64 = 1_500;
/// One 60 Hz frame, in milliseconds.
const ONE_FRAME_MS: u64 = 16;
/// Timing phase: only the one-million-Gaussian canvas mounts.
const TIMING_QUERY: &str = "splat_1m=1&splat_only=1m";
/// Triangle phase: the default page with every splat canvas.
const TRIANGLE_QUERY: &str = "splat_1m=1";

/// Runs the splat scenario and returns the bounded runtime body.
///
/// # Errors
///
/// Returns a stable token when a canvas never mounts, a probe call fails, or an
/// asserted runtime fact does not hold.
pub(crate) fn run_splat_scenario(cdp: &mut Cdp) -> Result<Value, String> {
    let origin = cdp.evaluate("location.origin")?;
    let origin = origin.as_str().ok_or_else(|| "splat.origin-missing".to_string())?.to_string();
    cdp.call("Page.enable", json!({}))?;
    let version = cdp.call("Browser.getVersion", json!({}))?;
    let product = version["product"].as_str().unwrap_or("").to_string();
    let protocol = version["protocolVersion"].as_str().unwrap_or("").to_string();

    // Timing phase: only the 1M canvas mounts, so the frame probe observes one
    // renderer's animation-frame loop. The default page follows for the
    // Gaussian, soft-triangle, mesh, context-loss and listener facts.
    navigate(cdp, &origin, TIMING_QUERY)?;
    wait_expression_retry(
        cdp,
        "document.querySelector('#met-splat-gaussians-1m')?.dataset.metSplatReady === 'true'",
    )
    .map_err(|error| format!("splat.mount:timing:{error}"))?;
    let isolated = cdp.evaluate(
        "!document.querySelector('#met-splat-gaussians') \
         && !document.querySelector('#met-splat-soft-triangles') \
         && !document.querySelector('#met-splat-mesh')",
    )?;
    if !isolated.as_bool().unwrap_or(false) {
        return Err("splat.timing-mount-not-isolated".to_string());
    }
    let big_timing_backend = probe(cdp, BIG_CANVAS, "backend")?;
    let timing_webgl2 = big_timing_backend["backend"].as_str() == Some("webgl2");

    // Warm-up: mounting the one-million-Gaussian canvas issues one full draw,
    // and a software rasterizer takes seconds to drain it. The first probe run
    // would queue behind that draw, so it is discarded and the settled run is
    // the one the receipt records.
    let _ = evaluate_await(
        cdp,
        &format!("window.__rats_splat_probe.frameGaps('{BIG_CANVAS}', {SORT_WINDOW_MS})"),
    )?;
    let gaps = evaluate_await(
        cdp,
        &format!("window.__rats_splat_probe.frameGaps('{BIG_CANVAS}', {SORT_WINDOW_MS})"),
    )?;
    let frames = gaps["frames"].as_u64().unwrap_or(0);
    let max_gap = gaps["max_gap_ms"].as_u64().unwrap_or(0);
    let p95_gap = gaps["p95_gap_ms"].as_u64().unwrap_or(0);
    let worker_orders = gaps["worker_orders"].as_u64().unwrap_or(0);
    let cpu_orders = gaps["cpu_orders"].as_u64().unwrap_or(0);
    let frame_work_ms = gaps["frame_work_ms_max"].as_u64().unwrap_or(0);
    let project_ms = gaps["project_ms_max"].as_u64().unwrap_or(0);
    let upload_ms = gaps["upload_ms_max"].as_u64().unwrap_or(0);
    let sort_keys_ms = gaps["sort_keys_ms_max"].as_u64().unwrap_or(0);
    let sort_delivery_ms = gaps["sort_delivery_ms_max"].as_u64().unwrap_or(0);
    let worker_sort_ms = gaps["worker_sort_ms_max"].as_u64().unwrap_or(0);
    let render_path = gaps["render_path"].as_str().unwrap_or("none").to_string();
    if timing_webgl2 && frames == 0 {
        return Err("splat.frame-gap-no-frames".to_string());
    }
    if timing_webgl2 && (frame_work_ms > ONE_FRAME_MS || sort_delivery_ms > ONE_FRAME_MS || p95_gap > ONE_FRAME_MS) {
        return Err(format!(
            "splat.main-thread-budget:{frame_work_ms}:{sort_delivery_ms}:{p95_gap}:{render_path}"
        ));
    }

    // Triangle phase: the default page carries every splat canvas.
    navigate(cdp, &origin, TRIANGLE_QUERY)?;
    wait_expression_retry(
        cdp,
        "document.querySelector('#met-splat-gaussians-1m')?.dataset.metSplatReady === 'true' \
         && document.querySelector('#met-splat-gaussians')?.dataset.metSplatReady === 'true' \
         && document.querySelector('#met-splat-mesh')?.dataset.metSplatReady === 'true' \
         && document.querySelector('#met-splat-soft-triangles')?.dataset.metSplatReady === 'true'",
    )
    .map_err(|error| format!("splat.mount:{error}"))?;

    let big_backend = probe(cdp, BIG_CANVAS, "backend")?;
    let small_backend = probe(cdp, SMALL_CANVAS, "backend")?;
    let mesh_backend = probe(cdp, MESH_CANVAS, "backend")?;
    let soft_backend = probe(cdp, SOFT_CANVAS, "backend")?;
    // A genuine WebGL2 refusal is recorded, not failed: the probe's pixel and
    // context facts work on the Canvas 2D fallback too.
    let webgl2 = [&big_backend, &small_backend, &mesh_backend, &soft_backend]
        .iter()
        .all(|backend| backend["backend"].as_str() == Some("webgl2"));
    let webgl_adapter = big_backend["adapter"].as_str().unwrap_or("").to_string();
    let big_listeners = listener_total(cdp, BIG_CANVAS)?;
    let small_listeners = listener_total(cdp, SMALL_CANVAS)?;
    let mesh_listeners = listener_total(cdp, MESH_CANVAS)?;
    let soft_listeners = listener_total(cdp, SOFT_CANVAS)?;

    cdp.evaluate(&format!("document.querySelector('#{SMALL_CANVAS}')?.focus()"))?;
    let before = probe(cdp, SMALL_CANVAS, "pixelStats")?;
    press_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    let after_orbit = probe(cdp, SMALL_CANVAS, "pixelStats")?;
    let orbit_changed = pixel_hash(&before) != pixel_hash(&after_orbit);
    if !orbit_changed {
        return Err("splat.keyboard-orbit-unchanged".to_string());
    }
    press_key(cdp, "+", "Equal", 187, 8)?;
    let after_zoom = probe(cdp, SMALL_CANVAS, "pixelStats")?;
    let zoom_changed = pixel_hash(&after_orbit) != pixel_hash(&after_zoom);
    if !zoom_changed {
        return Err("splat.keyboard-zoom-unchanged".to_string());
    }

    // Opaque mesh: the dedicated indexed, depth-tested pipeline must paint and
    // respond to orbit. The software-readback bound is a completion fact, not a
    // frame budget.
    let mesh_before = settle_canvas(cdp, MESH_CANVAS)?;
    press_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    let mesh_after = probe(cdp, MESH_CANVAS, "pixelStats")?;
    let mesh_orbit_changed = pixel_hash(&mesh_before) != pixel_hash(&mesh_after);
    if !mesh_orbit_changed {
        return Err("splat.mesh-orbit-unchanged".to_string());
    }
    let mesh_pixels = settle_canvas(cdp, MESH_CANVAS)?;
    let mesh_pixels_non_background = mesh_pixels["non_background_pixels"].as_u64().unwrap_or(0);
    let mesh_distinct_colors = mesh_pixels["distinct_colors"].as_u64().unwrap_or(0);
    if mesh_pixels_non_background == 0 || mesh_distinct_colors == 0 {
        return Err("splat.mesh-frame-empty".to_string());
    }
    let mesh_frame_under_100ms = webgl2 && readback_under(&mesh_pixels, 100.0);

    // Soft triangles: the GLSL ReLU(phi/phi_incenter)^sigma pipeline must paint
    // and respond to orbit, and the sparse fixture must stay under the same
    // software-readback bound.
    let soft_before = settle_canvas(cdp, SOFT_CANVAS)?;
    press_key(cdp, "ArrowRight", "ArrowRight", 39, 0)?;
    let soft_after = probe(cdp, SOFT_CANVAS, "pixelStats")?;
    let soft_orbit_changed = pixel_hash(&soft_before) != pixel_hash(&soft_after);
    if !soft_orbit_changed {
        return Err("splat.soft-orbit-unchanged".to_string());
    }
    let soft_pixels = settle_canvas(cdp, SOFT_CANVAS)?;
    let soft_pixels_non_background = soft_pixels["non_background_pixels"].as_u64().unwrap_or(0);
    let soft_distinct_colors = soft_pixels["distinct_colors"].as_u64().unwrap_or(0);
    if soft_pixels_non_background == 0 || soft_distinct_colors == 0 {
        return Err("splat.soft-frame-empty".to_string());
    }
    let soft_frame_under_100ms = webgl2 && readback_under(&soft_pixels, 100.0);
    // Context loss on the checked canvas: the CPU fallback is cheap here, so
    // the painted fallback is asserted from its pixels.
    let small_loss = probe(cdp, SMALL_CANVAS, "loseContext")?;
    let small_loss_pixels = probe(cdp, SMALL_CANVAS, "pixelStats")?;
    let canvas2d_fallback = small_loss["backend"].as_str() == Some("canvas2d")
        && small_loss_pixels["backend"].as_str() == Some("canvas2d")
        && small_loss_pixels["non_background_pixels"].as_u64().unwrap_or(0) > 0;
    let mesh_loss = probe(cdp, MESH_CANVAS, "loseContext")?;
    let mesh_loss_pixels = probe(cdp, MESH_CANVAS, "pixelStats")?;
    let mesh_canvas2d_fallback = mesh_loss["backend"].as_str() == Some("canvas2d")
        && mesh_loss_pixels["backend"].as_str() == Some("canvas2d")
        && mesh_loss_pixels["non_background_pixels"].as_u64().unwrap_or(0) > 0;
    let soft_loss = probe(cdp, SOFT_CANVAS, "loseContext")?;
    let soft_loss_pixels = probe(cdp, SOFT_CANVAS, "pixelStats")?;
    let soft_canvas2d_fallback = soft_loss["backend"].as_str() == Some("canvas2d")
        && soft_loss_pixels["backend"].as_str() == Some("canvas2d")
        && soft_loss_pixels["non_background_pixels"].as_u64().unwrap_or(0) > 0;
    let big_loss = probe(cdp, BIG_CANVAS, "loseContext")?;
    let loss_canceled = !webgl2
        || (small_loss["canceled"].as_bool().unwrap_or(false)
            && big_loss["canceled"].as_bool().unwrap_or(false)
            && mesh_loss["canceled"].as_bool().unwrap_or(false)
            && soft_loss["canceled"].as_bool().unwrap_or(false)
            && canvas2d_fallback
            && mesh_canvas2d_fallback
            && soft_canvas2d_fallback);
    if !loss_canceled {
        return Err(format!(
            "splat.context-loss:{}:{}:{}:{}:{canvas2d_fallback}:{mesh_canvas2d_fallback}:{soft_canvas2d_fallback}",
            small_loss["canceled"], big_loss["canceled"], mesh_loss["canceled"], soft_loss["canceled"]
        ));
    }

    probe(cdp, SMALL_CANVAS, "restoreContext")?;
    probe(cdp, BIG_CANVAS, "restoreContext")?;
    probe(cdp, MESH_CANVAS, "restoreContext")?;
    probe(cdp, SOFT_CANVAS, "restoreContext")?;
    let restore_backend = if webgl2 { "webgl2" } else { "canvas2d" };
    wait_expression_retry(
        cdp,
        &format!(
            "window.__rats_splat_probe.backend('{SMALL_CANVAS}').backend === '{restore_backend}' \
             && window.__rats_splat_probe.backend('{BIG_CANVAS}').backend === '{restore_backend}' \
             && window.__rats_splat_probe.backend('{MESH_CANVAS}').backend === '{restore_backend}' \
             && window.__rats_splat_probe.backend('{SOFT_CANVAS}').backend === '{restore_backend}'"
        ),
    )
    .map_err(|error| format!("splat.context-restore:{error}"))?;
    let small_restored = listener_total(cdp, SMALL_CANVAS)?;
    let big_restored = listener_total(cdp, BIG_CANVAS)?;
    let mesh_restored = listener_total(cdp, MESH_CANVAS)?;
    let soft_restored = listener_total(cdp, SOFT_CANVAS)?;

    probe(cdp, SMALL_CANVAS, "remount")?;
    probe(cdp, BIG_CANVAS, "remount")?;
    probe(cdp, MESH_CANVAS, "remount")?;
    probe(cdp, SOFT_CANVAS, "remount")?;
    let small_remount_one = listener_total(cdp, SMALL_CANVAS)?;
    let big_remount_one = listener_total(cdp, BIG_CANVAS)?;
    let mesh_remount_one = listener_total(cdp, MESH_CANVAS)?;
    let soft_remount_one = listener_total(cdp, SOFT_CANVAS)?;
    probe(cdp, SMALL_CANVAS, "remount")?;
    probe(cdp, BIG_CANVAS, "remount")?;
    probe(cdp, MESH_CANVAS, "remount")?;
    probe(cdp, SOFT_CANVAS, "remount")?;
    let small_remount_two = listener_total(cdp, SMALL_CANVAS)?;
    let big_remount_two = listener_total(cdp, BIG_CANVAS)?;
    let mesh_remount_two = listener_total(cdp, MESH_CANVAS)?;
    let soft_remount_two = listener_total(cdp, SOFT_CANVAS)?;
    let listener_delta = listener_growth(small_listeners, &[small_restored, small_remount_one, small_remount_two])
        .max(listener_growth(big_listeners, &[big_restored, big_remount_one, big_remount_two]))
        .max(listener_growth(mesh_listeners, &[mesh_restored, mesh_remount_one, mesh_remount_two]))
        .max(listener_growth(soft_listeners, &[soft_restored, soft_remount_one, soft_remount_two]));
    if listener_delta != 0 {
        return Err(format!(
            "splat.listener-growth:{small_listeners}:{small_restored}:{small_remount_two}:{big_listeners}:{big_restored}:{big_remount_two}"
        ));
    }

    let sort = probe(cdp, BIG_CANVAS, "sortStats")?;
    let equal_orders = sort["equal_orders"].as_u64().unwrap_or(0);
    let requested = sort["requested"].as_u64().unwrap_or(0);
    let completed = sort["completed"].as_u64().unwrap_or(0);
    if requested == 0 || completed == 0 {
        return Err(format!("splat.worker-sort-missing:{requested}:{completed}"));
    }
    if equal_orders == 0 {
        return Err("splat.order-parity-missing".to_string());
    }

    // Reset the checked canvas and wait for the painted frame to reach a fixed
    // point, so the pixel facts are reproducible across runs instead of
    // depending on how far the motion loop got.
    cdp.evaluate(&format!("document.querySelector('#{SMALL_CANVAS}')?.focus()"))?;
    press_key(cdp, "r", "KeyR", 82, 0)?;
    let mut pixels = probe(cdp, SMALL_CANVAS, "pixelStats")?;
    let mut converged = false;
    for _ in 0..12 {
        thread::sleep(Duration::from_millis(80));
        let next = probe(cdp, SMALL_CANVAS, "pixelStats")?;
        if pixel_hash(&next) == pixel_hash(&pixels) {
            pixels = next;
            converged = true;
            break;
        }
        pixels = next;
    }
    if !converged {
        return Err("splat.pixel-fixed-point-missing".to_string());
    }
    let pixels_non_background = pixels["non_background_pixels"].as_u64().unwrap_or(0);
    let distinct_colors = pixels["distinct_colors"].as_u64().unwrap_or(0);

    probe(cdp, SMALL_CANVAS, "unmount")?;
    probe(cdp, BIG_CANVAS, "unmount")?;
    probe(cdp, MESH_CANVAS, "unmount")?;
    probe(cdp, SOFT_CANVAS, "unmount")?;
    let unmount_clean = listener_total(cdp, SMALL_CANVAS)? == 0
        && listener_total(cdp, BIG_CANVAS)? == 0
        && listener_total(cdp, MESH_CANVAS)? == 0
        && listener_total(cdp, SOFT_CANVAS)? == 0;
    if !unmount_clean {
        return Err("splat.unmount-left-listeners".to_string());
    }

    let facts = json!({
        "webgl2": webgl2,
        "webgl_adapter": webgl_adapter,
        "canvas2d_fallback": canvas2d_fallback,
        "mesh_canvas2d_fallback": mesh_canvas2d_fallback,
        "soft_canvas2d_fallback": soft_canvas2d_fallback,
        "mesh_mode": "webgl2-indexed-depth-test",
        "soft_mode": "glsl-relu-phi-sigma",
        "keyboard_orbit": orbit_changed,
        "keyboard_zoom": zoom_changed,
        "mesh_orbit": mesh_orbit_changed,
        "soft_orbit": soft_orbit_changed,
        "mesh_pixels_non_background": mesh_pixels_non_background,
        "mesh_distinct_colors": mesh_distinct_colors,
        "soft_pixels_non_background": soft_pixels_non_background,
        "soft_distinct_colors": soft_distinct_colors,
        "mesh_frame_under_100ms": mesh_frame_under_100ms,
        "soft_frame_under_100ms": soft_frame_under_100ms,
        "frame_gap_frames": frames,
        "frame_gap_max_ms": max_gap,
        "frame_gap_p95_ms": p95_gap,
        "frame_work_ms_max": frame_work_ms,
        "project_ms_max": project_ms,
        "upload_ms_max": upload_ms,
        "sort_keys_ms_max": sort_keys_ms,
        "sort_delivery_ms_max": sort_delivery_ms,
        "worker_sort_ms_max": worker_sort_ms,
        "render_path": render_path,
        "worker_orders": worker_orders,
        "cpu_orders": cpu_orders,
        "order_parity": "worker-equals-cpu",
        "context_loss": if webgl2 { "painted-canvas2d" } else { "canvas2d-backend" },
        "context_restore": if webgl2 { "webgl2-remounted-once" } else { "canvas2d-backend" },
        "listener_delta": i64::try_from(listener_delta).unwrap_or(0),
        "unmount_clean": unmount_clean,
        "pixels_non_background": pixels_non_background,
        "distinct_colors": distinct_colors,
        "wasm_bytes": 0,
        "wasm_baseline_bytes": 0,
        "wasm_delta_bytes": 0
    });
    Ok(json!({
        "schema": "rats.splat-browser-runtime.v1",
        "scenario": "splat",
        "target": "meteorite.chromium-linux",
        "browser_product": product,
        "protocol_version": protocol,
        "nonclaims": [
            "software-readback-bound-not-a-display-frame-budget",
            "webgl2-not-webgl1-only",
            "242-triangle-mesh-not-2m-scene",
            "mixed-primitive-set-order-not-claimed"
        ],
        "facts": facts
    }))
}

/// Navigates to the served page with an explicit query.
///
/// The static fixture server ignores query strings, so each phase gets the
/// mount it asks for without a document-start script rewriting `location`.
fn navigate(cdp: &mut Cdp, origin: &str, query: &str) -> Result<(), String> {
    cdp.call("Page.navigate", json!({"url": format!("{origin}/?{query}")}))?;
    Ok(())
}

fn probe(cdp: &mut Cdp, canvas: &str, function: &str) -> Result<Value, String> {
    let expression = format!("window.__rats_splat_probe.{function}('{canvas}')");
    cdp.evaluate(&expression).map_err(|error| format!("splat.probe-{function}:{error}"))
}

fn listener_total(cdp: &mut Cdp, canvas: &str) -> Result<u64, String> {
    Ok(probe(cdp, canvas, "listenerCount")?["total"].as_u64().unwrap_or(u64::MAX))
}

fn listener_growth(baseline: u64, observations: &[u64]) -> u64 {
    observations.iter().fold(0, |growth, observed| growth.max(observed.abs_diff(baseline)))
}

fn pixel_hash(stats: &Value) -> String {
    stats["pixel_hash"].as_str().unwrap_or("").to_string()
}

/// Focuses a canvas, resets its camera and waits for a stable pixel frame.
fn settle_canvas(cdp: &mut Cdp, canvas: &str) -> Result<Value, String> {
    cdp.evaluate(&format!("document.querySelector('#{canvas}')?.focus()"))?;
    press_key(cdp, "r", "KeyR", 82, 0)?;
    let mut pixels = probe(cdp, canvas, "pixelStats")?;
    for _ in 0..12 {
        thread::sleep(Duration::from_millis(80));
        let next = probe(cdp, canvas, "pixelStats")?;
        if pixel_hash(&next) == pixel_hash(&pixels) {
            return Ok(next);
        }
        pixels = next;
    }
    Err(format!("splat.{canvas}:pixel-fixed-point-missing"))
}

/// Whether one WebGL2 render plus `readPixels` completed inside the bound.
///
/// `readPixels` stalls until the software rasterizer drains, so this is a
/// completion bound, not a display frame budget.
fn readback_under(stats: &Value, milliseconds: f64) -> bool {
    let render = stats["render_ms"].as_f64().unwrap_or(f64::MAX);
    let read = stats["read_ms"].as_f64().unwrap_or(f64::MAX);
    render + read <= milliseconds
}

fn evaluate_await(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let result = cdp.call(
        "Runtime.evaluate",
        json!({"expression": expression, "awaitPromise": true, "returnByValue": true}),
    )?;
    if result["exceptionDetails"].is_object() {
        return Err("splat.evaluation-exception".to_string());
    }
    Ok(result["result"]["value"].clone())
}

fn press_key(cdp: &mut Cdp, key: &str, code: &str, virtual_key: u32, modifiers: u32) -> Result<(), String> {
    for kind in ["keyDown", "keyUp"] {
        cdp.call(
            "Input.dispatchKeyEvent",
            json!({
                "type": kind,
                "key": key,
                "code": code,
                "windowsVirtualKeyCode": virtual_key,
                "nativeVirtualKeyCode": virtual_key,
                "modifiers": modifiers
            }),
        )?;
    }
    Ok(())
}

/// Waits for a marker, tolerating the execution-context churn of a navigation.
fn wait_expression_retry(cdp: &mut Cdp, expression: &str) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match cdp.evaluate(expression) {
            Ok(value) if value != Value::Bool(false) && !value.is_null() => return Ok(value),
            Ok(_) | Err(_) => {}
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("splat.marker-timeout".to_string())
}
