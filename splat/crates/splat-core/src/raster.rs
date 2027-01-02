//! Deterministic CPU rasterizers producing RGBA8.
//!
//! The blended path composites Gaussians (EWA footprint) and soft triangles
//! (Triangle Splatting window function) front to back. The opaque path is a
//! scanline edge-function rasterizer with a depth buffer, used for meshes
//! where tiny-skia-style 2D drawing has no depth test.

use crate::camera::{Camera, View};
use crate::chunks::ChunkLayout;
use crate::error::SplatError;
use crate::lod::{LodOptions, LodSelection, select_lod};
use crate::math::{self, Vec3};
use crate::primitive::{
    Gaussian, GaussianCloud, PrimitiveSet, SH_MAX_DEGREE, ShCoefficients, SoftTriangle, SplatScene,
    TriangleMesh,
};
use crate::sort::{sort_scene, worker_thread_count};

/// Threshold below which a pixel is considered opaque and skipped.
const OPAQUE_TRANSMITTANCE: f32 = 1.0e-6;
/// Minimum Gaussians before enabling parallel slab projection & band raster.
const PARALLEL_GAUSSIAN_THRESHOLD: usize = 4_096;
/// Minimum soft triangles before enabling parallel slab projection & band raster.
const PARALLEL_SOFT_THRESHOLD: usize = 2_048;
/// Minimum opaque mesh faces before enabling parallel depth-buffer raster.
const PARALLEL_MESH_FACE_THRESHOLD: usize = 16_384;
/// Maximum viewport pixels for per-thread mesh depth-buffer copies (~6 MB/thread).
const PARALLEL_MESH_MAX_PIXELS: usize = 262_144;
/// Tile side length in pixels (8x8 = 64 pixels = one `u64` active bitmask).
const TILE_SIZE: usize = 8;

/// Precomputed bitmask for horizontal bit ranges `[x0..=x1]` within an 8-pixel tile row.
const TILE_X_MASK: [[u8; 8]; 8] = build_tile_x_masks();
/// Precomputed byte-selector multiplier for vertical row ranges `[y0..=y1]` within an 8x8 tile.
const TILE_Y_REPEAT: [[u64; 8]; 8] = build_tile_y_repeats();

const fn build_tile_x_masks() -> [[u8; 8]; 8] {
    let mut table = [[0_u8; 8]; 8];
    let mut x0 = 0_usize;
    while x0 < 8 {
        let mut x1 = x0;
        while x1 < 8 {
            let mut mask = 0_u8;
            let mut bit = x0;
            while bit <= x1 {
                mask |= 1_u8 << bit;
                bit = bit.wrapping_add(1);
            }
            table[x0][x1] = mask;
            x1 = x1.wrapping_add(1);
        }
        x0 = x0.wrapping_add(1);
    }
    table
}

