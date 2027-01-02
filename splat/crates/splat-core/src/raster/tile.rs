//! 8x8 active-pixel tile bitmask and screen-space bounds helpers.

use super::Viewport;

/// Threshold below which a pixel is considered opaque and skipped.
pub(super) const OPAQUE_TRANSMITTANCE: f32 = 1.0e-6;
/// Tile side length in pixels (8x8 = 64 pixels = one `u64` active bitmask).
pub(super) const TILE_SIZE: usize = 8;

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

/// Inclusive pixel-space bounding box clipped to the viewport.
#[derive(Clone, Copy, Debug)]
pub(super) struct PixelBounds {
    pub(super) x0: usize,
    pub(super) x1: usize,
    pub(super) y0: usize,
    pub(super) y1: usize,
}

/// Read-only view into an 8x8 tile active-pixel bitmask or horizontal tile band.
#[derive(Clone, Copy)]
pub(super) struct TileMaskView<'a> {
    pub(super) active_mask: &'a [u64],
    pub(super) tiles_x: usize,
    pub(super) ty_offset: usize,
}

/// Mutable horizontal tile band slices owned by one raster worker thread.
pub(super) struct BandTarget<'a> {
    pub(super) color: &'a mut [[f32; 3]],
    pub(super) transmittance: &'a mut [f32],
    pub(super) active_mask: &'a mut [u64],
    pub(super) width: usize,
    pub(super) tiles_x: usize,
    pub(super) y_start: usize,
    pub(super) ty_start: usize,
}

/// Allocates the initial 8x8 tile active bitmask with every in-viewport pixel set.
pub(super) fn init_active_mask(
    width: usize,
    height: usize,
    tiles_x: usize,
    tiles_y: usize,
) -> Vec<u64> {
    debug_assert!(tiles_x >= width.div_ceil(TILE_SIZE));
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
    active_mask
}

/// Number of set bits in a 64-bit tile mask, converted losslessly without casts.
#[inline]
pub(super) fn active_bits(mask: u64) -> usize {
    let count = mask.count_ones();
    debug_assert!(count <= 64);
    let [lo, _, _, _] = count.to_le_bytes();
    usize::from(lo)
}

/// Clamps a floating-point screen bounding box to inclusive viewport pixel indices.
#[inline]
pub(super) fn clamp_screen_bounds(
    min_x_f: f32,
    max_x_f: f32,
    min_y_f: f32,
    max_y_f: f32,
    viewport: Viewport,
) -> Option<PixelBounds> {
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
    Some(PixelBounds { x0, x1, y0, y1 })
}

/// Tests whether `bounds` overlaps any non-opaque pixel in the full-frame tile mask.
#[inline]
pub(super) fn bbox_touches_active(
    active_mask: &[u64],
    tiles_x: usize,
    bounds: PixelBounds,
) -> bool {
    bbox_touches_active_band(
        TileMaskView {
            active_mask,
            tiles_x,
            ty_offset: 0,
        },
        bounds,
    )
}

/// Tests whether `bounds` overlaps any non-opaque pixel in a tile band mask.
#[inline]
pub(super) fn bbox_touches_active_band(mask: TileMaskView<'_>, bounds: PixelBounds) -> bool {
    debug_assert!(bounds.x0 <= bounds.x1 && bounds.y0 <= bounds.y1);
    debug_assert!(mask.tiles_x > 0);
    let tx0 = bounds.x0 / TILE_SIZE;
    let tx1 = bounds.x1 / TILE_SIZE;
    let ty0 = bounds.y0 / TILE_SIZE;
    let ty1 = bounds.y1 / TILE_SIZE;
    for ty in ty0..=ty1 {
        let ly0 = if ty == ty0 { bounds.y0 % TILE_SIZE } else { 0 };
        let ly1 = if ty == ty1 { bounds.y1 % TILE_SIZE } else { 7 };
        let y_rep = TILE_Y_REPEAT[ly0][ly1];
        let tile_row = ty
            .saturating_sub(mask.ty_offset)
            .saturating_mul(mask.tiles_x);
        for tx in tx0..=tx1 {
            let lx0 = if tx == tx0 { bounds.x0 % TILE_SIZE } else { 0 };
            let lx1 = if tx == tx1 { bounds.x1 % TILE_SIZE } else { 7 };
            let box_mask = u64::from(TILE_X_MASK[lx0][lx1]).wrapping_mul(y_rep);
            let tile_idx = tile_row.saturating_add(tx);
            if (mask.active_mask[tile_idx] & box_mask) != 0 {
                return true;
            }
        }
    }
    false
}

/// 2D signed edge function `(b - a) x (point - a)`.
#[inline]
pub(super) fn edge(a: [f32; 2], b: [f32; 2], point: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}
