//! Per-canvas registry, native listeners and the `window.__rats_splat_probe`
//! browser surface.
//!
//! Every canvas owns exactly one registry entry. The entry holds the scene,
//! the orbit camera, the mounted WebGL renderer and the counters the browser
//! receipt reads. Native listeners are attached once in
//! [`register`], removed once in [`unregister`], and a context restore swaps
//! only the renderer behind them, so their number cannot grow across loss and
//! restore cycles.
//!
//! The probe returns small JSON objects of numbers, booleans and strings keyed
//! by the canvas DOM id. It never returns DOM nodes, paths, timings of the
//! host clock or raw markup.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::{ReadableExt, Signal, WritableExt};
use js_sys::{Array, Function, Object, Promise, Reflect};
use splat_core::SplatScene;
use splat_core::orbit::{OrbitCamera, SplatCameraInput};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::KeyboardEvent;

use crate::fallback;
use crate::model::{GraphicsLifecycle, WORKER_SORT_THRESHOLD};
use crate::webgl::Renderer;

/// Suffix of the Canvas 2D fallback canvas that sits behind the WebGL canvas.
const FALLBACK_SUFFIX: &str = "-fallback";
/// Alpha at or below this value counts as background in `pixelStats`.
const BACKGROUND_ALPHA: u8 = 8;
/// Orbital step applied per animation frame by `frameGaps`.
pub(crate) const PROBE_ORBIT_STEP: f32 = 0.012;
/// Upper bound on a `frameGaps` measurement window.
const MAX_GAP_WINDOW_MS: f64 = 60_000.0;

/// Counters shared by the renderer, the probe and the `data-*` attributes.
#[derive(Default)]
pub struct CanvasStats {
    /// Native listeners currently attached to the canvas by this component.
    pub listeners: Cell<u32>,
    /// Live sort-worker message listeners.
    pub worker_listeners: Cell<u32>,
    /// Sort requests posted to the worker.
    pub sort_requested: Cell<u64>,
    /// Sorted permutations received from the worker.
    pub sort_completed: Cell<u64>,
    /// Frames drawn with a worker-provided Gaussian order.
    pub worker_orders: Cell<u64>,
    /// Frames drawn with the CPU sort.
    pub cpu_orders: Cell<u64>,
    /// Worker orders that matched the CPU sort exactly.
    pub equal_orders: Cell<u64>,
    /// Worker orders that differed from the CPU sort.
    pub differ_orders: Cell<u64>,
    /// Frames drawn while no worker order was available yet.
    pub fallback_orders: Cell<u64>,
    /// Longest projection-and-pack inside one animation frame, milliseconds.
    pub project_ms_max: Cell<f64>,
    /// Longest instance-buffer upload inside one animation frame, milliseconds.
    pub upload_ms_max: Cell<f64>,
    /// Longest sort-key build inside one animation frame, milliseconds.
    pub sort_keys_ms_max: Cell<f64>,
    /// Longest sort-response handling on the main thread, milliseconds.
    pub sort_delivery_ms_max: Cell<f64>,
    /// Longest worker key-build-and-sort, milliseconds.
    pub worker_sort_ms_max: Cell<f64>,
    /// Longest whole animation-frame callback, milliseconds.
    pub frame_work_ms_max: Cell<f64>,
    /// Whether Gaussians are projected in the vertex shader.
    pub gpu_transform: Cell<bool>,
}

/// One registered canvas.
pub struct CanvasEntry {
    pub scene: SplatScene,
    pub orbit: Rc<RefCell<OrbitCamera>>,
    pub width: u32,
    pub height: u32,
    pub lifecycle: Signal<GraphicsLifecycle>,
    pub renderer: RefCell<Option<Rc<Renderer>>>,
    pub stats: Rc<CanvasStats>,
    pub backend: Cell<&'static str>,
    keydown: RefCell<Option<Closure<dyn FnMut(KeyboardEvent)>>>,
    context_lost: RefCell<Option<Closure<dyn FnMut(web_sys::Event)>>>,
    context_restored: RefCell<Option<Closure<dyn FnMut(web_sys::Event)>>>,
    restore_task: RefCell<Option<Closure<dyn FnMut()>>>,
}

