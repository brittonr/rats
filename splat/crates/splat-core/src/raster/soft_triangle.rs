//! Triangle Splatting window function and soft-triangle tile-band rasterizer.

use crate::camera::View;
use crate::math;
use crate::primitive::SoftTriangle;
use crate::sort::worker_thread_count;

use super::tile::{
    BandTarget, OPAQUE_TRANSMITTANCE, PixelBounds, TILE_SIZE, TileMaskView, active_bits,
    bbox_touches_active, bbox_touches_active_band, clamp_screen_bounds, edge,
};
use super::{Frame, ProjectionContext, RenderOptions, shaded_colour};

/// Minimum soft triangles before enabling parallel slab projection & band raster.
const PARALLEL_SOFT_THRESHOLD: usize = 2_048;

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

impl Frame {
    pub(super) fn draw_soft_triangle_slice(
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
            self.draw_soft_triangle_serial(view, items, order, options);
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
            let ctx = ProjectionContext {
                view,
                viewport: self.viewport,
                active_mask: &self.active_mask,
                tiles_x: self.tiles_x,
                min_alpha: options.min_alpha,
                max_sh_degree: options.max_sh_degree,
            };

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
                                        && let Some(pt) = project_soft_triangle(&ctx, triangle)
                                    {
                                        local.push(pt);
                                    }
                                }
                            }
                            None => {
                                for triangle in &items[start..stop] {
                                    if let Some(pt) = project_soft_triangle(&ctx, triangle) {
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

            self.blend_soft_triangle_survivors(&survivor_chunks, options.min_alpha, threads);
            cursor = end;
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_soft_triangle_serial(
        &mut self,
        view: &View,
        items: &[SoftTriangle],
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
                    let ctx = ProjectionContext {
                        view,
                        viewport: self.viewport,
                        active_mask: &self.active_mask,
                        tiles_x: self.tiles_x,
                        min_alpha: options.min_alpha,
                        max_sh_degree: options.max_sh_degree,
                    };
                    if let Ok(idx) = usize::try_from(index)
                        && let Some(triangle) = items.get(idx)
                        && let Some(pt) = project_soft_triangle(&ctx, triangle)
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
                    let ctx = ProjectionContext {
                        view,
                        viewport: self.viewport,
                        active_mask: &self.active_mask,
                        tiles_x: self.tiles_x,
                        min_alpha: options.min_alpha,
                        max_sh_degree: options.max_sh_degree,
                    };
                    if let Some(pt) = project_soft_triangle(&ctx, triangle) {
                        self.blend_projected_soft_triangle(&pt, options.min_alpha);
                    }
                }
            }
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
                    let mut band = BandTarget {
                        color: c_band,
                        transmittance: t_band,
                        active_mask: m_band,
                        width,
                        tiles_x,
                        y_start,
                        ty_start,
                    };
                    let mut band_opaque_delta = 0_usize;
                    let mut active_remaining: usize =
                        band.active_mask.iter().map(|&m| active_bits(m)).sum();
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
                            let bounds = PixelBounds {
                                x0: usize::from(pt.x0),
                                x1: usize::from(pt.x1),
                                y0: pt_y0.max(y_start),
                                y1: pt_y1.min(y_end_incl),
                            };
                            let mask = TileMaskView {
                                active_mask: band.active_mask,
                                tiles_x,
                                ty_offset: ty_start,
                            };
                            if !bbox_touches_active_band(mask, bounds) {
                                continue;
                            }
                            let newly_opaque =
                                blend_soft_triangle_into_band(&mut band, pt, bounds, min_alpha);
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
        let bounds = PixelBounds {
            x0: usize::from(pt.x0),
            x1: usize::from(pt.x1),
            y0: usize::from(pt.y0),
            y1: usize::from(pt.y1),
        };
        debug_assert!(bounds.x0 <= bounds.x1 && bounds.x1 < self.width);
        let mut band = BandTarget {
            color: &mut self.color,
            transmittance: &mut self.transmittance,
            active_mask: &mut self.active_mask,
            width: self.width,
            tiles_x: self.tiles_x,
            y_start: 0,
            ty_start: 0,
        };
        let newly_opaque = blend_soft_triangle_into_band(&mut band, pt, bounds, min_alpha);
        self.opaque_pixels = self.opaque_pixels.saturating_add(newly_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }
}

fn project_soft_triangle(
    ctx: &ProjectionContext<'_>,
    triangle: &SoftTriangle,
) -> Option<ProjectedSoftTriangle> {
    debug_assert!(ctx.viewport.width > 0 && ctx.viewport.height > 0);
    if !triangle.opacity.is_finite()
        || !triangle.sigma.is_finite()
        || !math::is_finite3(triangle.color)
    {
        return None;
    }
    let opacity = triangle.opacity.clamp(0.0, 1.0);
    if opacity < ctx.min_alpha {
        return None;
    }
    let mut points = [[0.0_f32; 2]; 3];
    for (index, vertex) in triangle.vertices.iter().enumerate() {
        if !math::is_finite3(*vertex) {
            return None;
        }
        let view_position = ctx.view.view_position(*vertex);
        if !view_position[2].is_finite() || view_position[2] <= ctx.view.near {
            return None;
        }
        let projected = ctx.view.project_view_position(view_position);
        if !projected.x.is_finite() || !projected.y.is_finite() {
            return None;
        }
        points[index] = [projected.x, projected.y];
    }
    let min_x_f = points[0][0].min(points[1][0]).min(points[2][0]);
    let max_x_f = points[0][0].max(points[1][0]).max(points[2][0]);
    let min_y_f = points[0][1].min(points[1][1]).min(points[2][1]);
    let max_y_f = points[0][1].max(points[1][1]).max(points[2][1]);
    let bounds = clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, ctx.viewport)?;
    if !bbox_touches_active(ctx.active_mask, ctx.tiles_x, bounds) {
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
        ctx.view.position,
        ctx.max_sh_degree,
    );
    debug_assert!(bounds.x0 <= bounds.x1 && bounds.y0 <= bounds.y1);
    Some(ProjectedSoftTriangle {
        x0: u16::try_from(bounds.x0).ok()?,
        x1: u16::try_from(bounds.x1).ok()?,
        y0: u16::try_from(bounds.y0).ok()?,
        y1: u16::try_from(bounds.y1).ok()?,
        window,
        opacity,
        color,
    })
}