const fn build_tile_y_repeats() -> [[u64; 8]; 8] {
    let mut table = [[0_u64; 8]; 8];
    let mut y0 = 0_usize;
    while y0 < 8 {
        let mut y1 = y0;
        while y1 < 8 {
            let mut mask = 0_u64;
            let mut row = y0;
            while row <= y1 {
                mask |= 1_u64 << row.wrapping_mul(8);
                row = row.wrapping_add(1);
            }
            table[y0][y1] = mask;
            y1 = y1.wrapping_add(1);
        }
        y0 = y0.wrapping_add(1);
    }
    table
}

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
    let pixel_count = viewport.pixel_count();
    let count = usize::try_from(pixel_count).map_err(|_| SplatError::PixelBudgetExceeded {
        pixels: pixel_count,
        limit: options.max_pixels,
    })?;
    let mut frame = Frame::new(viewport, count);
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
                PrimitiveSet::Gaussians(items) => {
                    if let Some(cloud) = scene.gaussian_cloud(set_index) {
                        frame.draw_gaussian_cloud(&view, cloud, order, options);
                    } else {
                        frame.draw_gaussian_slice(&view, items, order, options);
                    }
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

#[derive(Clone, Copy)]
struct ProjectedGaussian {
    x0: u16,
    x1: u16,
    y0: u16,
    y1: u16,
    center: [f32; 2],
    conic: [f32; 3],
    opacity: f32,
    color: [f32; 3],
}

#[derive(Clone, Copy)]
struct ProjectedSoftTriangle {
    x0: u16,
    x1: u16,
    y0: u16,
    y1: u16,
    window: SoftTriangleWindow,
    opacity: f32,
    color: [f32; 3],
}

struct Frame {
    viewport: Viewport,
    width: usize,
    height: usize,
    tiles_x: usize,
    tiles_y: usize,
    color: Vec<[f32; 3]>,
    transmittance: Vec<f32>,
    /// One `u64` per 8x8 tile: bit `(ly * 8 + lx)` is 1 while `transmittance > 1e-6`.
    active_mask: Vec<u64>,
    opaque_pixels: usize,
}

impl Frame {
    fn new(viewport: Viewport, count: usize) -> Self {
        let width = usize::try_from(viewport.width).unwrap_or(0);
        let height = usize::try_from(viewport.height).unwrap_or(0);
        debug_assert_eq!(width.saturating_mul(height), count);
        let tiles_x = width.div_ceil(TILE_SIZE);
        let tiles_y = height.div_ceil(TILE_SIZE);
        let tile_count = tiles_x.saturating_mul(tiles_y);
        let mut active_mask = vec![0_u64; tile_count];
        for ty in 0..tiles_y {
            let y_base = ty.saturating_mul(TILE_SIZE);
            let rows = height.saturating_sub(y_base).min(TILE_SIZE);
            for tx in 0..tiles_x {
                let x_base = tx.saturating_mul(TILE_SIZE);
                let cols = width.saturating_sub(x_base).min(TILE_SIZE);
                if rows > 0 && cols > 0 {
                    let x_bits = TILE_X_MASK[0][cols.saturating_sub(1)];
                    let y_rep = TILE_Y_REPEAT[0][rows.saturating_sub(1)];
                    let tile_idx = ty.saturating_mul(tiles_x).saturating_add(tx);
                    active_mask[tile_idx] = u64::from(x_bits).wrapping_mul(y_rep);
                }
            }
        }
        debug_assert_eq!(active_mask.len(), tile_count);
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
    fn is_fully_opaque(&self) -> bool {
        self.opaque_pixels >= self.transmittance.len()
    }

    #[inline]
    fn mark_opaque(&mut self, x: usize, y: usize) {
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
    fn write_opaque(&mut self, x: usize, y: usize, index: usize, color: [f32; 3]) {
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

    fn draw_gaussian_cloud(
        &mut self,
        view: &View,
        cloud: &GaussianCloud,
        order: Option<&[u32]>,
        options: &RenderOptions,
    ) {
        let total = order.map_or(cloud.len(), <[u32]>::len);
        debug_assert!(self.width > 0 && self.height > 0);
        if total == 0 || self.is_fully_opaque() {
            return;
        }
        let threads = worker_thread_count(total, PARALLEL_GAUSSIAN_THRESHOLD / 2);
        if total < PARALLEL_GAUSSIAN_THRESHOLD || threads <= 1 {
            match order {
                Some(indices) => {
                    for &index in indices {
                        if self.is_fully_opaque() {
                            break;
                        }
                        if let Some(pg) = project_gaussian_from_cloud(
                            view,
                            self.viewport,
                            &self.active_mask,
                            self.tiles_x,
                            cloud,
                            index,
                            options.min_alpha,
                            options.max_sh_degree,
                        ) {
                            self.blend_projected_gaussian(&pg, options.min_alpha);
                        }
                    }
                }
                None => {
                    for idx in 0..cloud.len() {
                        if self.is_fully_opaque() {
                            break;
                        }
                        if let Ok(index) = u32::try_from(idx)
                            && let Some(pg) = project_gaussian_from_cloud(
                                view,
                                self.viewport,
                                &self.active_mask,
                                self.tiles_x,
                                cloud,
                                index,
                                options.min_alpha,
                                options.max_sh_degree,
                            )
                        {
                            self.blend_projected_gaussian(&pg, options.min_alpha);
                        }
                    }
                }
            }
            debug_assert!(self.opaque_pixels <= self.transmittance.len());
            return;
        }

        // Front-to-back adaptive slab schedule: small initial slabs saturate
        // interior 8x8 tile masks quickly so later large slabs discard 95%+
        // of occluded Gaussians before EWA covariance projection with minimal
        // thread-spawn overhead.
        let mut cursor = 0_usize;
        let mut slab_index = 0_usize;
        while cursor < total && !self.is_fully_opaque() {
            let slab_size = match slab_index {
                0 => 8_192,
                1 => 32_768,
                2 => 131_072,
                _ => 524_288,
            };
            let end = cursor.saturating_add(slab_size).min(total);
            slab_index = slab_index.saturating_add(1);
            let slab_len = end.saturating_sub(cursor);
            let proj_threads = worker_thread_count(slab_len, 4_096).min(threads);
            let chunk = slab_len.div_ceil(proj_threads).max(1);
            let active_ref: &[u64] = &self.active_mask;
            let tiles_x = self.tiles_x;
            let viewport = self.viewport;
            let min_alpha = options.min_alpha;
            let max_sh = options.max_sh_degree;

            let mut survivor_chunks: Vec<Vec<ProjectedGaussian>> = Vec::with_capacity(proj_threads);
            std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(proj_threads);
                let mut start = cursor;
                while start < end {
                    let stop = start.saturating_add(chunk).min(end);
                    handles.push(scope.spawn(move || {
                        let mut local = Vec::new();
                        match order {
                            Some(indices) => {
                                for &index in &indices[start..stop] {
                                    if let Some(pg) = project_gaussian_from_cloud(
                                        view, viewport, active_ref, tiles_x, cloud, index,
                                        min_alpha, max_sh,
                                    ) {
                                        local.push(pg);
                                    }
                                }
                            }
                            None => {
                                for idx in start..stop {
                                    if let Ok(index) = u32::try_from(idx)
                                        && let Some(pg) = project_gaussian_from_cloud(
                                            view, viewport, active_ref, tiles_x, cloud, index,
                                            min_alpha, max_sh,
                                        )
                                    {
                                        local.push(pg);
                                    }
                                }
                            }
                        }
                        local
                    }));
                    start = stop;
                }
                for handle in handles {
                    if let Ok(part) = handle.join()
                        && !part.is_empty()
                    {
                        survivor_chunks.push(part);
                    }
                }
            });

            self.blend_gaussian_survivors(&survivor_chunks, min_alpha, threads);
            cursor = end;
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn blend_gaussian_survivors(
        &mut self,
        survivor_chunks: &[Vec<ProjectedGaussian>],
        min_alpha: f32,
        max_threads: usize,
    ) {
        let total_survivors: usize = survivor_chunks.iter().map(Vec::len).sum();
        if total_survivors == 0 {
            return;
        }
        #[cfg(feature = "tracing")]
        let _tile_span = tracing::info_span!(
            "splat.tile_bin",
            component = "splat-core",
            survivors = total_survivors as u64
        )
        .entered();
        debug_assert!(self.tiles_y > 0);
        let band_threads = max_threads.min(self.tiles_y);
        if total_survivors < 64 || band_threads <= 1 {
            for chunk in survivor_chunks {
                for pg in chunk {
                    if self.is_fully_opaque() {
                        return;
                    }
                    self.blend_projected_gaussian(pg, min_alpha);
                }
            }
            return;
        }

        let tiles_per_band = self.tiles_y.div_ceil(band_threads);
        let width = self.width;
        let height = self.height;
        let tiles_x = self.tiles_x;
        let mut color_rest = self.color.as_mut_slice();
        let mut trans_rest = self.transmittance.as_mut_slice();
        let mut mask_rest = self.active_mask.as_mut_slice();
        let mut delta_opaque = 0_usize;

        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(band_threads);
            let mut ty_start = 0_usize;
            while ty_start < self.tiles_y {
                let ty_end = ty_start.saturating_add(tiles_per_band).min(self.tiles_y);
                let y_start = ty_start.saturating_mul(TILE_SIZE);
                let y_end_excl = ty_end.saturating_mul(TILE_SIZE).min(height);
                let band_pixels = y_end_excl.saturating_sub(y_start).saturating_mul(width);
                let band_tiles = ty_end.saturating_sub(ty_start).saturating_mul(tiles_x);
                let (c_band, c_next) = color_rest.split_at_mut(band_pixels);
                color_rest = c_next;
                let (t_band, t_next) = trans_rest.split_at_mut(band_pixels);
                trans_rest = t_next;
                let (m_band, m_next) = mask_rest.split_at_mut(band_tiles);
                mask_rest = m_next;

                handles.push(scope.spawn(move || {
                    let mut band_opaque_delta = 0_usize;
                    let mut active_remaining: usize =
                        m_band.iter().map(|m| m.count_ones() as usize).sum();
                    if active_remaining == 0 {
                        return 0_usize;
                    }
                    let y_end_incl = y_end_excl.saturating_sub(1);
                    for chunk in survivor_chunks {
                        for pg in chunk {
                            let pg_y0 = usize::from(pg.y0);
                            let pg_y1 = usize::from(pg.y1);
                            if pg_y1 < y_start || pg_y0 > y_end_incl {
                                continue;
                            }
                            let by0 = pg_y0.max(y_start);
                            let by1 = pg_y1.min(y_end_incl);
                            let bx0 = usize::from(pg.x0);
                            let bx1 = usize::from(pg.x1);
                            if !bbox_touches_active_band(
                                m_band, tiles_x, ty_start, bx0, bx1, by0, by1,
                            ) {
                                continue;
                            }
                            let newly_opaque = blend_gaussian_into_band(
                                c_band, t_band, m_band, width, tiles_x, y_start, ty_start, pg, bx0,
                                bx1, by0, by1, min_alpha,
                            );
                            band_opaque_delta = band_opaque_delta.saturating_add(newly_opaque);
                            active_remaining = active_remaining.saturating_sub(newly_opaque);
                            if active_remaining == 0 {
                                return band_opaque_delta;
                            }
                        }
                    }
                    band_opaque_delta
                }));
                ty_start = ty_end;
            }
            for handle in handles {
                if let Ok(delta) = handle.join() {
                    delta_opaque = delta_opaque.saturating_add(delta);
                }
            }
        });
        self.opaque_pixels = self.opaque_pixels.saturating_add(delta_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn blend_projected_gaussian(&mut self, pg: &ProjectedGaussian, min_alpha: f32) {
        let bx0 = usize::from(pg.x0);
        let bx1 = usize::from(pg.x1);
        let by0 = usize::from(pg.y0);
        let by1 = usize::from(pg.y1);
        debug_assert!(bx0 <= bx1 && bx1 < self.width);
        let newly_opaque = blend_gaussian_into_band(
            &mut self.color,
            &mut self.transmittance,
            &mut self.active_mask,
            self.width,
            self.tiles_x,
            0,
            0,
            pg,
            bx0,
            bx1,
            by0,
            by1,
            min_alpha,
        );
        self.opaque_pixels = self.opaque_pixels.saturating_add(newly_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_gaussian_slice(
        &mut self,
        view: &View,
        items: &[Gaussian],
        order: Option<&[u32]>,
        options: &RenderOptions,
    ) {
        debug_assert!(self.width > 0 && self.height > 0);
        match order {
            Some(indices) => {
                for &index in indices {
                    if self.is_fully_opaque() {
                        break;
                    }
                    if let Ok(idx) = usize::try_from(index)
                        && let Some(gaussian) = items.get(idx)
                    {
                        self.draw_gaussian(
                            view,
                            gaussian,
                            options.min_alpha,
                            options.max_sh_degree,
                        );
                    }
                }
            }
            None => {
                for gaussian in items {
                    if self.is_fully_opaque() {
                        break;
                    }
                    self.draw_gaussian(view, gaussian, options.min_alpha, options.max_sh_degree);
                }
            }
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_gaussian(
        &mut self,
        view: &View,
        gaussian: &Gaussian,
        min_alpha: f32,
        max_sh_degree: u8,
    ) {
        debug_assert!(self.width > 0 && self.height > 0);
        if let Some(pg) = project_gaussian_fields(
            view,
            self.viewport,
            &self.active_mask,
            self.tiles_x,
            gaussian.position,
            gaussian.scale,
            gaussian.rotation,
            gaussian.opacity,
            gaussian.color,
            gaussian.higher_sh.as_ref(),
            min_alpha,
            max_sh_degree,
        ) {
            self.blend_projected_gaussian(&pg, min_alpha);
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_soft_triangle_slice(
        &mut self,
        view: &View,
        items: &[SoftTriangle],
        order: Option<&[u32]>,
        options: &RenderOptions,
    ) {
        let total = order.map_or(items.len(), <[u32]>::len);
        debug_assert!(self.width > 0 && self.height > 0);
        if total == 0 || self.is_fully_opaque() {
            return;
        }
        let threads = worker_thread_count(total, PARALLEL_SOFT_THRESHOLD / 2);
        if total < PARALLEL_SOFT_THRESHOLD || threads <= 1 {
            match order {
                Some(indices) => {
                    for &index in indices {
                        if self.is_fully_opaque() {
                            break;
                        }
                        if let Ok(idx) = usize::try_from(index)
                            && let Some(triangle) = items.get(idx)
                            && let Some(pt) = project_soft_triangle(
                                view,
                                self.viewport,
                                &self.active_mask,
                                self.tiles_x,
                                triangle,
                                options.min_alpha,
                                options.max_sh_degree,
                            )
                        {
                            self.blend_projected_soft_triangle(&pt, options.min_alpha);
                        }
                    }
                }
                None => {
                    for triangle in items {
                        if self.is_fully_opaque() {
                            break;
                        }
                        if let Some(pt) = project_soft_triangle(
                            view,
                            self.viewport,
                            &self.active_mask,
                            self.tiles_x,
                            triangle,
                            options.min_alpha,
                            options.max_sh_degree,
                        ) {
                            self.blend_projected_soft_triangle(&pt, options.min_alpha);
                        }
                    }
                }
            }
            debug_assert!(self.opaque_pixels <= self.transmittance.len());
            return;
        }

        let mut cursor = 0_usize;
        let mut slab_index = 0_usize;
        while cursor < total && !self.is_fully_opaque() {
            let slab_size = match slab_index {
                0 => 4_096,
                1 => 16_384,
                _ => 65_536,
            };
            let end = cursor.saturating_add(slab_size).min(total);
            slab_index = slab_index.saturating_add(1);
            let slab_len = end.saturating_sub(cursor);
            let proj_threads = worker_thread_count(slab_len, 2_048).min(threads);
            let chunk = slab_len.div_ceil(proj_threads).max(1);
            let active_ref: &[u64] = &self.active_mask;
            let tiles_x = self.tiles_x;
            let viewport = self.viewport;
            let min_alpha = options.min_alpha;
            let max_sh = options.max_sh_degree;

            let mut survivor_chunks: Vec<Vec<ProjectedSoftTriangle>> =
                Vec::with_capacity(proj_threads);
            std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(proj_threads);
                let mut start = cursor;
                while start < end {
                    let stop = start.saturating_add(chunk).min(end);
                    handles.push(scope.spawn(move || {
                        let mut local = Vec::new();
                        match order {
                            Some(indices) => {
                                for &index in &indices[start..stop] {
                                    if let Ok(idx) = usize::try_from(index)
                                        && let Some(triangle) = items.get(idx)
                                        && let Some(pt) = project_soft_triangle(
                                            view, viewport, active_ref, tiles_x, triangle,
                                            min_alpha, max_sh,
                                        )
                                    {
                                        local.push(pt);
                                    }
                                }
                            }
                            None => {
                                for triangle in &items[start..stop] {
                                    if let Some(pt) = project_soft_triangle(
                                        view, viewport, active_ref, tiles_x, triangle, min_alpha,
                                        max_sh,
                                    ) {
                                        local.push(pt);
                                    }
                                }
                            }
                        }
                        local
                    }));
                    start = stop;
                }
                for handle in handles {
                    if let Ok(part) = handle.join()
                        && !part.is_empty()
                    {
                        survivor_chunks.push(part);
                    }
                }
            });

            self.blend_soft_triangle_survivors(&survivor_chunks, min_alpha, threads);
            cursor = end;
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn blend_soft_triangle_survivors(
        &mut self,
        survivor_chunks: &[Vec<ProjectedSoftTriangle>],
        min_alpha: f32,
        max_threads: usize,
    ) {
        let total_survivors: usize = survivor_chunks.iter().map(Vec::len).sum();
        if total_survivors == 0 {
            return;
        }
        debug_assert!(self.tiles_y > 0);
        let band_threads = max_threads.min(self.tiles_y);
        if total_survivors < 32 || band_threads <= 1 {
            for chunk in survivor_chunks {
                for pt in chunk {
                    if self.is_fully_opaque() {
                        return;
                    }
                    self.blend_projected_soft_triangle(pt, min_alpha);
                }
            }
            return;
        }

        let tiles_per_band = self.tiles_y.div_ceil(band_threads);
        let width = self.width;
        let height = self.height;
        let tiles_x = self.tiles_x;
        let mut color_rest = self.color.as_mut_slice();
        let mut trans_rest = self.transmittance.as_mut_slice();
        let mut mask_rest = self.active_mask.as_mut_slice();
        let mut delta_opaque = 0_usize;

        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(band_threads);
            let mut ty_start = 0_usize;
            while ty_start < self.tiles_y {
                let ty_end = ty_start.saturating_add(tiles_per_band).min(self.tiles_y);
                let y_start = ty_start.saturating_mul(TILE_SIZE);
                let y_end_excl = ty_end.saturating_mul(TILE_SIZE).min(height);
                let band_pixels = y_end_excl.saturating_sub(y_start).saturating_mul(width);
                let band_tiles = ty_end.saturating_sub(ty_start).saturating_mul(tiles_x);
                let (c_band, c_next) = color_rest.split_at_mut(band_pixels);
                color_rest = c_next;
                let (t_band, t_next) = trans_rest.split_at_mut(band_pixels);
                trans_rest = t_next;
                let (m_band, m_next) = mask_rest.split_at_mut(band_tiles);
                mask_rest = m_next;

                handles.push(scope.spawn(move || {
                    let mut band_opaque_delta = 0_usize;
                    let mut active_remaining: usize =
                        m_band.iter().map(|m| m.count_ones() as usize).sum();
                    if active_remaining == 0 {
                        return 0_usize;
                    }
                    let y_end_incl = y_end_excl.saturating_sub(1);
                    for chunk in survivor_chunks {
                        for pt in chunk {
                            let pt_y0 = usize::from(pt.y0);
                            let pt_y1 = usize::from(pt.y1);
                            if pt_y1 < y_start || pt_y0 > y_end_incl {
                                continue;
                            }
                            let by0 = pt_y0.max(y_start);
                            let by1 = pt_y1.min(y_end_incl);
                            let bx0 = usize::from(pt.x0);
                            let bx1 = usize::from(pt.x1);
                            if !bbox_touches_active_band(
                                m_band, tiles_x, ty_start, bx0, bx1, by0, by1,
                            ) {
                                continue;
                            }
                            let newly_opaque = blend_soft_triangle_into_band(
                                c_band, t_band, m_band, width, tiles_x, y_start, ty_start, pt, bx0,
                                bx1, by0, by1, min_alpha,
                            );
                            band_opaque_delta = band_opaque_delta.saturating_add(newly_opaque);
                            active_remaining = active_remaining.saturating_sub(newly_opaque);
                            if active_remaining == 0 {
                                return band_opaque_delta;
                            }
                        }
                    }
                    band_opaque_delta
                }));
                ty_start = ty_end;
            }
            for handle in handles {
                if let Ok(delta) = handle.join() {
                    delta_opaque = delta_opaque.saturating_add(delta);
                }
            }
        });
        self.opaque_pixels = self.opaque_pixels.saturating_add(delta_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn blend_projected_soft_triangle(&mut self, pt: &ProjectedSoftTriangle, min_alpha: f32) {
        let bx0 = usize::from(pt.x0);
        let bx1 = usize::from(pt.x1);
        let by0 = usize::from(pt.y0);
        let by1 = usize::from(pt.y1);
        debug_assert!(bx0 <= bx1 && bx1 < self.width);
        let newly_opaque = blend_soft_triangle_into_band(
            &mut self.color,
            &mut self.transmittance,
            &mut self.active_mask,
            self.width,
            self.tiles_x,
            0,
            0,
            pt,
            bx0,
            bx1,
            by0,
            by1,
            min_alpha,
        );
        self.opaque_pixels = self.opaque_pixels.saturating_add(newly_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_mesh(&mut self, view: &View, mesh: &TriangleMesh, depth: &mut [DepthSlot]) {
        let face_count = mesh.faces.len();
        let pixel_count = self.color.len();
        debug_assert_eq!(depth.len(), pixel_count);
        if face_count == 0 {
            return;
        }
        let threads = worker_thread_count(face_count, PARALLEL_MESH_FACE_THRESHOLD / 2);
        if face_count < PARALLEL_MESH_FACE_THRESHOLD
            || threads <= 1
            || pixel_count > PARALLEL_MESH_MAX_PIXELS
        {
            for (face_index, face) in mesh.faces.iter().enumerate() {
                self.draw_mesh_face(view, mesh, face_index, *face, depth);
            }
            debug_assert!(self.opaque_pixels <= pixel_count);
            return;
        }

        let chunk_size = face_count.div_ceil(threads);
        let width = self.width;
        let viewport = self.viewport;
        let mut results: Vec<(Vec<DepthSlot>, Vec<[f32; 3]>)> = Vec::with_capacity(threads);
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(threads);
            let mut start = 0_usize;
            while start < face_count {
                let end = start.saturating_add(chunk_size).min(face_count);
                handles.push(scope.spawn(move || {
                    let mut local_depth = vec![(f32::INFINITY, u64::MAX); pixel_count];
                    let mut local_color = vec![[0.0_f32; 3]; pixel_count];
                    for face_index in start..end {
                        raster_mesh_face_into(
                            view,
                            viewport,
                            width,
                            mesh,
                            face_index,
                            mesh.faces[face_index],
                            &mut local_depth,
                            &mut local_color,
                        );
                    }
                    (local_depth, local_color)
                }));
                start = end;
            }
            for handle in handles {
                if let Ok(part) = handle.join() {
                    results.push(part);
                }
            }
        });

        for (local_depth, local_color) in results {
            for y in 0..self.height {
                let row = y.saturating_mul(width);
                for x in 0..width {
                    let index = row.saturating_add(x);
                    let candidate = local_depth[index];
                    if !candidate.0.is_finite() {
                        continue;
                    }
                    let slot = &mut depth[index];
                    if candidate.0 < slot.0 || (candidate.0 == slot.0 && candidate.1 < slot.1) {
                        *slot = candidate;
                        self.write_opaque(x, y, index, local_color[index]);
                    }
                }
            }
        }
        debug_assert!(self.opaque_pixels <= pixel_count);
    }

    fn draw_mesh_face(
        &mut self,
        view: &View,
        mesh: &TriangleMesh,
        face_index: usize,
        face: [u32; 3],
        depth: &mut [DepthSlot],
    ) {
        debug_assert_eq!(depth.len(), self.color.len());
        let Some(mut vertices) = mesh_vertices(mesh, face) else {
            return;
        };
        let face_color = mesh
            .face_colors
            .get(face_index)
            .copied()
            .filter(|color| color.iter().all(|value| value.is_finite()));
        for vertex in &mut vertices {
            vertex.position = view.view_position(vertex.position);
        }
        let (clipped, clipped_len) = clip_near(&vertices, view.near);
        if clipped_len < 3 {
            return;
        }
        debug_assert!(clipped_len <= 4);
        for fan in 1..clipped_len.saturating_sub(1) {
            let triangle = [clipped[0], clipped[fan], clipped[fan.saturating_add(1)]];
            self.raster_triangle(view, triangle, face_color, depth);
        }
    }

    fn raster_triangle(
        &mut self,
        view: &View,
        triangle: [ClipVertex; 3],
        face_color: Option<[f32; 4]>,
        depth: &mut [DepthSlot],
    ) {
        debug_assert!(self.width > 0 && self.height > 0);
        let mut projected = [
            project_clip_vertex(view, triangle[0]),
            project_clip_vertex(view, triangle[1]),
            project_clip_vertex(view, triangle[2]),
        ];
        let mut area = edge(
            projected[0].screen,
            projected[1].screen,
            projected[2].screen,
        );
        if !area.is_finite() || area.abs() < 1.0e-6 {
            return;
        }
        if area < 0.0 {
            projected.swap(1, 2);
            area = -area;
        }
        let min_x_f = projected[0].screen[0]
            .min(projected[1].screen[0])
            .min(projected[2].screen[0]);
        let max_x_f = projected[0].screen[0]
            .max(projected[1].screen[0])
            .max(projected[2].screen[0]);
        let min_y_f = projected[0].screen[1]
            .min(projected[1].screen[1])
            .min(projected[2].screen[1]);
        let max_y_f = projected[0].screen[1]
            .max(projected[1].screen[1])
            .max(projected[2].screen[1]);
        let Some((min_x, max_x, min_y, max_y)) =
            clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, self.viewport)
        else {
            return;
        };
        let key = triangle_key(&projected);
        let inverse_depths = [
            1.0 / projected[0].depth,
            1.0 / projected[1].depth,
            1.0 / projected[2].depth,
        ];
        for y in min_y..=max_y {
            let row = y.saturating_mul(self.width);
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let point = [x as f32 + 0.5, py];
                let w0 = edge(projected[1].screen, projected[2].screen, point);
                let w1 = edge(projected[2].screen, projected[0].screen, point);
                let w2 = edge(projected[0].screen, projected[1].screen, point);
                if w0 < -1.0e-6 || w1 < -1.0e-6 || w2 < -1.0e-6 {
                    continue;
                }
                let b0 = w0 / area;
                let b1 = w1 / area;
                let b2 = w2 / area;
                let inverse_z =
                    b0 * inverse_depths[0] + b1 * inverse_depths[1] + b2 * inverse_depths[2];
                if !inverse_z.is_finite() || inverse_z <= 0.0 {
                    continue;
                }
                let z = 1.0 / inverse_z;
                let index = row.saturating_add(x);
                let slot = &mut depth[index];
                if z > slot.0 || (z == slot.0 && key >= slot.1) {
                    continue;
                }
                let color = triangle_pixel_color(
                    face_color,
                    &projected,
                    [b0, b1, b2],
                    inverse_depths,
                    inverse_z,
                );
                if !color.iter().all(|value| value.is_finite()) {
                    continue;
                }
                *slot = (z, key);
                self.write_opaque(x, y, index, color);
            }
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }
}

#[inline]
// Internal hot-path SoA projector; kept flat to avoid per-splat struct packing overhead.
#[allow(clippy::too_many_arguments)]
fn project_gaussian_from_cloud(
    view: &View,
    viewport: Viewport,
    active_mask: &[u64],
    tiles_x: usize,
    cloud: &GaussianCloud,
    index: u32,
    min_alpha: f32,
    max_sh_degree: u8,
) -> Option<ProjectedGaussian> {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    debug_assert!(tiles_x > 0);
    let idx = usize::try_from(index).ok()?;
    let position = *cloud.positions().get(idx)?;
    let scale = *cloud.scales().get(idx)?;
    let rotation = *cloud.rotations().get(idx)?;
    let raw_opacity = *cloud.opacities().get(idx)?;
    let color = *cloud.colors().get(idx)?;
    let higher_sh = if max_sh_degree > 0 && cloud.has_higher_sh() {
        cloud.higher_sh_for(index)
    } else {
        None
    };
    project_gaussian_fields(
        view,
        viewport,
        active_mask,
        tiles_x,
        position,
        scale,
        rotation,
        raw_opacity,
        color,
        higher_sh,
        min_alpha,
        max_sh_degree,
    )
}

#[inline]
// Internal hot-path Gaussian EWA projector; flat scalar arguments stay in registers.
#[allow(clippy::too_many_arguments)]
fn project_gaussian_fields(
    view: &View,
    viewport: Viewport,
    active_mask: &[u64],
    tiles_x: usize,
    position: [f32; 3],
    scale: [f32; 3],
    rotation: [f32; 4],
    raw_opacity: f32,
    base_color: [f32; 3],
    higher_sh: Option<&ShCoefficients>,
    min_alpha: f32,
    max_sh_degree: u8,
) -> Option<ProjectedGaussian> {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    if !math::is_finite3(position)
        || !math::is_finite3(scale)
        || !raw_opacity.is_finite()
        || !math::is_finite3(base_color)
    {
        return None;
    }
    let opacity = raw_opacity.clamp(0.0, 1.0);
    if opacity < min_alpha {
        return None;
    }
    let view_position = view.view_position(position);
    let depth = view_position[2];
    if !depth.is_finite() || depth <= view.near {
        return None;
    }
    let projected = view.project_view_position(view_position);
    if !projected.x.is_finite() || !projected.y.is_finite() {
        return None;
    }

    // Exact spectral upper bound on the EWA 3-sigma radius:
    // max_eig(J * (V * R * diag(s^2) * R^T * V^T) * J^T + 0.3 I)
    // <= (max_s * focal / depth)^2 * (1 + u^2 + v^2) + 0.3.
    let max_s = scale[0].abs().max(scale[1].abs()).max(scale[2].abs());
    let inv_d = 1.0 / depth;
    let f_d = view.focal * inv_d;
    let u = view_position[0] * inv_d;
    let v = view_position[1] * inv_d;
    let sf = max_s * f_d;
    let lambda_upper = sf * sf * (1.0 + u * u + v * v) + 0.3;
    let r_upper = (3.0 * lambda_upper.sqrt() * 1.001 + 2.0).ceil();
    if r_upper.is_finite() {
        let (ux0, ux1, uy0, uy1) = clamp_screen_bounds(
            projected.x - r_upper,
            projected.x + r_upper,
            projected.y - r_upper,
            projected.y + r_upper,
            viewport,
        )?;
        if !bbox_touches_active(active_mask, tiles_x, ux0, ux1, uy0, uy1) {
            return None;
        }
    }

    let footprint =
        view.gaussian_footprint_from_projected(view_position, projected, scale, rotation)?;
    let radius = footprint.radius.ceil();
    let (x0, x1, y0, y1) = clamp_screen_bounds(
        footprint.center[0] - radius,
        footprint.center[0] + radius,
        footprint.center[1] - radius,
        footprint.center[1] + radius,
        viewport,
    )?;
    if !bbox_touches_active(active_mask, tiles_x, x0, x1, y0, y1) {
        return None;
    }
    let color = shaded_colour(
        base_color,
        higher_sh,
        position,
        view.position,
        max_sh_degree,
    );
    debug_assert!(x0 <= x1 && y0 <= y1);
    Some(ProjectedGaussian {
        x0: u16::try_from(x0).ok()?,
        x1: u16::try_from(x1).ok()?,
        y0: u16::try_from(y0).ok()?,
        y1: u16::try_from(y1).ok()?,
        center: footprint.center,
        conic: footprint.conic,
        opacity,
        color,
    })
}

#[inline]
// Internal hot-path tile-band blender; flat disjoint slice parameters enable borrow splitting.
#[allow(clippy::too_many_arguments)]
fn blend_gaussian_into_band(
    color: &mut [[f32; 3]],
    transmittance: &mut [f32],
    active_mask: &mut [u64],
    width: usize,
    tiles_x: usize,
    band_y_start: usize,
    band_ty_start: usize,
    pg: &ProjectedGaussian,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    min_alpha: f32,
) -> usize {
    debug_assert!(y0 >= band_y_start && y0 <= y1);
    debug_assert!(x0 <= x1 && x1 < width);
    let cx = pg.center[0];
    let cy = pg.center[1];
    let a = pg.conic[0];
    let b2 = 2.0 * pg.conic[1];
    let c = pg.conic[2];
    let opacity = pg.opacity;
    let col = pg.color;
    let mut newly_opaque = 0_usize;

    for y in y0..=y1 {
        let local_y = y.saturating_sub(band_y_start);
        let row_base = local_y.saturating_mul(width);
        let ty_local = (y / TILE_SIZE).saturating_sub(band_ty_start);
        let tile_row = ty_local.saturating_mul(tiles_x);
        let ly_shift = (y % TILE_SIZE).saturating_mul(TILE_SIZE);
        let dy = (y as f32 + 0.5) - cy;
        let c_dy2 = c * dy * dy;
        let b2_dy = b2 * dy;
        for x in x0..=x1 {
            let index = row_base.saturating_add(x);
            let trans = transmittance[index];
            if trans <= OPAQUE_TRANSMITTANCE {
                continue;
            }
            let dx = (x as f32 + 0.5) - cx;
            let power = -0.5 * (a * dx * dx + b2_dy * dx + c_dy2);
            if power < -4.5 {
                continue;
            }
            let alpha = opacity * power.exp();
            if alpha < min_alpha || alpha <= 0.0 {
                continue;
            }
            let weight = trans * alpha;
            color[index][0] += weight * col[0];
            color[index][1] += weight * col[1];
            color[index][2] += weight * col[2];
            let next_t = trans * (1.0 - alpha);
            transmittance[index] = next_t;
            if next_t <= OPAQUE_TRANSMITTANCE {
                let tile_idx = tile_row.saturating_add(x / TILE_SIZE);
                let bit = 1_u64 << ly_shift.saturating_add(x % TILE_SIZE);
                if (active_mask[tile_idx] & bit) != 0 {
                    active_mask[tile_idx] &= !bit;
                    newly_opaque = newly_opaque.saturating_add(1);
                }
            }
        }
    }
    newly_opaque
}

fn project_soft_triangle(
    view: &View,
    viewport: Viewport,
    active_mask: &[u64],
    tiles_x: usize,
    triangle: &SoftTriangle,
    min_alpha: f32,
    max_sh_degree: u8,
) -> Option<ProjectedSoftTriangle> {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    if !triangle.opacity.is_finite()
        || !triangle.sigma.is_finite()
        || !math::is_finite3(triangle.color)
    {
        return None;
    }
    let opacity = triangle.opacity.clamp(0.0, 1.0);
    if opacity < min_alpha {
        return None;
    }
    let mut points = [[0.0_f32; 2]; 3];
    for (index, vertex) in triangle.vertices.iter().enumerate() {
        if !math::is_finite3(*vertex) {
            return None;
        }
        let view_position = view.view_position(*vertex);
        if !view_position[2].is_finite() || view_position[2] <= view.near {
            return None;
        }
        let projected = view.project_view_position(view_position);
        if !projected.x.is_finite() || !projected.y.is_finite() {
            return None;
        }
        points[index] = [projected.x, projected.y];
    }
    let min_x_f = points[0][0].min(points[1][0]).min(points[2][0]);
    let max_x_f = points[0][0].max(points[1][0]).max(points[2][0]);
    let min_y_f = points[0][1].min(points[1][1]).min(points[2][1]);
    let max_y_f = points[0][1].max(points[1][1]).max(points[2][1]);
    let (x0, x1, y0, y1) = clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, viewport)?;
    if !bbox_touches_active(active_mask, tiles_x, x0, x1, y0, y1) {
        return None;
    }
    let window = SoftTriangleWindow::new(points, triangle.sigma)?;
    let centroid = [
        (triangle.vertices[0][0] + triangle.vertices[1][0] + triangle.vertices[2][0]) / 3.0,
        (triangle.vertices[0][1] + triangle.vertices[1][1] + triangle.vertices[2][1]) / 3.0,
        (triangle.vertices[0][2] + triangle.vertices[1][2] + triangle.vertices[2][2]) / 3.0,
    ];
    let color = shaded_colour(
        triangle.color,
        triangle.higher_sh.as_ref(),
        centroid,
        view.position,
        max_sh_degree,
    );
    debug_assert!(x0 <= x1 && y0 <= y1);
    Some(ProjectedSoftTriangle {
        x0: u16::try_from(x0).ok()?,
        x1: u16::try_from(x1).ok()?,
        y0: u16::try_from(y0).ok()?,
        y1: u16::try_from(y1).ok()?,
        window,
        opacity,
        color,
    })
}

#[inline]
// Internal hot-path soft-triangle band blender; flat disjoint slice parameters enable borrow splitting.
#[allow(clippy::too_many_arguments)]
fn blend_soft_triangle_into_band(
    color: &mut [[f32; 3]],
    transmittance: &mut [f32],
    active_mask: &mut [u64],
    width: usize,
    tiles_x: usize,
    band_y_start: usize,
    band_ty_start: usize,
    pt: &ProjectedSoftTriangle,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    min_alpha: f32,
) -> usize {
    debug_assert!(y0 >= band_y_start && y0 <= y1);
    debug_assert!(x0 <= x1 && x1 < width);
    let opacity = pt.opacity;
    let col = pt.color;
    let mut newly_opaque = 0_usize;
    for y in y0..=y1 {
        let local_y = y.saturating_sub(band_y_start);
        let row_base = local_y.saturating_mul(width);
        let ty_local = (y / TILE_SIZE).saturating_sub(band_ty_start);
        let tile_row = ty_local.saturating_mul(tiles_x);
        let ly_shift = (y % TILE_SIZE).saturating_mul(TILE_SIZE);
        let py = y as f32 + 0.5;
        for x in x0..=x1 {
            let index = row_base.saturating_add(x);
            let trans = transmittance[index];
            if trans <= OPAQUE_TRANSMITTANCE {
                continue;
            }
            let coverage = pt.window.coverage_at([x as f32 + 0.5, py]);
            if coverage <= 0.0 {
                continue;
            }
            let alpha = opacity * coverage;
            if alpha < min_alpha || alpha <= 0.0 {
                continue;
            }
            let weight = trans * alpha;
            color[index][0] += weight * col[0];
            color[index][1] += weight * col[1];
            color[index][2] += weight * col[2];
            let next_t = trans * (1.0 - alpha);
            transmittance[index] = next_t;
            if next_t <= OPAQUE_TRANSMITTANCE {
                let tile_idx = tile_row.saturating_add(x / TILE_SIZE);
                let bit = 1_u64 << ly_shift.saturating_add(x % TILE_SIZE);
                if (active_mask[tile_idx] & bit) != 0 {
                    active_mask[tile_idx] &= !bit;
                    newly_opaque = newly_opaque.saturating_add(1);
                }
            }
        }
    }
    newly_opaque
}

// Internal worker-thread mesh face rasterizer writing into thread-local depth/color slices.
#[allow(clippy::too_many_arguments)]
fn raster_mesh_face_into(
    view: &View,
    viewport: Viewport,
    width: usize,
    mesh: &TriangleMesh,
    face_index: usize,
    face: [u32; 3],
    depth: &mut [DepthSlot],
    color_buf: &mut [[f32; 3]],
) {
    debug_assert!(width > 0);
    let Some(mut vertices) = mesh_vertices(mesh, face) else {
        return;
    };
    let face_color = mesh
        .face_colors
        .get(face_index)
        .copied()
        .filter(|color| color.iter().all(|value| value.is_finite()));
    for vertex in &mut vertices {
        vertex.position = view.view_position(vertex.position);
    }
    let (clipped, clipped_len) = clip_near(&vertices, view.near);
    if clipped_len < 3 {
        return;
    }
    for fan in 1..clipped_len.saturating_sub(1) {
        let triangle = [clipped[0], clipped[fan], clipped[fan.saturating_add(1)]];
        let mut projected = [
            project_clip_vertex(view, triangle[0]),
            project_clip_vertex(view, triangle[1]),
            project_clip_vertex(view, triangle[2]),
        ];
        let mut area = edge(
            projected[0].screen,
            projected[1].screen,
            projected[2].screen,
        );
        if !area.is_finite() || area.abs() < 1.0e-6 {
            continue;
        }
        if area < 0.0 {
            projected.swap(1, 2);
            area = -area;
        }
        let min_x_f = projected[0].screen[0]
            .min(projected[1].screen[0])
            .min(projected[2].screen[0]);
        let max_x_f = projected[0].screen[0]
            .max(projected[1].screen[0])
            .max(projected[2].screen[0]);
        let min_y_f = projected[0].screen[1]
            .min(projected[1].screen[1])
            .min(projected[2].screen[1]);
        let max_y_f = projected[0].screen[1]
            .max(projected[1].screen[1])
            .max(projected[2].screen[1]);
        let Some((min_x, max_x, min_y, max_y)) =
            clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, viewport)
        else {
            continue;
        };
        let key = triangle_key(&projected);
        let inverse_depths = [
            1.0 / projected[0].depth,
            1.0 / projected[1].depth,
            1.0 / projected[2].depth,
        ];
        for y in min_y..=max_y {
            let row = y.saturating_mul(width);
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let point = [x as f32 + 0.5, py];
                let w0 = edge(projected[1].screen, projected[2].screen, point);
                let w1 = edge(projected[2].screen, projected[0].screen, point);
                let w2 = edge(projected[0].screen, projected[1].screen, point);
                if w0 < -1.0e-6 || w1 < -1.0e-6 || w2 < -1.0e-6 {
                    continue;
                }
                let b0 = w0 / area;
                let b1 = w1 / area;
                let b2 = w2 / area;
                let inverse_z =
                    b0 * inverse_depths[0] + b1 * inverse_depths[1] + b2 * inverse_depths[2];
                if !inverse_z.is_finite() || inverse_z <= 0.0 {
                    continue;
                }
                let z = 1.0 / inverse_z;
                let index = row.saturating_add(x);
                let slot = &mut depth[index];
                if z > slot.0 || (z == slot.0 && key >= slot.1) {
                    continue;
                }
                let color = triangle_pixel_color(
                    face_color,
                    &projected,
                    [b0, b1, b2],
                    inverse_depths,
                    inverse_z,
                );
                if !color.iter().all(|value| value.is_finite()) {
                    continue;
                }
                *slot = (z, key);
                color_buf[index] = color;
            }
        }
    }
    debug_assert_eq!(depth.len(), color_buf.len());
}

#[inline]
fn triangle_pixel_color(
    face_color: Option<[f32; 4]>,
    projected: &[ProjectedVertex; 3],
    bary: [f32; 3],
    inverse_depths: [f32; 3],
    inverse_z: f32,
) -> [f32; 3] {
    match face_color {
        Some(color) => [color[0], color[1], color[2]],
        None => {
            let w0 = bary[0] * inverse_depths[0] / inverse_z;
            let w1 = bary[1] * inverse_depths[1] / inverse_z;
            let w2 = bary[2] * inverse_depths[2] / inverse_z;
            [
                w0 * projected[0].color[0]
                    + w1 * projected[1].color[0]
                    + w2 * projected[2].color[0],
                w0 * projected[0].color[1]
                    + w1 * projected[1].color[1]
                    + w2 * projected[2].color[1],
                w0 * projected[0].color[2]
                    + w1 * projected[1].color[2]
                    + w2 * projected[2].color[2],
            ]
        }
    }
}

#[inline]
fn clamp_screen_bounds(
    min_x_f: f32,
    max_x_f: f32,
    min_y_f: f32,
    max_y_f: f32,
    viewport: Viewport,
) -> Option<(usize, usize, usize, usize)> {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    if min_x_f.is_nan() || max_x_f.is_nan() || min_y_f.is_nan() || max_y_f.is_nan() {
        return None;
    }
    let w_max = i64::from(viewport.width.saturating_sub(1));
    let h_max = i64::from(viewport.height.saturating_sub(1));
    let min_x_i = min_x_f.floor() as i64;
    let max_x_i = max_x_f.ceil() as i64;
    let min_y_i = min_y_f.floor() as i64;
    let max_y_i = max_y_f.ceil() as i64;
    if max_x_i < 0
        || min_x_i > w_max
        || max_y_i < 0
        || min_y_i > h_max
        || min_x_i > max_x_i
        || min_y_i > max_y_i
    {
        return None;
    }
    let x0 = usize::try_from(min_x_i.max(0)).ok()?;
    let x1 = usize::try_from(max_x_i.min(w_max)).ok()?;
    let y0 = usize::try_from(min_y_i.max(0)).ok()?;
    let y1 = usize::try_from(max_y_i.min(h_max)).ok()?;
    debug_assert!(x0 <= x1 && y0 <= y1);
    Some((x0, x1, y0, y1))
}

#[inline]
fn bbox_touches_active(
    active_mask: &[u64],
    tiles_x: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> bool {
    bbox_touches_active_band(active_mask, tiles_x, 0, x0, x1, y0, y1)
}

#[inline]
// Internal hot-path 8x8 tile-mask intersection query; scalar bounds avoid temporary structs.
#[allow(clippy::too_many_arguments)]
fn bbox_touches_active_band(
    active_mask: &[u64],
    tiles_x: usize,
    ty_offset: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> bool {
    debug_assert!(x0 <= x1 && y0 <= y1);
    debug_assert!(tiles_x > 0);
    let tx0 = x0 / TILE_SIZE;
    let tx1 = x1 / TILE_SIZE;
    let ty0 = y0 / TILE_SIZE;
    let ty1 = y1 / TILE_SIZE;
    for ty in ty0..=ty1 {
        let ly0 = if ty == ty0 { y0 % TILE_SIZE } else { 0 };
        let ly1 = if ty == ty1 { y1 % TILE_SIZE } else { 7 };
        let y_rep = TILE_Y_REPEAT[ly0][ly1];
        let tile_row = ty.saturating_sub(ty_offset).saturating_mul(tiles_x);
        for tx in tx0..=tx1 {
            let lx0 = if tx == tx0 { x0 % TILE_SIZE } else { 0 };
            let lx1 = if tx == tx1 { x1 % TILE_SIZE } else { 7 };
            let box_mask = u64::from(TILE_X_MASK[lx0][lx1]).wrapping_mul(y_rep);
            let tile_idx = tile_row.saturating_add(tx);
            if (active_mask[tile_idx] & box_mask) != 0 {
                return true;
            }
        }
    }
    false
}

type DepthSlot = (f32, u64);

#[derive(Clone, Copy, Debug)]
struct ClipVertex {
    position: Vec3,
    color: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
struct ProjectedVertex {
    screen: [f32; 2],
    depth: f32,
    color: [f32; 4],
}

#[inline]
fn project_clip_vertex(view: &View, vertex: ClipVertex) -> ProjectedVertex {
    let projected = view.project_view_position(vertex.position);
    ProjectedVertex {
        screen: [projected.x, projected.y],
        depth: projected.depth,
        color: vertex.color,
    }
}

#[inline]
fn mesh_vertices(mesh: &TriangleMesh, face: [u32; 3]) -> Option<[ClipVertex; 3]> {
    let mut vertices = [ClipVertex {
        position: [0.0; 3],
        color: [1.0; 4],
    }; 3];
    for (index, &vertex_index) in face.iter().enumerate() {
        let idx = usize::try_from(vertex_index).ok()?;
        let vertex = mesh.vertices.get(idx)?;
        if !math::is_finite3(vertex.position) {
            return None;
        }
        vertices[index] = ClipVertex {
            position: vertex.position,
            color: vertex.color,
        };
    }
    Some(vertices)
}

/// Stack-allocated Sutherland-Hodgman near-plane clip (max 4 output vertices).
#[inline]
fn clip_near(vertices: &[ClipVertex; 3], near: f32) -> ([ClipVertex; 4], usize) {
    debug_assert!(near > 0.0);
    let mut output = [ClipVertex {
        position: [0.0; 3],
        color: [0.0; 4],
    }; 4];
    let mut count = 0_usize;
    for index in 0..3 {
        let current = vertices[index];
        let next = vertices[index.wrapping_add(1) % 3];
        let is_current_inside = current.position[2] >= near;
        let is_next_inside = next.position[2] >= near;
        if is_current_inside && count < 4 {
            output[count] = current;
            count = count.wrapping_add(1);
        }
        if is_current_inside != is_next_inside {
            let denominator = next.position[2] - current.position[2];
            if denominator.abs() > f32::EPSILON && count < 4 {
                let t = ((near - current.position[2]) / denominator).clamp(0.0, 1.0);
                output[count] = ClipVertex {
                    position: [
                        current.position[0] + (next.position[0] - current.position[0]) * t,
                        current.position[1] + (next.position[1] - current.position[1]) * t,
                        current.position[2] + (next.position[2] - current.position[2]) * t,
                    ],
                    color: [
                        current.color[0] + (next.color[0] - current.color[0]) * t,
                        current.color[1] + (next.color[1] - current.color[1]) * t,
                        current.color[2] + (next.color[2] - current.color[2]) * t,
                        current.color[3] + (next.color[3] - current.color[3]) * t,
                    ],
                };
                count = count.wrapping_add(1);
            }
        }
    }
    debug_assert!(count <= 4);
    (output, count)
}

/// Content hash used to resolve exact depth ties independently of submission
/// order. Two triangles at exactly equal depth pick the lower hash.
fn triangle_key(projected: &[ProjectedVertex; 3]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for vertex in projected {
        for value in vertex
            .screen
            .iter()
            .chain(std::iter::once(&vertex.depth))
            .chain(vertex.color.iter())
        {
            hash ^= u64::from(value.to_bits());
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

#[inline]
fn edge(a: [f32; 2], b: [f32; 2], point: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}

#[inline]
fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt()
}

/// The Triangle Splatting coverage window for one projected triangle.
///
/// `coverage_at` is 1 at the incenter, 0 on the edges and outside, and follows
/// `(phi / phi_incenter)^sigma` inside. The ratio is scale invariant, so one
/// sigma works at every depth once the vertices are projected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftTriangleWindow {
    points: [[f32; 2]; 3],
    /// Precomputed lengths of edges `(0->1, 1->2, 2->0)` so `coverage_at`
    /// avoids 3 `sqrt` calls per pixel while keeping bit-identical division.
    edge_lengths: [f32; 3],
    phi_incenter: f32,
    sigma: f32,
}

impl SoftTriangleWindow {
    /// Builds the window for projected counter-clockwise or clockwise points.
    ///
    /// Returns `None` for a non-finite sigma, a zero-area triangle, or a
    /// triangle whose incenter cannot be resolved.
    #[must_use]
    pub fn new(mut points: [[f32; 2]; 3], sigma: f32) -> Option<Self> {
        if !sigma.is_finite() {
            return None;
        }
        let area = edge(points[0], points[1], points[2]);
        if !area.is_finite() || area.abs() < 1.0e-6 {
            return None;
        }
        if area < 0.0 {
            points.swap(1, 2);
        }
        let edge_01 = distance(points[0], points[1]);
        let edge_12 = distance(points[1], points[2]);
        let edge_20 = distance(points[2], points[0]);
        let edge_lengths = [edge_01, edge_12, edge_20];
        if edge_lengths
            .iter()
            .any(|&len| !len.is_finite() || len <= f32::EPSILON)
        {
            return None;
        }
        let lengths = [edge_12, edge_20, edge_01];
        let perimeter = lengths[0] + lengths[1] + lengths[2];
        if !perimeter.is_finite() || perimeter <= 1.0e-6 {
            return None;
        }
        let incenter = [
            (points[0][0] * lengths[0] + points[1][0] * lengths[1] + points[2][0] * lengths[2])
                / perimeter,
            (points[0][1] * lengths[0] + points[1][1] * lengths[1] + points[2][1] * lengths[2])
                / perimeter,
        ];
        let phi_incenter = phi_with_lengths(points, edge_lengths, incenter);
        if !phi_incenter.is_finite() || phi_incenter >= -1.0e-6 {
            return None;
        }
        debug_assert!(perimeter > 1.0e-6);
        debug_assert!(phi_incenter < -1.0e-6);
        Some(Self {
            points,
            edge_lengths,
            phi_incenter,
            sigma: sigma.clamp(0.0, 64.0),
        })
    }

    /// The projected points in the window's canonical winding.
    #[must_use]
    pub const fn points(&self) -> [[f32; 2]; 3] {
        self.points
    }

    /// The 2D incenter, where coverage is exactly one.
    #[must_use]
    pub fn incenter(&self) -> [f32; 2] {
        let lengths = [
            self.edge_lengths[1],
            self.edge_lengths[2],
            self.edge_lengths[0],
        ];
        let perimeter = lengths[0] + lengths[1] + lengths[2];
        [
            (self.points[0][0] * lengths[0]
                + self.points[1][0] * lengths[1]
                + self.points[2][0] * lengths[2])
                / perimeter,
            (self.points[0][1] * lengths[0]
                + self.points[1][1] * lengths[1]
                + self.points[2][1] * lengths[2])
                / perimeter,
        ]
    }

    /// Coverage in `[0, 1]`; zero on the edges and outside the triangle.
    #[inline]
    #[must_use]
    pub fn coverage_at(&self, point: [f32; 2]) -> f32 {
        let signed_distance = phi_with_lengths(self.points, self.edge_lengths, point);
        if signed_distance.is_nan() || signed_distance >= 0.0 {
            return 0.0;
        }
        if self.sigma <= 0.0 {
            return 1.0;
        }
        (signed_distance / self.phi_incenter)
            .clamp(0.0, 1.0)
            .powf(self.sigma)
    }
}

/// Triangle Splatting signed distance: negative inside, maximum over the
/// three edge-line distances.
#[inline]
fn phi_with_lengths(points: [[f32; 2]; 3], edge_lengths: [f32; 3], point: [f32; 2]) -> f32 {
    let d0 = -edge(points[0], points[1], point) / edge_lengths[0];
    let d1 = -edge(points[1], points[2], point) / edge_lengths[1];
    let d2 = -edge(points[2], points[0], point) / edge_lengths[2];
    f32::NEG_INFINITY.max(d0).max(d1).max(d2)
}

/// Adds the higher-order SH term for a camera-to-primitive direction.
#[inline]
fn shaded_colour(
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
