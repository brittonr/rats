//! Dioxus splat canvas.
//!
//! `met-splat` owns one `<canvas>` and renders a [`splat_core::SplatScene`]:
//!
//! - WebGL2 instanced screen-space quads for Gaussians and a per-vertex GLSL
//!   triangle pipeline for soft triangles, both drawn back to front with
//!   source-alpha blending. The soft shader evaluates the paper's
//!   `ReLU(phi / phi_incenter)^sigma` window from packed edge lines.
//! - A depth-tested indexed triangle pipeline for opaque meshes.
//! - A Web Worker stable radix sort for scenes above
//!   [`model::WORKER_SORT_THRESHOLD`]; the CPU sort remains the fallback.
//! - Canvas 2D `putImageData` over the `splat-core` CPU raster when WebGL2 is
//!   unavailable or the context is lost.
//!
//! The platform-neutral model is compiled and tested on the host; the Dioxus
//! component and WebGL/worker adapters are wasm32-only.

pub mod model;
pub mod sort;

pub use model::{
    Backend, DrawData, GaussianInstance, GraphicsLifecycle, MeshGpuVertex, SplatLifecycle, fallback_frame,
    fallback_frame_with_options, gaussian_sort_keys, gpu_projection_covers, project_draw_data,
    project_draw_data_with_order, select_backend, webgl_sh_degree_supported, worker_order_covers_first_set,
};

#[cfg(target_arch = "wasm32")]
mod component;
#[cfg(target_arch = "wasm32")]
mod fallback;
#[cfg(target_arch = "wasm32")]
mod gpu_transform;
#[cfg(target_arch = "wasm32")]
mod probe;
#[cfg(target_arch = "wasm32")]
mod webgl;
#[cfg(target_arch = "wasm32")]
mod worker;

#[cfg(target_arch = "wasm32")]
pub use component::SplatCanvas;