thread_local! {
    static REGISTRY: RefCell<HashMap<String, Rc<CanvasEntry>>> = RefCell::new(HashMap::new());
    static PROBE_INSTALLED: Cell<bool> = const { Cell::new(false) };
}

/// Registers a canvas, attaches its listeners once and mounts the renderer.
///
/// Registering an id that is already live is a no-op, so a repeated Dioxus
/// effect cannot duplicate listeners or contexts.
///
/// # Errors
///
/// Returns a stable token when the canvas element is absent or a listener
/// cannot be attached.
pub fn register(
    canvas_id: &str,
    scene: SplatScene,
    width: u32,
    height: u32,
    lifecycle: Signal<GraphicsLifecycle>,
) -> Result<(), &'static str> {
    install_probe();
    if lookup(canvas_id).is_some() {
        return Ok(());
    }
    let entry = Rc::new(CanvasEntry {
        scene,
        orbit: Rc::new(RefCell::new(OrbitCamera::default())),
        width,
        height,
        lifecycle,
        renderer: RefCell::new(None),
        stats: Rc::new(CanvasStats::default()),
        backend: Cell::new("unmounted"),
        keydown: RefCell::new(None),
        context_lost: RefCell::new(None),
        context_restored: RefCell::new(None),
        restore_task: RefCell::new(None),
    });
    if let Err(error) = attach_listeners(canvas_id, &entry) {
        detach_listeners(canvas_id, &entry);
        return Err(error);
    }
    REGISTRY.with(|registry| registry.borrow_mut().insert(canvas_id.to_string(), Rc::clone(&entry)));
    mount(canvas_id, &entry);
    Ok(())
}

/// Removes a canvas: listeners first, then the renderer and its worker.
pub fn unregister(canvas_id: &str) {
    let Some(entry) = REGISTRY.with(|registry| registry.borrow_mut().remove(canvas_id)) else {
        return;
    };
    detach_listeners(canvas_id, &entry);
    entry.renderer.borrow_mut().take();
    entry.backend.set("unmounted");
    entry.stats.listeners.set(0);
    entry.stats.worker_listeners.set(0);
    if let Some(canvas) = canvas_element(canvas_id) {
        let _ = canvas.set_attribute("data-met-splat-ready", "false");
    }
}

/// Re-projects and redraws after a camera change.
pub fn camera_changed(canvas_id: &str) {
    let Some(entry) = lookup(canvas_id) else {
        return;
    };
    if let Some(renderer) = entry.renderer.borrow().as_ref() {
        renderer.set_camera(entry.orbit.borrow().camera());
        renderer.request_sort();
        renderer.render_now();
    } else if entry.backend.get() == "canvas2d" {
        paint_fallback(canvas_id, &entry);
    }
}

fn lookup(canvas_id: &str) -> Option<Rc<CanvasEntry>> {
    REGISTRY.with(|registry| registry.borrow().get(canvas_id).cloned())
}

fn mount(canvas_id: &str, entry: &Rc<CanvasEntry>) {
    match Renderer::mount(canvas_id, &entry.scene, &entry.orbit, entry.width, entry.height, Rc::clone(&entry.stats)) {
        Ok(renderer) => {
            entry.renderer.borrow_mut().replace(renderer);
            entry.backend.set("webgl2");
            set_backend_attribute(canvas_id, "webgl2");
            fallback::set_visible(canvas_id, true);
            fallback::set_visible(&fallback_id(canvas_id), false);
        }
        Err(_) => {
            entry.renderer.borrow_mut().take();
            entry.backend.set("canvas2d");
            paint_fallback(canvas_id, entry);
        }
    }
    if let Some(canvas) = canvas_element(canvas_id) {
        let _ = canvas.set_attribute("data-met-splat-ready", "true");
    }
}

