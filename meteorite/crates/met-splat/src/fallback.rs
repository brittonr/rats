//! Canvas 2D fallback for browsers without WebGL2 or while the context is lost.

use splat_core::SplatScene;
use splat_core::orbit::OrbitCamera;
use wasm_bindgen::Clamped;
use wasm_bindgen::JsCast;

use crate::model::fallback_frame;

/// Shows or hides one canvas by id.
pub fn set_visible(canvas_id: &str, visible: bool) {
    if let Some(canvas) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(canvas_id))
    {
        let style = if visible {
            "display:block;position:absolute;inset:0"
        } else {
            "display:none"
        };
        let _ = canvas.set_attribute("style", style);
    }
}

/// Paints the CPU raster into a 2D canvas with `putImageData`.
///
/// # Errors
///
/// Returns a stable token when the canvas, its 2D context, the raster or the
/// image data cannot be produced.
pub fn paint_canvas2d(
    canvas_id: &str,
    scene: &SplatScene,
    orbit: &OrbitCamera,
    width: u32,
    height: u32,
) -> Result<(), &'static str> {
    let document = web_sys::window().and_then(|window| window.document()).ok_or("document-unavailable")?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .ok_or("canvas-unavailable")?;
    canvas.set_width(width);
    canvas.set_height(height);
    let context = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|value| value.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
        .ok_or("canvas-2d-unavailable")?;
    let frame = fallback_frame(scene, orbit, width, height).map_err(|_| "raster-failed")?;
    let data = web_sys::ImageData::new_with_u8_clamped_array_and_sh(Clamped(frame.as_raw()), width, height)
        .map_err(|_| "image-data-failed")?;
    context.put_image_data(&data, 0.0, 0.0).map_err(|_| "put-image-data-failed")
}