#[inline]
fn blend_soft_triangle_into_band(
    band: &mut BandTarget<'_>,
    pt: &ProjectedSoftTriangle,
    bounds: PixelBounds,
    min_alpha: f32,
) -> usize {
    debug_assert!(bounds.y0 >= band.y_start && bounds.y0 <= bounds.y1);
    debug_assert!(bounds.x0 <= bounds.x1 && bounds.x1 < band.width);
    let opacity = pt.opacity;
    let col = pt.color;
    let mut newly_opaque = 0_usize;
    for y in bounds.y0..=bounds.y1 {
        let local_y = y.saturating_sub(band.y_start);
        let row_base = local_y.saturating_mul(band.width);
        let ty_local = (y / TILE_SIZE).saturating_sub(band.ty_start);
        let tile_row = ty_local.saturating_mul(band.tiles_x);
        let ly_shift = (y % TILE_SIZE).saturating_mul(TILE_SIZE);
        let py = y as f32 + 0.5;
        for x in bounds.x0..=bounds.x1 {
            let index = row_base.saturating_add(x);
            let trans = band.transmittance[index];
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
            band.color[index][0] += weight * col[0];
            band.color[index][1] += weight * col[1];
            band.color[index][2] += weight * col[2];
            let next_t = trans * (1.0 - alpha);
            band.transmittance[index] = next_t;
            if next_t <= OPAQUE_TRANSMITTANCE {
                let tile_idx = tile_row.saturating_add(x / TILE_SIZE);
                let bit = 1_u64 << ly_shift.saturating_add(x % TILE_SIZE);
                if (band.active_mask[tile_idx] & bit) != 0 {
                    band.active_mask[tile_idx] &= !bit;
                    newly_opaque = newly_opaque.saturating_add(1);
                }
            }
        }
    }
    newly_opaque
}

#[inline]
fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt()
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