fn paint_fallback(canvas_id: &str, entry: &Rc<CanvasEntry>) {
    let fallback_id = fallback_id(canvas_id);
    let (width, height) = fallback_size(entry.width, entry.height, &entry.scene);
    let _ = fallback::paint_canvas2d(&fallback_id, &entry.scene, &entry.orbit.borrow(), width, height);
    fallback::set_visible(&fallback_id, true);
    fallback::set_visible(canvas_id, false);
    set_backend_attribute(canvas_id, "canvas2d");
}

/// Pixel budget of the CPU fallback raster.
///
/// The fallback canvas stretches to the wrapper through CSS, so a large scene
/// can render a smaller raster and still cover the canvas. A one-million
/// Gaussian CPU raster at full resolution takes minutes under wasm, which would
/// leave a lost context blank for far too long; 160x90 keeps it interactive.
const FALLBACK_MAX_PIXELS: u32 = 160 * 90;

fn fallback_size(width: u32, height: u32, scene: &SplatScene) -> (u32, u32) {
    let gaussians = match scene.sets().first() {
        Some(splat_core::PrimitiveSet::Gaussians(items)) => items.len(),
        _ => 0,
    };
    let pixels = width.saturating_mul(height);
    if gaussians < WORKER_SORT_THRESHOLD || pixels <= FALLBACK_MAX_PIXELS {
        return (width, height);
    }
    let scale = (f64::from(FALLBACK_MAX_PIXELS) / f64::from(pixels)).sqrt();
    let scaled_width = ((f64::from(width) * scale).round() as u32).max(1);
    let scaled_height = ((f64::from(height) * scale).round() as u32).max(1);
    (scaled_width, scaled_height)
}

fn set_backend_attribute(canvas_id: &str, backend: &str) {
    if let Some(canvas) = canvas_element(canvas_id) {
        let _ = canvas.set_attribute("data-splat-backend", backend);
    }
}

fn attach_listeners(canvas_id: &str, entry: &Rc<CanvasEntry>) -> Result<(), &'static str> {
    let canvas = canvas_element(canvas_id).ok_or("canvas-unavailable")?;

    let key_id = canvas_id.to_string();
    let keydown = Closure::wrap(Box::new(move |event: KeyboardEvent| {
        on_keydown(&key_id, &event);
    }) as Box<dyn FnMut(_)>);
    canvas
        .add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref())
        .map_err(|_| "keydown-listener-failed")?;
    *entry.keydown.borrow_mut() = Some(keydown);
    entry.stats.listeners.set(entry.stats.listeners.get() + 1);

    let lost_id = canvas_id.to_string();
    let context_lost = Closure::wrap(Box::new(move |event: web_sys::Event| {
        event.prevent_default();
        on_context_lost(&lost_id);
    }) as Box<dyn FnMut(_)>);
    canvas
        .add_event_listener_with_callback("webglcontextlost", context_lost.as_ref().unchecked_ref())
        .map_err(|_| "context-lost-listener-failed")?;
    *entry.context_lost.borrow_mut() = Some(context_lost);
    entry.stats.listeners.set(entry.stats.listeners.get() + 1);

    let restored_id = canvas_id.to_string();
    let context_restored = Closure::wrap(Box::new(move |_event: web_sys::Event| {
        on_context_restored(&restored_id);
    }) as Box<dyn FnMut(_)>);
    canvas
        .add_event_listener_with_callback("webglcontextrestored", context_restored.as_ref().unchecked_ref())
        .map_err(|_| "context-restored-listener-failed")?;
    *entry.context_restored.borrow_mut() = Some(context_restored);
    entry.stats.listeners.set(entry.stats.listeners.get() + 1);
    Ok(())
}

