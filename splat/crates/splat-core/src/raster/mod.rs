//! Deterministic CPU rasterizers producing RGBA8.
//!
//! The blended path composites Gaussians (EWA footprint) and soft triangles
//! (Triangle Splatting window function) front to back. The opaque path is a
//! scanline edge-function rasterizer with a depth buffer, used for meshes
//! where tiny-skia-style 2D drawing has no depth test.

mod gaussian;
mod mesh;
mod soft_triangle;
mod tile;

use crate::camera::{Camera, View};
use crate::chunks::ChunkLayout;
use crate::error::SplatError;
use crate::lod::{LodOptions, LodSelection, select_lod};
use crate::math::{self, Vec3};
use crate::primitive::{PrimitiveSet, SH_MAX_DEGREE, ShCoefficients, SplatScene};
use crate::sort::sort_scene;

use self::mesh::DepthSlot;
use self::tile::{OPAQUE_TRANSMITTANCE, TILE_SIZE, init_active_mask};

pub use self::soft_triangle::SoftTriangleWindow;

/// Output image dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn pixel_count(self) -> u64 {
        (self.width as u64).saturating_mul(self.height as u64)
    }
}

/// A straight-alpha RGBA8 image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    /// Builds an image from raw RGBA bytes, validating its length.
    #[must_use]
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let expected_u64 = u64::from(width)
            .checked_mul(u64::from(height))?
            .checked_mul(4)?;
        let expected = usize::try_from(expected_u64).ok()?;
        if pixels.len() != expected {
            return None;
        }
        Some(Self {
            width,
            height,
            pixels,
        })
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[must_use]
    pub fn as_raw(&self) -> &[u8] {
        &self.pixels
    }

    #[must_use]
    pub fn into_raw(self) -> Vec<u8> {
        self.pixels
    }

    /// Reads one pixel, or `None` outside the image.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let row_offset = u64::from(y).checked_mul(u64::from(self.width))?;
        let byte_offset = row_offset.checked_add(u64::from(x))?.checked_mul(4)?;
        let offset = usize::try_from(byte_offset).ok()?;
        let r = *self.pixels.get(offset)?;
        let g = *self.pixels.get(offset.checked_add(1)?)?;
        let b = *self.pixels.get(offset.checked_add(2)?)?;
        let a = *self.pixels.get(offset.checked_add(3)?)?;
        Some([r, g, b, a])
    }
}

/// Raster configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOptions {
    /// Background composited behind the scene, straight-alpha RGBA8.
    pub background: [u8; 4],
    /// Maximum output pixels; a bounded-input guard for callers.
    pub max_pixels: u64,
    /// Per-primitive alpha below this is skipped (default `1 / 255`).
    pub min_alpha: f32,
    /// Highest spherical-harmonics degree evaluated per primitive.
    ///
    /// Values above 3 are clamped to 3. Degree 0 skips the rest term entirely
    /// while keeping the stored coefficients for later frames.
    pub max_sh_degree: u8,
    /// Optional CPU level-of-detail selection.
    ///
    /// `None` keeps every primitive and sorts the whole scene. `Some` applies
    /// opacity, projected-size and viewport culling plus a global splat budget
    /// before rasterizing; see [`crate::lod`].
    pub lod: Option<LodOptions>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            background: [0, 0, 0, 0],
            max_pixels: 16 * 1024 * 1024,
            min_alpha: 1.0 / 255.0,
            max_sh_degree: SH_MAX_DEGREE,
            lod: None,
        }
    }
}

/// Renders `scene` with `camera` into a `viewport`-sized RGBA8 image.
///
/// Sets are composited in scene order. Opaque mesh sets share one depth buffer
/// and write opaque coverage; blended sets composite over whatever is already
/// present. Output is byte-stable for a fixed scene, camera, viewport and set
/// of options.
///
/// # Errors
///
/// Returns a typed error for degenerate cameras, empty or oversized viewports,
/// and invalid pixel budgets.
pub fn render_scene(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
) -> Result<RgbaImage, SplatError> {
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "splat.frame",
        component = "splat-core",
        width = u64::from(viewport.width),
        height = u64::from(viewport.height)
    )
    .entered();
    validate_render_target(viewport, options)?;
    let selection = match &options.lod {
        Some(lod) => Some(select_lod(scene, camera, viewport, lod)?),
        None => None,
    };
    render_with_selection(scene, camera, viewport, options, selection)
}

