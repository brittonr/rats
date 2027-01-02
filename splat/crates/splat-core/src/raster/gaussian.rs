//! EWA Gaussian projection and front-to-back tile-band rasterizer.

use crate::camera::View;
use crate::math;
use crate::primitive::GaussianCloud;
use crate::sort::worker_thread_count;

use super::tile::{
    BandTarget, OPAQUE_TRANSMITTANCE, PixelBounds, TILE_SIZE, TileMaskView, active_bits,
    bbox_touches_active, bbox_touches_active_band, clamp_screen_bounds,
};
use super::{Frame, ProjectionContext, RenderOptions, shaded_colour};

/// Minimum Gaussians before enabling parallel slab projection & band raster.
const PARALLEL_GAUSSIAN_THRESHOLD: usize = 4_096;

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

impl Frame {
    pub(super) fn draw_gaussian_cloud(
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
            self.draw_gaussian_cloud_serial(view, cloud, order, options);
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
            let ctx = ProjectionContext {
                view,
                viewport: self.viewport,
                active_mask: &self.active_mask,
                tiles_x: self.tiles_x,
                min_alpha: options.min_alpha,
                max_sh_degree: options.max_sh_degree,
            };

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
                                    if let Some(pg) =
                                        project_gaussian_from_cloud(&ctx, cloud, index)
                                    {
                                        local.push(pg);
                                    }
                                }
                            }
                            None => {
                                for idx in start..stop {
                                    if let Ok(index) = u32::try_from(idx)
                                        && let Some(pg) =
                                            project_gaussian_from_cloud(&ctx, cloud, index)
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

            self.blend_gaussian_survivors(&survivor_chunks, options.min_alpha, threads);
            cursor = end;
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }

    fn draw_gaussian_cloud_serial(
        &mut self,
        view: &View,
        cloud: &GaussianCloud,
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
                    if let Some(pg) = project_gaussian_from_cloud(&ctx, cloud, index) {
                        self.blend_projected_gaussian(&pg, options.min_alpha);
                    }
                }
            }
            None => {
                for idx in 0..cloud.len() {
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
                    if let Ok(index) = u32::try_from(idx)
                        && let Some(pg) = project_gaussian_from_cloud(&ctx, cloud, index)
                    {
                        self.blend_projected_gaussian(&pg, options.min_alpha);
                    }
                }
            }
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
                        for pg in chunk {
                            let pg_y0 = usize::from(pg.y0);
                            let pg_y1 = usize::from(pg.y1);
                            if pg_y1 < y_start || pg_y0 > y_end_incl {
                                continue;
                            }
                            let bounds = PixelBounds {
                                x0: usize::from(pg.x0),
                                x1: usize::from(pg.x1),
                                y0: pg_y0.max(y_start),
                                y1: pg_y1.min(y_end_incl),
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
                                blend_gaussian_into_band(&mut band, pg, bounds, min_alpha);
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
        let bounds = PixelBounds {
            x0: usize::from(pg.x0),
            x1: usize::from(pg.x1),
            y0: usize::from(pg.y0),
            y1: usize::from(pg.y1),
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
        let newly_opaque = blend_gaussian_into_band(&mut band, pg, bounds, min_alpha);
        self.opaque_pixels = self.opaque_pixels.saturating_add(newly_opaque);
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }
}

#[inline]
fn project_gaussian_from_cloud(
    ctx: &ProjectionContext<'_>,
    cloud: &GaussianCloud,
    index: u32,
) -> Option<ProjectedGaussian> {
    debug_assert!(ctx.viewport.width > 0 && ctx.viewport.height > 0);
    debug_assert!(ctx.tiles_x > 0);
    let idx = usize::try_from(index).ok()?;
    let position = *cloud.positions().get(idx)?;
    let scale = *cloud.scales().get(idx)?;
    let rotation = *cloud.rotations().get(idx)?;
    let raw_opacity = *cloud.opacities().get(idx)?;
    let base_color = *cloud.colors().get(idx)?;
    if !math::is_finite3(position)
        || !math::is_finite3(scale)
        || !raw_opacity.is_finite()
        || !math::is_finite3(base_color)
    {
        return None;
    }
    let opacity = raw_opacity.clamp(0.0, 1.0);
    if opacity < ctx.min_alpha {
        return None;
    }
    let view_position = ctx.view.view_position(position);
    let depth = view_position[2];
    if !depth.is_finite() || depth <= ctx.view.near {
        return None;
    }
    let projected = ctx.view.project_view_position(view_position);
    if !projected.x.is_finite() || !projected.y.is_finite() {
        return None;
    }

    // Exact spectral upper bound on the EWA 3-sigma radius:
    // max_eig(J * (V * R * diag(s^2) * R^T * V^T) * J^T + 0.3 I)
    // <= (max_s * focal / depth)^2 * (1 + u^2 + v^2) + 0.3.
    let max_s = scale[0].abs().max(scale[1].abs()).max(scale[2].abs());
    let inv_d = 1.0 / depth;
    let f_d = ctx.view.focal * inv_d;
    let u = view_position[0] * inv_d;
    let v = view_position[1] * inv_d;
    let sf = max_s * f_d;
    let lambda_upper = sf * sf * (1.0 + u * u + v * v) + 0.3;
    let r_upper = (3.0 * lambda_upper.sqrt() * 1.001 + 2.0).ceil();
    if r_upper.is_finite() {
        let upper_bounds = clamp_screen_bounds(
            projected.x - r_upper,
            projected.x + r_upper,
            projected.y - r_upper,
            projected.y + r_upper,
            ctx.viewport,
        )?;
        if !bbox_touches_active(ctx.active_mask, ctx.tiles_x, upper_bounds) {
            return None;
        }
    }

    let footprint =
        ctx.view
            .gaussian_footprint_from_projected(view_position, projected, scale, rotation)?;
    let radius = footprint.radius.ceil();
    let bounds = clamp_screen_bounds(
        footprint.center[0] - radius,
        footprint.center[0] + radius,
        footprint.center[1] - radius,
        footprint.center[1] + radius,
        ctx.viewport,
    )?;
    if !bbox_touches_active(ctx.active_mask, ctx.tiles_x, bounds) {
        return None;
    }
    let higher_sh = if ctx.max_sh_degree > 0 && cloud.has_higher_sh() {
        cloud.higher_sh_for(index)
    } else {
        None
    };
    let color = shaded_colour(
        base_color,
        higher_sh,
        position,
        ctx.view.position,
        ctx.max_sh_degree,
    );
    debug_assert!(bounds.x0 <= bounds.x1 && bounds.y0 <= bounds.y1);
    Some(ProjectedGaussian {
        x0: u16::try_from(bounds.x0).ok()?,
        x1: u16::try_from(bounds.x1).ok()?,
        y0: u16::try_from(bounds.y0).ok()?,
        y1: u16::try_from(bounds.y1).ok()?,
        center: footprint.center,
        conic: footprint.conic,
        opacity,
        color,
    })
}

#[inline]
fn blend_gaussian_into_band(
    band: &mut BandTarget<'_>,
    pg: &ProjectedGaussian,
    bounds: PixelBounds,
    min_alpha: f32,
) -> usize {
    debug_assert!(bounds.y0 >= band.y_start && bounds.y0 <= bounds.y1);
    debug_assert!(bounds.x0 <= bounds.x1 && bounds.x1 < band.width);
    let cx = pg.center[0];
    let cy = pg.center[1];
    let a = pg.conic[0];
    let b2 = 2.0 * pg.conic[1];
    let c = pg.conic[2];
    let opacity = pg.opacity;
    let col = pg.color;
    let mut newly_opaque = 0_usize;

    for y in bounds.y0..=bounds.y1 {
        let local_y = y.saturating_sub(band.y_start);
        let row_base = local_y.saturating_mul(band.width);
        let ty_local = (y / TILE_SIZE).saturating_sub(band.ty_start);
        let tile_row = ty_local.saturating_mul(band.tiles_x);
        let ly_shift = (y % TILE_SIZE).saturating_mul(TILE_SIZE);
        let dy = (y as f32 + 0.5) - cy;
        let c_dy2 = c * dy * dy;
        let b2_dy = b2 * dy;
        for x in bounds.x0..=bounds.x1 {
            let index = row_base.saturating_add(x);
            let trans = band.transmittance[index];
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