fn detach_listeners(canvas_id: &str, entry: &Rc<CanvasEntry>) {
    let canvas = canvas_element(canvas_id);
    if let Some(canvas) = canvas {
        if let Some(closure) = entry.keydown.borrow_mut().take() {
            let _ = canvas.remove_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
        }
        if let Some(closure) = entry.context_lost.borrow_mut().take() {
            let _ = canvas.remove_event_listener_with_callback("webglcontextlost", closure.as_ref().unchecked_ref());
        }
        if let Some(closure) = entry.context_restored.borrow_mut().take() {
            let _ =
                canvas.remove_event_listener_with_callback("webglcontextrestored", closure.as_ref().unchecked_ref());
        }
    } else {
        entry.keydown.borrow_mut().take();
        entry.context_lost.borrow_mut().take();
        entry.context_restored.borrow_mut().take();
    }
    entry.stats.listeners.set(0);
}

fn on_keydown(canvas_id: &str, event: &KeyboardEvent) {
    let key = event.key();
    let mut prevent = false;
    let input = match key.as_str() {
        "ArrowLeft" => Some(SplatCameraInput::Orbit {
            yaw_delta: -0.15,
            pitch_delta: 0.0,
        }),
        "ArrowRight" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.15,
            pitch_delta: 0.0,
        }),
        "ArrowUp" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: 0.12,
        }),
        "ArrowDown" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: -0.12,
        }),
        "+" | "=" => Some(SplatCameraInput::Zoom { factor: 0.85 }),
        "-" | "_" => Some(SplatCameraInput::Zoom { factor: 1.15 }),
        "r" | "R" => Some(SplatCameraInput::Reset),
        " " | "Enter" => {
            prevent = true;
            None
        }
        _ => None,
    };
    let Some(input) = input else {
        if prevent {
            event.prevent_default();
        }
        return;
    };
    let Some(entry) = lookup(canvas_id) else {
        return;
    };
    let changed = entry.orbit.borrow_mut().apply(input);
    event.prevent_default();
    if changed {
        camera_changed(canvas_id);
    }
}

fn on_context_lost(canvas_id: &str) {
    let Some(entry) = lookup(canvas_id) else {
        return;
    };
    let mut lifecycle = entry.lifecycle;
    lifecycle.write().context_lost();
    entry.backend.set("canvas2d");
    if let Some(canvas) = canvas_element(canvas_id) {
        let _ = canvas.set_attribute("data-splat-webgl-status", "context-lost");
    }
    paint_fallback(canvas_id, &entry);
}

fn on_context_restored(canvas_id: &str) {
    let Some(entry) = lookup(canvas_id) else {
        return;
    };
    let mut lifecycle = entry.lifecycle;
    lifecycle.write().context_restored();
    if let Some(canvas) = canvas_element(canvas_id) {
        let _ = canvas.set_attribute("data-splat-webgl-status", "restored-pending");
    }
    schedule_restore(canvas_id, &entry);
}

fn schedule_restore(canvas_id: &str, entry: &Rc<CanvasEntry>) {
    let mut task = entry.restore_task.borrow_mut();
    if task.is_none() {
        let id = canvas_id.to_string();
        *task = Some(Closure::wrap(Box::new(move || {
            remount(&id);
        }) as Box<dyn FnMut()>));
    }
    let (Some(window), Some(closure)) = (web_sys::window(), task.as_ref()) else {
        return;
    };
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(closure.as_ref().unchecked_ref(), 0);
}

/// Drops the renderer and mounts a fresh one on the same canvas and listeners.
///
/// Returns whether a registered canvas was remounted.
pub fn remount(canvas_id: &str) -> bool {
    let Some(entry) = lookup(canvas_id) else {
        return false;
    };
    entry.renderer.borrow_mut().take();
    entry.stats.worker_listeners.set(0);
    mount(canvas_id, &entry);
    true
}

fn fallback_id(canvas_id: &str) -> String {
    format!("{canvas_id}{FALLBACK_SUFFIX}")
}

