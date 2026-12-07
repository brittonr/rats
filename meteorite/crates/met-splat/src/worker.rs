//! Web Worker wrapper for the stable splat depth sort.

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

use crate::sort::{SORT_RESPONSE_KIND, SORT_WORKER_SOURCE};

/// A running sort worker. Dropping it clears the callback and terminates it.
pub struct SortWorker {
    worker: web_sys::Worker,
    url: String,
    on_message: Closure<dyn FnMut(web_sys::MessageEvent)>,
}

impl SortWorker {
    /// Starts a worker with `keys` and calls `on_order` with the sorted indices.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the Blob, URL or Worker cannot be created,
    /// or when the request cannot be posted.
    pub fn start(keys: &[u16], on_order: impl Fn(Vec<u32>) + 'static) -> Result<Self, &'static str> {
        let parts = js_sys::Array::new();
        parts.push(&JsValue::from_str(SORT_WORKER_SOURCE));
        let blob = web_sys::Blob::new_with_str_sequence(parts.as_ref()).map_err(|_| "worker-blob-failed")?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| "worker-url-failed")?;
        let worker = web_sys::Worker::new(&url).map_err(|_| "worker-create-failed")?;

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            let kind = js_sys::Reflect::get(&data, &JsValue::from_str("kind")).ok().and_then(|value| value.as_string());
            if kind.as_deref() != Some(SORT_RESPONSE_KIND) {
                return;
            }
            let order = js_sys::Reflect::get(&data, &JsValue::from_str("order"))
                .ok()
                .and_then(|value| value.dyn_into::<js_sys::Uint32Array>().ok());
            if let Some(order) = order {
                on_order(order.to_vec());
            }
        }) as Box<dyn FnMut(_)>);
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

        let message = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &message,
            &JsValue::from_str("kind"),
            &JsValue::from_str(crate::sort::SORT_REQUEST_KIND),
        );
        let key_array = js_sys::Uint32Array::new_with_length(keys.len() as u32);
        for (index, key) in keys.iter().enumerate() {
            key_array.set_index(index as u32, u32::from(*key));
        }
        let _ = js_sys::Reflect::set(&message, &JsValue::from_str("keys"), key_array.as_ref());
        let transfer = js_sys::Array::new();
        transfer.push(key_array.buffer().as_ref());
        worker
            .post_message_with_transfer(message.as_ref(), transfer.as_ref())
            .map_err(|_| "worker-post-failed")?;

        Ok(Self {
            worker,
            url,
            on_message,
        })
    }
}

impl Drop for SortWorker {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.terminate();
        let _ = web_sys::Url::revoke_object_url(&self.url);
        let _ = &self.on_message;
    }
}