/// Renders with a prebuilt spatial chunk layout.
///
/// `options.lod` must be set; the layout replaces the full per-primitive scan
/// with only the chunks that can touch the viewport. Requires
/// [`crate::chunks::ChunkLayout::build`] from the same scene. Without LOD
/// options the chunk layout cannot change the submission, so the call is
/// refused instead of silently ignoring it.
///
/// # Errors
///
/// Returns [`SplatError::InvalidChunking`] for a missing LOD option or a
/// layout built for a different scene, plus every error from [`render_scene`].
pub fn render_scene_with_chunks(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
    chunks: &ChunkLayout,
) -> Result<RgbaImage, SplatError> {
    validate_render_target(viewport, options)?;
    let Some(lod) = &options.lod else {
        return Err(SplatError::InvalidChunking {
            detail: "chunked rendering requires lod options",
        });
    };
    let selection = Some(crate::lod::select_lod_with_chunks(
        scene, chunks, camera, viewport, lod,
    )?);
    render_with_selection(scene, camera, viewport, options, selection)
}

fn validate_render_target(viewport: Viewport, options: &RenderOptions) -> Result<(), SplatError> {
    let invalid_width = viewport.width == 0 || viewport.width > u32::from(u16::MAX);
    let invalid_height = viewport.height == 0 || viewport.height > u32::from(u16::MAX);
    if invalid_width || invalid_height {
        return Err(SplatError::InvalidViewport {
            width: viewport.width,
            height: viewport.height,
        });
    }
    let pixel_count = viewport.pixel_count();
    if pixel_count > options.max_pixels {
        return Err(SplatError::PixelBudgetExceeded {
            pixels: pixel_count,
            limit: options.max_pixels,
        });
    }
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    debug_assert!(pixel_count <= options.max_pixels);
    Ok(())
}

fn render_with_selection(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
    selection: Option<LodSelection>,
) -> Result<RgbaImage, SplatError> {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    let view = camera.require_view(viewport.width, viewport.height)?;
    let sorted = if selection.is_none() {
        Some(sort_scene(scene, camera)?)
    } else {
        None
    };
    let width = usize::try_from(viewport.width).map_err(|_| SplatError::InvalidViewport {
        width: viewport.width,
        height: viewport.height,
    })?;
    let height = usize::try_from(viewport.height).map_err(|_| SplatError::InvalidViewport {
        width: viewport.width,
        height: viewport.height,
    })?;
    let pixel_count = viewport.pixel_count();
    let count = usize::try_from(pixel_count).map_err(|_| SplatError::PixelBudgetExceeded {
        pixels: pixel_count,
        limit: options.max_pixels,
    })?;
    let mut frame = Frame::new(viewport, width, height, count);
    let mut depth: Option<Vec<DepthSlot>> = None;
    {
        #[cfg(feature = "tracing")]
        let _raster_span = tracing::info_span!(
            "splat.raster",
            component = "splat-core",
            sets = scene.sets().len() as u64
        )
        .entered();
        for (set_index, set) in scene.sets().iter().enumerate() {
            let order: Option<&[u32]> = selection
                .as_ref()
                .and_then(|sel| sel.indices(set_index))
                .or_else(|| sorted.as_ref().and_then(|s| s.indices(set_index)));
            match set {
                PrimitiveSet::Gaussians(cloud) => {
                    frame.draw_gaussian_cloud(&view, cloud, order, options);
                }
                PrimitiveSet::SoftTriangles(items) => {
                    frame.draw_soft_triangle_slice(&view, items, order, options);
                }
                PrimitiveSet::Mesh(mesh) => {
                    let buffer =
                        depth.get_or_insert_with(|| vec![(f32::INFINITY, u64::MAX); count]);
                    frame.draw_mesh(&view, mesh, buffer);
                }
            }
            if frame.is_fully_opaque() {
                break;
            }
        }
    }
    #[cfg(feature = "tracing")]
    let _resolve_span = tracing::info_span!("splat.resolve", component = "splat-core").entered();
    let image = frame.resolve(options.background);
    debug_assert_eq!(image.width(), viewport.width);
    Ok(image)
}

/// Shared read-only projection state passed to parallel primitive projectors.
#[derive(Clone, Copy)]
pub(super) struct ProjectionContext<'a> {
    pub(super) view: &'a View,
    pub(super) viewport: Viewport,
    pub(super) active_mask: &'a [u64],
    pub(super) tiles_x: usize,
    pub(super) min_alpha: f32,
    pub(super) max_sh_degree: u8,
}