fn canvas_element(canvas_id: &str) -> Option<web_sys::HtmlCanvasElement> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(canvas_id))
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
}

fn install_probe() {
    if PROBE_INSTALLED.replace(true) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let probe = Object::new();
    let backend = Closure::wrap(Box::new(move |id: JsValue| -> JsValue { backend_value(&id_string(&id)) })
        as Box<dyn FnMut(JsValue) -> JsValue>);
    let listener_count =
        Closure::wrap(Box::new(move |id: JsValue| -> JsValue { listener_count_value(&id_string(&id)) })
            as Box<dyn FnMut(JsValue) -> JsValue>);
    let lose_context = Closure::wrap(Box::new(move |id: JsValue| -> JsValue { lose_context_value(&id_string(&id)) })
        as Box<dyn FnMut(JsValue) -> JsValue>);
    let restore_context =
        Closure::wrap(Box::new(move |id: JsValue| -> JsValue { restore_context_value(&id_string(&id)) })
            as Box<dyn FnMut(JsValue) -> JsValue>);
    let sort_stats = Closure::wrap(Box::new(move |id: JsValue| -> JsValue { sort_stats_value(&id_string(&id)) })
        as Box<dyn FnMut(JsValue) -> JsValue>);
    let pixel_stats = Closure::wrap(Box::new(move |id: JsValue| -> JsValue { pixel_stats_value(&id_string(&id)) })
        as Box<dyn FnMut(JsValue) -> JsValue>);
    let remount_fn = Closure::wrap(Box::new(move |id: JsValue| -> JsValue {
        let canvas_id = id_string(&id);
        let remounted = remount(&canvas_id);
        object(&[
            ("remounted", JsValue::from_bool(remounted)),
            ("listeners", number(f64::from(total_listeners(&canvas_id)))),
        ])
    }) as Box<dyn FnMut(JsValue) -> JsValue>);
    let unmount_fn = Closure::wrap(Box::new(move |id: JsValue| -> JsValue {
        let canvas_id = id_string(&id);
        unregister(&canvas_id);
        object(&[("backend", JsValue::from_str("unmounted")), ("listeners", number(0.0))])
    }) as Box<dyn FnMut(JsValue) -> JsValue>);
    let frame_gaps = Closure::wrap(Box::new(move |id: JsValue, milliseconds: JsValue| -> JsValue {
        let canvas_id = id_string(&id);
        let window = milliseconds.as_f64().unwrap_or(0.0);
        frame_gaps_value(&canvas_id, window)
    }) as Box<dyn FnMut(JsValue, JsValue) -> JsValue>);

    for (name, value) in [
        ("backend", backend.as_ref()),
        ("listenerCount", listener_count.as_ref()),
        ("loseContext", lose_context.as_ref()),
        ("restoreContext", restore_context.as_ref()),
        ("sortStats", sort_stats.as_ref()),
        ("pixelStats", pixel_stats.as_ref()),
        ("remount", remount_fn.as_ref()),
        ("unmount", unmount_fn.as_ref()),
        ("frameGaps", frame_gaps.as_ref()),
    ] {
        let _ = Reflect::set(&probe, &JsValue::from_str(name), value);
    }
    let _ = Reflect::set(&window, &JsValue::from_str("__rats_splat_probe"), probe.as_ref());
    // The probe is a page-lifetime surface: one closure per entry, never
    // re-created, so forgetting them cannot grow with camera or context churn.
    backend.forget();
    listener_count.forget();
    lose_context.forget();
    restore_context.forget();
    sort_stats.forget();
    pixel_stats.forget();
    remount_fn.forget();
    unmount_fn.forget();
    frame_gaps.forget();
}

fn id_string(value: &JsValue) -> String {
    value.as_string().unwrap_or_default()
}

fn total_listeners(canvas_id: &str) -> u32 {
    lookup(canvas_id).map_or(0, |entry| entry.stats.listeners.get().saturating_add(entry.stats.worker_listeners.get()))
}

