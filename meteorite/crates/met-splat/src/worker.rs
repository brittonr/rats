//! Web Worker wrapper for the stable splat depth sort.
//!
//! One worker serves every request for a canvas: the Blob URL and the message
//! listener are created once, and each camera change only ships a fresh key
//! buffer. Dropping the wrapper terminates the worker and revokes the URL.

use std::cell::Cell;

use js_sys::{Array, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

use crate::sort::{SORT_REQUEST_KIND, SORT_RESPONSE_KIND, SORT_WORKER_SOURCE};

/// A running sort worker. Dropping it clears the callback and terminates it.
pub struct SortWorker {
    worker: web_sys::Worker,
    url: String,
    on_message: Closure<dyn FnMut(web_sys::MessageEvent)>,
    stopped: Cell<bool>,
}

impl SortWorker {
    /// Starts a worker whose sorted permutations are delivered to `on_order`.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the Blob, URL or Worker cannot be created.
    pub fn start(on_order: impl Fn(Vec<u32>) + 'static) -> Result<Self, &'static str> {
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
            if let Some(order) = order {
                on_order(order.to_vec());
            }
        }) as Box<dyn FnMut(_)>);
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

        Ok(Self {
            worker,
            url,
            on_message,
            stopped: Cell::new(false),
        })
    }

    /// Hands one quantized key set to the worker.
    ///
    /// The key buffer is transferred, so it is detached from the main thread
    /// instead of copied.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the request message cannot be posted.
    pub fn sort(&self, keys: &[u16]) -> Result<(), &'static str> {
        let message = Object::new();
        Reflect::set(&message, &JsValue::from_str("kind"), &JsValue::from_str(SORT_REQUEST_KIND))
            .map_err(|_| "worker-request-failed")?;
        let key_array = js_sys::Uint16Array::from(keys);
        Reflect::set(&message, &JsValue::from_str("keys"), key_array.as_ref()).map_err(|_| "worker-request-failed")?;
        let transfer = Array::new();
        transfer.push(key_array.buffer().as_ref());
        self.worker
            .post_message_with_transfer(message.as_ref(), transfer.as_ref())
            .map_err(|_| "worker-post-failed")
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