/// Accumulator framebuffer with front-to-back premultiplied colour and 8x8 tile masks.
pub(super) struct Frame {
    pub(super) viewport: Viewport,
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) tiles_x: usize,
    pub(super) tiles_y: usize,
    pub(super) color: Vec<[f32; 3]>,
    pub(super) transmittance: Vec<f32>,
    /// One `u64` per 8x8 tile: bit `(ly * 8 + lx)` is 1 while `transmittance > 1e-6`.
    pub(super) active_mask: Vec<u64>,
    pub(super) opaque_pixels: usize,
}

impl Frame {
    fn new(viewport: Viewport, width: usize, height: usize, count: usize) -> Self {
        debug_assert_eq!(width.saturating_mul(height), count);
        let tiles_x = width.div_ceil(TILE_SIZE);
        let tiles_y = height.div_ceil(TILE_SIZE);
        let active_mask = init_active_mask(width, height, tiles_x, tiles_y);
        Self {
            viewport,
            width,
            height,
            tiles_x,
            tiles_y,
            color: vec![[0.0; 3]; count],
            transmittance: vec![1.0; count],
            active_mask,
            opaque_pixels: 0,
        }
    }

    #[inline]
    pub(super) fn is_fully_opaque(&self) -> bool {
        self.opaque_pixels >= self.transmittance.len()
    }

    #[inline]
    pub(super) fn mark_opaque(&mut self, x: usize, y: usize) {
        let tx = x / TILE_SIZE;
        let ty = y / TILE_SIZE;
        let lx = x % TILE_SIZE;
        let ly = y % TILE_SIZE;
        let tile_idx = ty.saturating_mul(self.tiles_x).saturating_add(tx);
        let bit = 1_u64 << ly.saturating_mul(TILE_SIZE).saturating_add(lx);
        if (self.active_mask[tile_idx] & bit) != 0 {
            self.active_mask[tile_idx] &= !bit;
            self.opaque_pixels = self.opaque_pixels.saturating_add(1);
        }
    }

    #[inline]
    pub(super) fn write_opaque(&mut self, x: usize, y: usize, index: usize, color: [f32; 3]) {
        self.color[index] = color;
        let prev = self.transmittance[index];
        self.transmittance[index] = 0.0;
        if prev > OPAQUE_TRANSMITTANCE {
            self.mark_opaque(x, y);
        }
    }

    fn resolve(&self, background: [u8; 4]) -> RgbaImage {
        let pixel_count = self.color.len();
        debug_assert_eq!(self.transmittance.len(), pixel_count);
        let background_rgb = [
            f32::from(background[0]) / 255.0,
            f32::from(background[1]) / 255.0,
            f32::from(background[2]) / 255.0,
        ];
        let background_alpha = f32::from(background[3]) / 255.0;
        let mut pixels = Vec::with_capacity(pixel_count.saturating_mul(4));
        for (index, premultiplied) in self.color.iter().enumerate() {
            let transmittance = self.transmittance[index].clamp(0.0, 1.0);
            let alpha = 1.0 - transmittance;
            let red = premultiplied[0] + background_rgb[0] * transmittance;
            let green = premultiplied[1] + background_rgb[1] * transmittance;
            let blue = premultiplied[2] + background_rgb[2] * transmittance;
            let output_alpha = alpha + background_alpha * transmittance;
            pixels.extend_from_slice(&[to_u8(red), to_u8(green), to_u8(blue), to_u8(output_alpha)]);
        }
        debug_assert_eq!(pixels.len(), pixel_count.saturating_mul(4));
        RgbaImage {
            width: self.viewport.width,
            height: self.viewport.height,
            pixels,
        }
    }
}

/// Adds the higher-order SH term for a camera-to-primitive direction.
#[inline]
pub(super) fn shaded_colour(
    base: [f32; 3],
    higher_sh: Option<&ShCoefficients>,
    world: Vec3,
    camera: Vec3,
    max_degree: u8,
) -> [f32; 3] {
    let Some(sh) = higher_sh else {
        return base;
    };
    let additive = sh.shade_capped(math::sub(world, camera), max_degree);
    [
        (base[0] + additive[0]).clamp(0.0, 1.0),
        (base[1] + additive[1]).clamp(0.0, 1.0),
        (base[2] + additive[2]).clamp(0.0, 1.0),
    ]
}

#[inline]
fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}