fn backend_value(canvas_id: &str) -> JsValue {
    let Some(entry) = lookup(canvas_id) else {
        return object(&[
            ("backend", JsValue::from_str("unmounted")),
            ("webgl2", JsValue::from_bool(false)),
            ("context_generation", number(0.0)),
            ("adapter", JsValue::from_str("unmounted")),
        ]);
    };
    let adapter = entry
        .renderer
        .borrow()
        .as_ref()
        .map_or_else(|| "canvas2d".to_string(), |renderer| renderer.adapter_identity());
    object(&[
        ("backend", JsValue::from_str(entry.backend.get())),
        ("webgl2", JsValue::from_bool(entry.backend.get() == "webgl2")),
        ("context_generation", number(entry.lifecycle.peek().context_generation() as f64)),
        ("adapter", JsValue::from_str(&adapter)),
    ])
}

fn listener_count_value(canvas_id: &str) -> JsValue {
    let Some(entry) = lookup(canvas_id) else {
        return object(&[("canvas", number(0.0)), ("worker", number(0.0)), ("total", number(0.0))]);
    };
    object(&[
        ("canvas", number(f64::from(entry.stats.listeners.get()))),
        ("worker", number(f64::from(entry.stats.worker_listeners.get()))),
        ("total", number(f64::from(total_listeners(canvas_id)))),
    ])
}

fn lose_context_value(canvas_id: &str) -> JsValue {
    let Some(canvas) = canvas_element(canvas_id) else {
        return object(&[
            ("canceled", JsValue::from_bool(false)),
            ("backend", JsValue::from_str("unmounted")),
        ]);
    };
    // `dispatch_event` returns false when a listener called `preventDefault`.
    let canceled = match cancelable_event("webglcontextlost", true) {
        Some(event) => !canvas.dispatch_event(&event).unwrap_or(true),
        None => false,
    };
    let backend = lookup(canvas_id).map_or("unmounted", |entry| entry.backend.get());
    object(&[
        ("canceled", JsValue::from_bool(canceled)),
        ("backend", JsValue::from_str(backend)),
    ])
}

fn restore_context_value(canvas_id: &str) -> JsValue {
    let Some(canvas) = canvas_element(canvas_id) else {
        return object(&[
            ("scheduled", JsValue::from_bool(false)),
            ("backend", JsValue::from_str("unmounted")),
        ]);
    };
    let dispatched = match cancelable_event("webglcontextrestored", false) {
        Some(event) => canvas.dispatch_event(&event).unwrap_or(false),
        None => false,
    };
    let backend = lookup(canvas_id).map_or("unmounted", |entry| entry.backend.get());
    object(&[
        ("scheduled", JsValue::from_bool(dispatched || lookup(canvas_id).is_some())),
        ("backend", JsValue::from_str(backend)),
    ])
}

/// Builds a DOM `Event` without the `web-sys` `EventInit` feature.
///
/// The probe needs a cancelable `webglcontextlost` so `preventDefault` is
/// observable; `web_sys::Event::new` cannot set that flag.
fn cancelable_event(name: &str, cancelable: bool) -> Option<web_sys::Event> {
    let window = web_sys::window()?;
    let constructor = Reflect::get(&window, &JsValue::from_str("Event")).ok()?.dyn_into::<Function>().ok()?;
    let init = Object::new();
    Reflect::set(&init, &JsValue::from_str("cancelable"), &JsValue::from_bool(cancelable)).ok()?;
    let arguments = Array::of2(&JsValue::from_str(name), init.as_ref());
    Reflect::construct(&constructor, &arguments).ok()?.dyn_into::<web_sys::Event>().ok()
}

