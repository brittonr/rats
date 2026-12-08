//! Web Worker wrapper for the stable splat depth sort.
//!
//! One worker serves every request for a canvas. It receives the Gaussian
//! positions once at start, then one small camera message per sort, and
//! returns a `Uint32Array` permutation (plus its quantized keys for the two
//! oracle requests). Dropping the wrapper terminates the worker and revokes
//! the Blob URL.

use std::cell::Cell;

use js_sys::{Array, Object, Reflect};
use splat_core::Camera;
use splat_core::ViewBasis;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

use crate::sort::{SORT_REQUEST_KIND, SORT_RESPONSE_KIND, SORT_SCENE_KIND, SORT_WORKER_SOURCE};

/// One worker response: the permutation, optional oracle keys, the worker's
/// monotonicity check, and how long the sort took inside the worker.
pub type SortDelivery = (js_sys::Uint32Array, Option<Vec<u16>>, bool, f64);

/// A running sort worker. Dropping it clears the callback and terminates it.
pub struct SortWorker {
    worker: web_sys::Worker,
    url: String,
    on_message: Closure<dyn FnMut(web_sys::MessageEvent)>,
    stopped: Cell<bool>,
}

impl SortWorker {
    /// Starts a worker that owns `positions` and delivers sorted permutations.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the Blob, URL, Worker, or the initial
    /// position transfer cannot be created.
    pub fn start(on_order: impl Fn(SortDelivery) + 'static, positions: &[f32]) -> Result<Self, &'static str> {
        let parts = Array::new();
        parts.push(&JsValue::from_str(SORT_WORKER_SOURCE));
        let blob = web_sys::Blob::new_with_str_sequence(parts.as_ref()).map_err(|_| "worker-blob-failed")?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| "worker-url-failed")?;
        let worker = web_sys::Worker::new(&url).map_err(|_| "worker-create-failed")?;

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            let kind = Reflect::get(&data, &JsValue::from_str("kind")).ok().and_then(|value| value.as_string());
            if kind.as_deref() != Some(SORT_RESPONSE_KIND) {
                return;
            }
            let order = Reflect::get(&data, &JsValue::from_str("order"))
                .ok()
                .and_then(|value| value.dyn_into::<js_sys::Uint32Array>().ok());
            let Some(order) = order else {
                return;
            };
            let keys = Reflect::get(&data, &JsValue::from_str("keys"))
                .ok()
                .and_then(|value| value.dyn_into::<js_sys::Uint16Array>().ok())
                .map(|keys| keys.to_vec());
            let valid = Reflect::get(&data, &JsValue::from_str("valid"))
                .ok()
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let worker_ms = Reflect::get(&data, &JsValue::from_str("worker_ms"))
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0);
            on_order((order, keys, valid, worker_ms));
        }) as Box<dyn FnMut(_)>);
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

        let scene = Object::new();
        Reflect::set(&scene, &JsValue::from_str("kind"), &JsValue::from_str(SORT_SCENE_KIND))
            .map_err(|_| "worker-request-failed")?;
        let positions = js_sys::Float32Array::from(positions);
        Reflect::set(&scene, &JsValue::from_str("positions"), positions.as_ref())
            .map_err(|_| "worker-request-failed")?;
        let transfer = Array::new();
        transfer.push(positions.buffer().as_ref());
        worker
            .post_message_with_transfer(scene.as_ref(), transfer.as_ref())
            .map_err(|_| "worker-post-failed")?;

        Ok(Self {
            worker,
            url,
            on_message,
            stopped: Cell::new(false),
        })
    }

    /// Hands one camera to the worker.
    ///
    /// The message carries only the view basis; positions live in the worker.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the request message cannot be posted.
    pub fn sort(&self, camera: &Camera, basis: &ViewBasis, oracle: bool) -> Result<(), &'static str> {
        let message = Object::new();
        Reflect::set(&message, &JsValue::from_str("kind"), &JsValue::from_str(SORT_REQUEST_KIND))
            .map_err(|_| "worker-request-failed")?;
        let view = Object::new();
        let position = js_sys::Float32Array::from(&basis.position[..]);
        let forward = js_sys::Float32Array::from(&basis.forward[..]);
        let near = JsValue::from(f64::from(camera.near));
        let far = JsValue::from(f64::from(camera.far));
        for (name, value) in [
            ("position", position.as_ref()),
            ("forward", forward.as_ref()),
            ("near", &near),
            ("far", &far),
        ] {
            Reflect::set(&view, &JsValue::from_str(name), value).map_err(|_| "worker-request-failed")?;
        }
        Reflect::set(&message, &JsValue::from_str("camera"), view.as_ref()).map_err(|_| "worker-request-failed")?;
        Reflect::set(&message, &JsValue::from_str("oracle"), &JsValue::from_bool(oracle))
            .map_err(|_| "worker-request-failed")?;
        self.worker.post_message(message.as_ref()).map_err(|_| "worker-post-failed")
    }

    /// Terminates the worker and revokes its Blob URL exactly once.
    pub fn terminate(&self) {
        if self.stopped.replace(true) {
            return;
        }
        self.worker.set_onmessage(None);
        self.worker.terminate();
        let _ = web_sys::Url::revoke_object_url(&self.url);
    }
}

impl Drop for SortWorker {
    fn drop(&mut self) {
        self.terminate();
        let _ = &self.on_message;
    }
}
