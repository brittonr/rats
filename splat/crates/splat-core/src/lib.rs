//! Renderer-neutral Gaussian and triangle splat primitives.
//!
//! `splat-core` owns the scene representation, format loaders and exporters,
//! deterministic per-primitive sorting, and CPU rasterizers shared by the
//! Ratatui, Iced and Dioxus splat renderers. It has no renderer, runtime,
//! clock, environment or filesystem coupling: callers supply bytes, a camera,
//! a viewport and output options.
//!
//! - [`primitive`]: `SplatScene`, `PrimitiveSet`, Gaussians, soft triangles
//!   and opaque meshes.
//! - [`format`]: bounded PLY, SPLAT, SPZ and OFF/COFF loaders.
//! - [`sort`]: stable 16-bit radix depth sort; opaque meshes never sort.
//! - [`raster`]: blended EWA/window-function raster and an opaque z-buffer.
//! - [`fixture`]: deterministic seeded scenes plus exporter wrappers.

mod camera;
pub mod chunks;

pub mod error;
pub mod export;
pub mod fixture;
pub mod format;
pub mod lod;
mod math;
pub mod orbit;
pub mod primitive;
pub mod raster;
pub mod sort;

pub use camera::{Camera, GaussianFootprint, ProjectedPoint, ViewBasis};
pub use chunks::{ChunkLayout, ChunkSelectionStats, SetChunks};
pub use error::SplatError;
pub use format::{LoadLimits, SplatFormat, detect_format, load_scene};
pub use lod::{LodOptions, LodSelection, LodStats, LodTarget, select_lod, select_lod_with_chunks};
pub use orbit::{OrbitCamera, SplatCameraInput};
pub use primitive::{
    Gaussian, GaussianCloud, GaussianCloudIter, MeshVertex, PrimitiveKind, PrimitiveSet,
    SH_MAX_DEGREE, SH_REST_COEFFICIENTS, SceneCapabilities, ShCoefficients, SoftTriangle,
    SplatScene, TriangleMesh, basis_count,
};
pub use raster::{
    RenderOptions, RgbaImage, SoftTriangleWindow, Viewport, render_scene, render_scene_with_chunks,
};
pub use sort::{SortOrder, SortedScene, quantize_depth, radix_sort, sort_scene};