fn sort_stats_value(canvas_id: &str) -> JsValue {
    let Some(entry) = lookup(canvas_id) else {
        return object(&[
            ("requested", number(0.0)),
            ("completed", number(0.0)),
            ("equal_orders", number(0.0)),
            ("differ_orders", number(0.0)),
            ("fallback_orders", number(0.0)),
            ("worker_orders", number(0.0)),
            ("cpu_orders", number(0.0)),
        ]);
    };
    let stats = &entry.stats;
    object(&[
        ("requested", number(stats.sort_requested.get() as f64)),
        ("completed", number(stats.sort_completed.get() as f64)),
        ("equal_orders", number(stats.equal_orders.get() as f64)),
        ("differ_orders", number(stats.differ_orders.get() as f64)),
        ("fallback_orders", number(stats.fallback_orders.get() as f64)),
        ("worker_orders", number(stats.worker_orders.get() as f64)),
        ("cpu_orders", number(stats.cpu_orders.get() as f64)),
    ])
}

fn pixel_stats_value(canvas_id: &str) -> JsValue {
    let Some(entry) = lookup(canvas_id) else {
        return empty_pixel_stats("unmounted");
    };
    let backend = entry.backend.get();
    let frame = if backend == "webgl2" {
        entry.renderer.borrow().as_ref().and_then(|renderer| renderer.read_pixels())
    } else {
        read_canvas2d(&fallback_id(canvas_id)).map(|(pixels, width, height)| (pixels, width, height, 0.0, 0.0))
    };
    let Some((pixels, width, height, render_ms, read_ms)) = frame else {
        return empty_pixel_stats(backend);
    };
    let summarize_start = js_sys::Date::now();
    let summary = summarize_pixels(&pixels);
    let summarize_ms = js_sys::Date::now() - summarize_start;
    object(&[
        ("width", number(f64::from(width))),
        ("height", number(f64::from(height))),
        ("non_background_pixels", number(summary.non_background as f64)),
        ("distinct_colors", number(summary.distinct_colors as f64)),
        ("all_opaque", JsValue::from_bool(summary.all_opaque)),
        ("pixel_hash", JsValue::from_str(&format!("{:016x}", summary.hash))),
        ("backend", JsValue::from_str(backend)),
        ("render_ms", number(render_ms)),
        ("read_ms", number(read_ms)),
        ("summarize_ms", number(summarize_ms)),
    ])
}

fn empty_pixel_stats(backend: &str) -> JsValue {
    object(&[
        ("width", number(0.0)),
        ("height", number(0.0)),
        ("non_background_pixels", number(0.0)),
        ("distinct_colors", number(0.0)),
        ("all_opaque", JsValue::from_bool(false)),
        ("pixel_hash", JsValue::from_str("0000000000000000")),
        ("backend", JsValue::from_str(backend)),
        ("render_ms", number(0.0)),
        ("read_ms", number(0.0)),
        ("summarize_ms", number(0.0)),
    ])
}

fn read_canvas2d(canvas_id: &str) -> Option<(Vec<u8>, u32, u32)> {
    let canvas = canvas_element(canvas_id)?;
    let width = canvas.width();
    let height = canvas.height();
    let context = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|value| value.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())?;
    let image = context.get_image_data(0.0, 0.0, f64::from(width), f64::from(height)).ok()?;
    Some((image.data().to_vec(), width, height))
}

struct PixelSummary {
    non_background: u64,
    distinct_colors: u64,
    all_opaque: bool,
    hash: u64,
}

fn summarize_pixels(pixels: &[u8]) -> PixelSummary {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut summary = PixelSummary {
        non_background: 0,
        distinct_colors: 0,
        all_opaque: true,
        hash: FNV_OFFSET,
    };
    let mut colors = HashSet::new();
    for pixel in pixels.chunks_exact(4) {
        for byte in pixel {
            summary.hash = (summary.hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
        }
        if pixel[3] <= BACKGROUND_ALPHA {
            continue;
        }
        summary.non_background += 1;
        if pixel[3] != u8::MAX {
            summary.all_opaque = false;
        }
        colors.insert(u32::from(pixel[0]) << 16 | u32::from(pixel[1]) << 8 | u32::from(pixel[2]));
    }
    summary.distinct_colors = colors.len() as u64;
    if summary.non_background == 0 {
        summary.all_opaque = false;
    }
    summary
}

fn frame_gaps_value(canvas_id: &str, milliseconds: f64) -> JsValue {
    let Some(entry) = lookup(canvas_id) else {
        return gap_error("canvas-unregistered");
    };
    if !(milliseconds > 0.0 && milliseconds <= MAX_GAP_WINDOW_MS) {
        return gap_error("window-out-of-range");
    }
    let Some(renderer) = entry.renderer.borrow().as_ref().cloned() else {
        return gap_error("renderer-unmounted");
    };
    if entry.backend.get() != "webgl2" {
        return gap_error("canvas2d-backend");
    }
    Promise::new(&mut |resolve, _reject| {
        if !renderer.begin_gap_probe(milliseconds, resolve.clone()) {
            let _ = resolve.call1(&JsValue::UNDEFINED, &gap_error("probe-busy"));
        }
    })
    .into()
}

fn gap_error(reason: &str) -> JsValue {
    object(&[
        ("frames", number(0.0)),
        ("max_gap_ms", number(0.0)),
        ("p95_gap_ms", number(0.0)),
        ("worker_orders", number(0.0)),
        ("cpu_orders", number(0.0)),
        ("render_ms_max", number(0.0)),
        ("project_ms_max", number(0.0)),
        ("upload_ms_max", number(0.0)),
        ("sort_keys_ms_max", number(0.0)),
        ("sort_delivery_ms_max", number(0.0)),
        ("worker_sort_ms_max", number(0.0)),
        ("frame_work_ms_max", number(0.0)),
        ("render_path", JsValue::from_str("none")),
        ("error", JsValue::from_str(reason)),
    ])
}

fn number(value: f64) -> JsValue {
    JsValue::from_f64(value)
}

fn object(pairs: &[(&str, JsValue)]) -> JsValue {
    let object = Object::new();
    for (key, value) in pairs {
        let _ = Reflect::set(&object, &JsValue::from_str(key), value);
    }
    object.into()
}

/// Converts the renderer's completed gap probe into its probe object.
pub fn gap_probe_object(
    frames: u64,
    max_gap_ms: u64,
    p95_gap_ms: u64,
    worker_orders: u64,
    cpu_orders: u64,
    render_ms_max: u64,
    project_ms_max: u64,
    upload_ms_max: u64,
    sort_keys_ms_max: u64,
    sort_delivery_ms_max: u64,
    worker_sort_ms_max: u64,
    frame_work_ms_max: u64,
    gpu_transform: bool,
    elapsed_ms: u64,
    gaps: &[f64],
) -> JsValue {
    let samples = Array::new();
    for gap in gaps {
        samples.push(&number(gap.round()));
    }
    object(&[
        ("frames", number(frames as f64)),
        ("max_gap_ms", number(max_gap_ms as f64)),
        ("p95_gap_ms", number(p95_gap_ms as f64)),
        ("worker_orders", number(worker_orders as f64)),
        ("cpu_orders", number(cpu_orders as f64)),
        ("render_ms_max", number(render_ms_max as f64)),
        ("project_ms_max", number(project_ms_max as f64)),
        ("upload_ms_max", number(upload_ms_max as f64)),
        ("sort_keys_ms_max", number(sort_keys_ms_max as f64)),
        ("sort_delivery_ms_max", number(sort_delivery_ms_max as f64)),
        ("worker_sort_ms_max", number(worker_sort_ms_max as f64)),
        ("frame_work_ms_max", number(frame_work_ms_max as f64)),
        (
            "render_path",
            JsValue::from_str(if gpu_transform {
                "gpu-transform"
            } else {
                "cpu-projection"
            }),
        ),
        ("elapsed_ms", number(elapsed_ms as f64)),
        ("gaps_ms", samples.into()),
    ])
}
