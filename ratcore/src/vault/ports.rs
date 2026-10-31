//! Effect-specific, deterministic raster ports for the Arlan Vault batch.
//!
//! These are the reusable parts of the reference implementations: path
//! stamping, tile deformation, reveal fronts, sampled projections, and small
//! cellular fields. They return bounded cells instead of allocating a Canvas
//! or issuing renderer commands. Browser and terminal adapters consume the
//! same cells and retain ownership of resources and scheduling.

#![allow(missing_docs)]

use super::{RasterConfig, RasterEffect, RasterError};

const MAX_COORDINATE: i32 = 1_000_000;
const MAX_GRID: u32 = 1_000_000;

/// One canonical raster output cell. `value` is an effect-specific palette or
/// intensity value; adapters choose its glyph/color representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterCell {
    /// Logical x coordinate.
    pub x: i32,
    /// Logical y coordinate.
    pub y: i32,
    /// Logical cell size.
    pub size: u16,
    /// Palette index or intensity in 0..=1000.
    pub value: u16,
    /// Opacity in 0..=1000.
    pub alpha: u16,
}

/// Canonical output of one effect-specific raster step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterFrame {
    /// Effect that produced this frame.
    pub effect: RasterEffect,
    /// Accepted progress in 0..=1000.
    pub progress_per_mille: u16,
    /// Deterministic effect cells.
    pub cells: Vec<RasterCell>,
    /// Whether the effect has reached its static completion state.
    pub complete: bool,
}

/// Point in a caller-normalized brush path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrushPathPoint {
    /// Logical x coordinate.
    pub x: i32,
    /// Logical y coordinate.
    pub y: i32,
    /// Path progress in 0..=1000.
    pub progress_per_mille: u16,
    /// Local speed in 0..=1000.
    pub speed_per_mille: u16,
}

/// Closed subset of the reference pixel-brush controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrushSpec {
    /// Base stamp size.
    pub size: u16,
    /// Stamp spacing as a fraction of size.
    pub spacing_per_mille: u16,
    /// Perpendicular jitter as a fraction of size.
    pub jitter_per_mille: u16,
    /// Radial scatter as a fraction of size.
    pub scatter_per_mille: u16,
    /// Speed-dependent size reduction.
    pub speed_size_per_mille: u16,
    /// Path-following rotation amount.
    pub follow_per_mille: u16,
    /// Hue drift in palette units.
    pub hue_drift: u16,
}

/// One supplied sample for a decaying badge trail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrailSample {
    /// Logical x coordinate.
    pub x: i32,
    /// Logical y coordinate.
    pub y: i32,
    /// Sample timestamp in milliseconds.
    pub born_millis: u32,
}

/// One supplied embroidery patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbroideryPatch {
    /// Patch origin.
    pub x: i32,
    /// Patch origin.
    pub y: i32,
    /// Patch scale in per mille.
    pub scale_per_mille: u16,
    /// Patch angle in per mille turns.
    pub angle_per_mille: u16,
    /// Stable patch seed.
    pub seed: u64,
}

/// One finite image sample supplied by a renderer/application boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSample {
    /// Horizontal position in -1000..=1000.
    pub x_per_mille: i16,
    /// Vertical position in -1000..=1000.
    pub y_per_mille: i16,
    /// Source depth in 0..=1000.
    pub depth_per_mille: u16,
    /// Luma or alpha in 0..=1000.
    pub value_per_mille: u16,
}

/// A field consumed by reveal, ASCII, and pixel-scan ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterField {
    /// Field width.
    pub width: u16,
    /// Field height.
    pub height: u16,
    /// Row-major intensity values in 0..=1000.
    pub values: Vec<u16>,
}

/// A mode used by the reference pixel-scan shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanMode {
    /// Horizontal scan.
    Horizontal,
    /// Vertical scan.
    Vertical,
    /// Radial scan.
    Radial,
    /// Diagonal scan.
    Diagonal,
}

/// All defining raster behaviors. Each variant owns its effect-specific input
/// vocabulary; there is deliberately no generic scene or pixel-buffer input.
#[derive(Debug, Clone, PartialEq)]
pub enum RasterPortRequest {
    /// Pixel brush path stamping.
    PixelBrushes {
        path: Vec<BrushPathPoint>,
        brush: BrushSpec,
        progress_per_mille: u16,
        seed: u64,
    },
    /// Datamosh's seeded palette strip and springing tile bands.
    Datamosh {
        columns: u16,
        rows: u16,
        elapsed_millis: u32,
        seed: u64,
    },
    /// Dot-cut's delayed mask morph.
    DotCut {
        field: RasterField,
        from: Vec<u16>,
        progress_per_mille: u16,
        seed: u64,
    },
    /// Embroidery patch/stitch placement over supplied patch facts.
    FolderEmbroidery {
        patches: Vec<EmbroideryPatch>,
        progress_per_mille: u16,
    },
    /// Age-based badge samples.
    BadgeTrail {
        samples: Vec<TrailSample>,
        now_millis: u32,
        life_millis: u32,
    },
    /// Text reveal threshold over a measured mask.
    TextReveal {
        field: RasterField,
        progress_per_mille: u16,
        seed: u64,
    },
    /// LEGO reveal uses a mask and a pointer trail supplied by the adapter.
    LegoReveal {
        field: RasterField,
        pointer_x_per_mille: u16,
        pointer_y_per_mille: u16,
        active_per_mille: u16,
        progress_per_mille: u16,
    },
    /// Seeded sticker placements.
    WordStickers {
        count: u16,
        width: u16,
        height: u16,
        seed: u64,
    },
    /// Seeded tile field.
    DesignTiles {
        columns: u16,
        rows: u16,
        elapsed_millis: u32,
        seed: u64,
    },
    /// Depth-projected sphere samples.
    ImageSphere {
        samples: Vec<ImageSample>,
        progress_per_mille: u16,
    },
    /// Polar/orbit-projected galaxy samples.
    ImageGalaxy {
        samples: Vec<ImageSample>,
        elapsed_millis: u32,
        seed: u64,
    },
    /// Glyph-density selection.
    ArtefaktAscii {
        field: RasterField,
        threshold_per_mille: u16,
    },
    /// Pixelize density quantization.
    JackandaiPixelize { field: RasterField, block: u16 },
    /// Directional pixel scan.
    PixelScan {
        field: RasterField,
        mode: ScanMode,
        progress_per_mille: u16,
        seed: u64,
    },
    /// Small deterministic fire cellular field.
    MinecraftFire {
        width: u16,
        height: u16,
        values: Vec<u16>,
        elapsed_millis: u32,
        seed: u64,
    },
    /// Tile-field wave/light projection.
    HumandeltaTilefield {
        columns: u16,
        rows: u16,
        elapsed_millis: u32,
        pointer_x_per_mille: u16,
        pointer_y_per_mille: u16,
    },
    /// Kinetic typography tile displacement.
    KineticTypography {
        field: RasterField,
        elapsed_millis: u32,
        seed: u64,
    },
    /// Seeded ransom-note cutout choices and transforms.
    RansomNote {
        choices: Vec<u16>,
        width: u16,
        height: u16,
        seed: u64,
    },
}

/// Projects one defining effect behavior into bounded canonical cells.
pub fn project(
    request: &RasterPortRequest,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    if request_elapsed_millis(request).is_some_and(|elapsed| elapsed > 60_000) {
        return Err(RasterError::ElapsedOutOfRange);
    }
    match request {
        RasterPortRequest::PixelBrushes {
            path,
            brush,
            progress_per_mille,
            seed,
        } => pixel_brushes(path, *brush, *progress_per_mille, *seed, config),
        RasterPortRequest::Datamosh {
            columns,
            rows,
            elapsed_millis,
            seed,
        } => datamosh(*columns, *rows, *elapsed_millis, *seed, config),
        RasterPortRequest::DotCut {
            field,
            from,
            progress_per_mille,
            seed,
        } => dot_cut(field, from, *progress_per_mille, *seed, config),
        RasterPortRequest::FolderEmbroidery {
            patches,
            progress_per_mille,
        } => folder_embroidery(patches, *progress_per_mille, config),
        RasterPortRequest::BadgeTrail {
            samples,
            now_millis,
            life_millis,
        } => badge_trail(samples, *now_millis, *life_millis, config),
        RasterPortRequest::TextReveal {
            field,
            progress_per_mille,
            seed,
        } => reveal(
            RasterEffect::TextReveal,
            field,
            *progress_per_mille,
            *seed,
            config,
        ),
        RasterPortRequest::LegoReveal {
            field,
            pointer_x_per_mille,
            pointer_y_per_mille,
            active_per_mille,
            progress_per_mille,
        } => lego_reveal(
            field,
            *pointer_x_per_mille,
            *pointer_y_per_mille,
            *active_per_mille,
            *progress_per_mille,
            config,
        ),
        RasterPortRequest::WordStickers {
            count,
            width,
            height,
            seed,
        } => word_stickers(*count, *width, *height, *seed, config),
        RasterPortRequest::DesignTiles {
            columns,
            rows,
            elapsed_millis,
            seed,
        } => design_tiles(*columns, *rows, *elapsed_millis, *seed, config),
        RasterPortRequest::ImageSphere {
            samples,
            progress_per_mille,
        } => image_sphere(samples, *progress_per_mille, config),
        RasterPortRequest::ImageGalaxy {
            samples,
            elapsed_millis,
            seed,
        } => image_galaxy(samples, *elapsed_millis, *seed, config),
        RasterPortRequest::ArtefaktAscii {
            field,
            threshold_per_mille,
        } => artefakt_ascii(field, *threshold_per_mille, config),
        RasterPortRequest::JackandaiPixelize { field, block } => {
            jackandai_pixelize(field, *block, config)
        }
        RasterPortRequest::PixelScan {
            field,
            mode,
            progress_per_mille,
            seed,
        } => pixel_scan(field, *mode, *progress_per_mille, *seed, config),
        RasterPortRequest::MinecraftFire {
            width,
            height,
            values,
            elapsed_millis,
            seed,
        } => minecraft_fire(*width, *height, values, *elapsed_millis, *seed, config),
        RasterPortRequest::HumandeltaTilefield {
            columns,
            rows,
            elapsed_millis,
            pointer_x_per_mille,
            pointer_y_per_mille,
        } => humandelta_tilefield(
            *columns,
            *rows,
            *elapsed_millis,
            *pointer_x_per_mille,
            *pointer_y_per_mille,
            config,
        ),
        RasterPortRequest::KineticTypography {
            field,
            elapsed_millis,
            seed,
        } => kinetic_typography(field, *elapsed_millis, *seed, config),
        RasterPortRequest::RansomNote {
            choices,
            width,
            height,
            seed,
        } => ransom_note(choices, *width, *height, *seed, config),
    }
}

fn request_elapsed_millis(request: &RasterPortRequest) -> Option<u32> {
    match request {
        RasterPortRequest::Datamosh { elapsed_millis, .. }
        | RasterPortRequest::DesignTiles { elapsed_millis, .. }
        | RasterPortRequest::ImageGalaxy { elapsed_millis, .. }
        | RasterPortRequest::MinecraftFire { elapsed_millis, .. }
        | RasterPortRequest::HumandeltaTilefield { elapsed_millis, .. }
        | RasterPortRequest::KineticTypography { elapsed_millis, .. } => Some(*elapsed_millis),
        RasterPortRequest::PixelBrushes { .. }
        | RasterPortRequest::DotCut { .. }
        | RasterPortRequest::FolderEmbroidery { .. }
        | RasterPortRequest::BadgeTrail { .. }
        | RasterPortRequest::TextReveal { .. }
        | RasterPortRequest::LegoReveal { .. }
        | RasterPortRequest::WordStickers { .. }
        | RasterPortRequest::ImageSphere { .. }
        | RasterPortRequest::ArtefaktAscii { .. }
        | RasterPortRequest::JackandaiPixelize { .. }
        | RasterPortRequest::PixelScan { .. }
        | RasterPortRequest::RansomNote { .. } => None,
    }
}

fn frame(effect: RasterEffect, progress: u16) -> RasterFrame {
    RasterFrame {
        effect,
        progress_per_mille: progress.min(1_000),
        cells: Vec::new(),
        complete: progress >= 1_000,
    }
}

fn push(
    frame: &mut RasterFrame,
    cell: RasterCell,
    config: RasterConfig,
) -> Result<(), RasterError> {
    if frame.cells.len() >= config.max_samples() as usize {
        return Err(RasterError::OverCapacity);
    }
    if cell.x.unsigned_abs() > MAX_COORDINATE as u32
        || cell.y.unsigned_abs() > MAX_COORDINATE as u32
    {
        return Err(RasterError::InvalidBounds);
    }
    frame.cells.push(cell);
    Ok(())
}

fn grid_size(width: u16, height: u16) -> Result<usize, RasterError> {
    if width == 0 || height == 0 {
        return Err(RasterError::InvalidBounds);
    }
    let size = u32::from(width)
        .checked_mul(u32::from(height))
        .ok_or(RasterError::InvalidBounds)?;
    if size > MAX_GRID {
        return Err(RasterError::OverCapacity);
    }
    usize::try_from(size).map_err(|_| RasterError::OverCapacity)
}

fn field_size(field: &RasterField) -> Result<usize, RasterError> {
    let size = grid_size(field.width, field.height)?;
    if field.values.len() != size {
        return Err(RasterError::InvalidBounds);
    }
    if field.values.iter().any(|value| *value > 1_000) {
        return Err(RasterError::InvalidBounds);
    }
    Ok(size)
}

fn hash(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn unit(seed: u64, index: u64) -> f64 {
    hash(seed.wrapping_add(index.wrapping_mul(0x9e37_79b9_7f4a_7c15))) as f64 / u64::MAX as f64
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}
fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
fn spring(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let k: f64 = 1.6;
    let norm = 1.0 - (-k).exp();
    let half = |x: f64| (1.0 - (-k * x).exp()) / norm;
    if t < 0.5 {
        0.5 * half(t * 2.0)
    } else {
        1.0 - 0.5 * half((1.0 - t) * 2.0)
    }
}

fn pixel_brushes(
    path: &[BrushPathPoint],
    brush: BrushSpec,
    progress: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    if path.len() < 2
        || brush.size == 0
        || brush.spacing_per_mille == 0
        || brush.spacing_per_mille > 1_000
        || brush.jitter_per_mille > 1_000
        || brush.scatter_per_mille > 1_000
        || brush.speed_size_per_mille > 1_000
        || brush.follow_per_mille > 1_000
    {
        return Err(RasterError::InvalidBounds);
    }
    if path.iter().any(|point| {
        point.progress_per_mille > 1_000
            || point.speed_per_mille > 1_000
            || point.x.unsigned_abs() > MAX_COORDINATE as u32
            || point.y.unsigned_abs() > MAX_COORDINATE as u32
    }) {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::PixelBrushes, progress);
    let limit = f64::from(progress.min(1_000)) / 1_000.0;
    let base = f64::from(brush.size);
    let step = (base * f64::from(brush.spacing_per_mille) / 1_000.0).max(1.0);
    let mut carry = 0.0;
    let mut index = 0_u64;
    for pair in path.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if f64::from(a.progress_per_mille) / 1_000.0 > limit {
            break;
        }
        let dx = f64::from(b.x - a.x);
        let dy = f64::from(b.y - a.y);
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 {
            continue;
        }
        let ux = dx / length;
        let uy = dy / length;
        let mut travelled = carry;
        while travelled < length {
            let local = travelled / length;
            let t = lerp(
                f64::from(a.progress_per_mille),
                f64::from(b.progress_per_mille),
                local,
            ) / 1_000.0;
            if t > limit {
                break;
            }
            let h1 = unit(seed, index.wrapping_mul(2).wrapping_add(1));
            let h2 = unit(seed, index.wrapping_mul(3).wrapping_add(11));
            let h3 = unit(seed, index.wrapping_mul(5).wrapping_add(27));
            let jitter = (h1 - 0.5) * 2.0 * f64::from(brush.jitter_per_mille) / 1_000.0 * base;
            let scatter_angle = h2 * std::f64::consts::TAU;
            let scatter = h3 * f64::from(brush.scatter_per_mille) / 1_000.0 * base;
            let mut x = f64::from(a.x) + dx * local - uy * jitter + scatter_angle.cos() * scatter;
            let mut y = f64::from(a.y) + dy * local + ux * jitter + scatter_angle.sin() * scatter;
            let speed = lerp(
                f64::from(a.speed_per_mille),
                f64::from(b.speed_per_mille),
                local,
            ) / 1_000.0;
            let scale = 1.0 - f64::from(brush.speed_size_per_mille) / 1_000.0 * speed * 0.55;
            let size = (base * scale).round().max(1.0) as u16;
            let angle = (dy.atan2(dx) * f64::from(brush.follow_per_mille) / 1_000.0).sin();
            x += angle * f64::from(size) * 0.05;
            y += angle.cos() * f64::from(size) * 0.05;
            let value = ((f64::from(brush.hue_drift) * t + h1 * 1000.0) as u16).min(1_000);
            push(
                &mut out,
                RasterCell {
                    x: x.round() as i32,
                    y: y.round() as i32,
                    size,
                    value,
                    alpha: 1_000,
                },
                config,
            )?;
            index += 1;
            travelled += step;
        }
        carry = (travelled - length).max(0.0);
    }
    Ok(out)
}

fn datamosh(
    columns: u16,
    rows: u16,
    elapsed: u32,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let cells = grid_size(columns, rows)?;
    if columns < 2 || rows < 2 || cells > config.max_samples() as usize {
        return Err(RasterError::OverCapacity);
    }
    let mut out = frame(RasterEffect::Datamosh, ((elapsed / 200) as u16).min(1_000));
    let cols = f64::from(columns);
    let height = f64::from(rows);
    let time = f64::from(elapsed) / 1_000.0;
    for x in 0..columns {
        let delay = f64::from(columns - 1 - x) * 0.006;
        let raw = ((time - delay) / 0.2).max(0.0);
        let linear = raw + f64::from(x) * -0.4;
        let step = linear.floor();
        let flow = step + spring(linear - step);
        for tile in -1..=16 {
            let id = f64::from(tile) + flow.floor();
            let k = id - f64::from(x) + flow.fract();
            let top = ((k / 15.0).clamp(0.0, 1.0).powi(8) * height) as i32;
            let value = (hash(
                seed.wrapping_add((id as i64 as u64).wrapping_mul(31))
                    .wrapping_add(u64::from(x)),
            ) % 11) as u16
                * 91;
            if top < rows as i32 {
                push(
                    &mut out,
                    RasterCell {
                        x: i32::from(x),
                        y: top.max(0),
                        size: 1,
                        value: value.min(1_000),
                        alpha: 1_000,
                    },
                    config,
                )?;
            }
        }
    }
    let _ = cols;
    Ok(out)
}

fn dot_cut(
    field: &RasterField,
    from: &[u16],
    progress: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    if from.len() != size || from.iter().any(|value| *value > 1_000) {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::DotCut, progress);
    let p = f64::from(progress.min(1_000)) / 1_000.0;
    for i in 0..size {
        let delay = unit(seed, i as u64) * 0.18;
        let local = ((p - delay * 0.72) / 0.28).clamp(0.0, 1.0);
        let value = lerp(
            f64::from(from[i]),
            f64::from(field.values[i]),
            ease_out(local),
        ) as u16;
        if value > 0 {
            push(
                &mut out,
                RasterCell {
                    x: (i % field.width as usize) as i32,
                    y: (i / field.width as usize) as i32,
                    size: 1,
                    value,
                    alpha: value,
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn folder_embroidery(
    patches: &[EmbroideryPatch],
    progress: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    if patches
        .iter()
        .any(|patch| patch.scale_per_mille == 0 || patch.scale_per_mille > 4_000)
    {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::FolderEmbroidery, progress);
    let p = f64::from(progress.min(1_000)) / 1_000.0;
    for (patch_index, patch) in patches.iter().enumerate() {
        let angle = f64::from(patch.angle_per_mille) / 1_000.0 * std::f64::consts::TAU;
        let scale = f64::from(patch.scale_per_mille) / 1_000.0;
        for stitch in 0..16_u64 {
            if (stitch as f64) / 16.0 > p {
                break;
            }
            let r = (stitch as f64 % 4.0) * scale;
            let a = angle + stitch as f64 * 0.7;
            let x = f64::from(patch.x) + a.cos() * r;
            let y = f64::from(patch.y) + a.sin() * r;
            let value = (hash(
                patch
                    .seed
                    .wrapping_add(stitch)
                    .wrapping_add(patch_index as u64),
            ) % 5) as u16
                * 250;
            push(
                &mut out,
                RasterCell {
                    x: x.round() as i32,
                    y: y.round() as i32,
                    size: 1,
                    value,
                    alpha: 1_000,
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn badge_trail(
    samples: &[TrailSample],
    now: u32,
    life: u32,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    if life == 0 || samples.iter().any(|sample| sample.born_millis > now) {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::BadgeTrail, 1_000);
    for sample in samples {
        let age = now - sample.born_millis;
        if age >= life {
            continue;
        }
        let alpha = ((u64::from(life - age) * 1_000) / u64::from(life)) as u16;
        push(
            &mut out,
            RasterCell {
                x: sample.x,
                y: sample.y,
                size: 1,
                value: alpha,
                alpha,
            },
            config,
        )?;
    }
    Ok(out)
}

fn reveal(
    effect: RasterEffect,
    field: &RasterField,
    progress: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    let mut out = frame(effect, progress);
    let p = f64::from(progress.min(1_000)) / 1_000.0;
    for i in 0..size {
        let x = i % field.width as usize;
        let y = i / field.width as usize;
        let diagonal =
            (x as f64 / f64::from(field.width) + y as f64 / f64::from(field.height)) * 0.5;
        let noise = (unit(seed, i as u64) - 0.5) * 0.08;
        if is_revealed(p, diagonal + noise) {
            let value = field.values[i];
            if value > 0 {
                push(
                    &mut out,
                    RasterCell {
                        x: x as i32,
                        y: y as i32,
                        size: 1,
                        value,
                        alpha: 1_000,
                    },
                    config,
                )?;
            }
        }
    }
    Ok(out)
}

/// Whether a cell with reveal `threshold` is shown at progress `p` (0.0..=1.0).
///
/// Seeded noise perturbs thresholds, so a plain `threshold <= p` would hide
/// perturbed cells at full progress and show others before the reveal starts.
/// Progress 0 shows nothing and full progress shows everything.
fn is_revealed(p: f64, threshold: f64) -> bool {
    p >= 1.0 || (p > 0.0 && threshold <= p)
}

fn lego_reveal(
    field: &RasterField,
    pointer_x: u16,
    pointer_y: u16,
    active: u16,
    progress: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    if pointer_x > 1_000 || pointer_y > 1_000 || active > 1_000 {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::LegoReveal, progress);
    for i in 0..size {
        let x = i % field.width as usize;
        let y = i / field.width as usize;
        let dx = x as f64 / f64::from(field.width) - f64::from(pointer_x) / 1_000.0;
        let dy = y as f64 / f64::from(field.height) - f64::from(pointer_y) / 1_000.0;
        let near =
            (1.0 - (dx * dx + dy * dy).sqrt() * 3.0).clamp(0.0, 1.0) * f64::from(active) / 1_000.0;
        let threshold = f64::from(progress.min(1_000)) / 1_000.0 + near * 0.3;
        if f64::from(field.values[i]) / 1_000.0 <= threshold {
            push(
                &mut out,
                RasterCell {
                    x: x as i32,
                    y: y as i32,
                    size: 1,
                    value: field.values[i],
                    alpha: 1_000,
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn word_stickers(
    count: u16,
    width: u16,
    height: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = grid_size(width, height)?;
    if count == 0 || count as usize > size || count as usize > config.max_samples() as usize {
        return Err(RasterError::OverCapacity);
    }
    let mut out = frame(RasterEffect::WordStickers, 1_000);
    for i in 0..count as u64 {
        let x = (unit(seed, i * 3) * f64::from(width)) as i32;
        let y = (unit(seed, i * 3 + 1) * f64::from(height)) as i32;
        let size = (2.0 + unit(seed, i * 3 + 2) * 8.0) as u16;
        let value = (unit(seed, i * 7 + 4) * 1_000.0) as u16;
        push(
            &mut out,
            RasterCell {
                x,
                y,
                size,
                value,
                alpha: 1_000,
            },
            config,
        )?;
    }
    Ok(out)
}

fn design_tiles(
    columns: u16,
    rows: u16,
    elapsed: u32,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = grid_size(columns, rows)?;
    if size > config.max_samples() as usize {
        return Err(RasterError::OverCapacity);
    }
    let mut out = frame(
        RasterEffect::DesignTiles,
        ((elapsed / 100) as u16).min(1_000),
    );
    let t = f64::from(elapsed) / 1_000.0;
    for y in 0..rows {
        for x in 0..columns {
            let wave = ((f64::from(x) * 0.37
                + f64::from(y) * 0.23
                + t * 2.0
                + unit(seed, u64::from(y) * u64::from(columns) + u64::from(x)) * 2.0)
                .sin()
                * 0.5
                + 0.5)
                * 1_000.0;
            push(
                &mut out,
                RasterCell {
                    x: i32::from(x),
                    y: i32::from(y),
                    size: 1,
                    value: wave as u16,
                    alpha: 1_000,
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn image_sphere(
    samples: &[ImageSample],
    progress: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let mut out = frame(RasterEffect::ImageSphere, progress);
    for sample in samples {
        if sample.depth_per_mille > 1_000 || sample.value_per_mille > 1_000 {
            return Err(RasterError::InvalidBounds);
        }
        let x = f64::from(sample.x_per_mille) / 1_000.0;
        let y = f64::from(sample.y_per_mille) / 1_000.0;
        let r2 = x * x + y * y;
        if r2 > 1.0 {
            continue;
        }
        let z = (1.0 - r2).sqrt();
        let projected_x = (x * (0.8 + z * 0.2) * 100.0) as i32;
        let projected_y = (y * (0.8 + z * 0.2) * 100.0) as i32;
        let value = ((f64::from(sample.value_per_mille) * (0.4 + z * 0.6)) as u16).min(1_000);
        push(
            &mut out,
            RasterCell {
                x: projected_x,
                y: projected_y,
                size: 1,
                value,
                alpha: value,
            },
            config,
        )?;
    }
    Ok(out)
}

fn image_galaxy(
    samples: &[ImageSample],
    elapsed: u32,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let mut out = frame(
        RasterEffect::ImageGalaxy,
        ((elapsed / 16) as u16).min(1_000),
    );
    let rotation = f64::from(elapsed) / 4_000.0;
    for (i, sample) in samples.iter().enumerate() {
        if sample.depth_per_mille > 1_000 || sample.value_per_mille > 1_000 {
            return Err(RasterError::InvalidBounds);
        }
        let x = f64::from(sample.x_per_mille) / 1_000.0;
        let y = f64::from(sample.y_per_mille) / 1_000.0;
        let radius = (x * x + y * y).sqrt();
        let arm = (radius * 7.0 + unit(seed, i as u64) * 0.4 + rotation).sin();
        let angle = y.atan2(x) + arm * 0.35 + rotation;
        let r = radius * 100.0;
        let value = (f64::from(sample.value_per_mille) * (1.0 - radius.min(1.0) * 0.35)) as u16;
        push(
            &mut out,
            RasterCell {
                x: (angle.cos() * r) as i32,
                y: (angle.sin() * r) as i32,
                size: 1,
                value: value.min(1_000),
                alpha: value.min(1_000),
            },
            config,
        )?;
    }
    Ok(out)
}

fn artefakt_ascii(
    field: &RasterField,
    threshold: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    if threshold > 1_000 {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::ArtefaktAscii, 1_000);
    for i in 0..size {
        if field.values[i] >= threshold {
            let glyph = ((field.values[i] / 101).min(9)) as u16;
            push(
                &mut out,
                RasterCell {
                    x: (i % field.width as usize) as i32,
                    y: (i / field.width as usize) as i32,
                    size: 1,
                    value: glyph,
                    alpha: field.values[i],
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn jackandai_pixelize(
    field: &RasterField,
    block: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    if block == 0 || block > 256 {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::JackandaiPixelize, 1_000);
    let block = usize::from(block);
    for y in (0..usize::from(field.height)).step_by(block) {
        for x in (0..usize::from(field.width)).step_by(block) {
            let mut total = 0_u32;
            let mut count = 0_u32;
            for yy in y..(y + block).min(usize::from(field.height)) {
                for xx in x..(x + block).min(usize::from(field.width)) {
                    total += u32::from(field.values[yy * usize::from(field.width) + xx]);
                    count += 1;
                }
            }
            let value = (total / count) as u16;
            push(
                &mut out,
                RasterCell {
                    x: x as i32,
                    y: y as i32,
                    size: block.min(u16::MAX as usize) as u16,
                    value,
                    alpha: value,
                },
                config,
            )?;
        }
    }
    let _ = size;
    Ok(out)
}

fn pixel_scan(
    field: &RasterField,
    mode: ScanMode,
    progress: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    let mut out = frame(RasterEffect::PixelScan, progress);
    let p = f64::from(progress.min(1_000)) / 1_000.0;
    for i in 0..size {
        let x = i % usize::from(field.width);
        let y = i / usize::from(field.width);
        let nx = x as f64 / f64::from(field.width.max(1));
        let ny = y as f64 / f64::from(field.height.max(1));
        let mut t = match mode {
            ScanMode::Horizontal => nx,
            ScanMode::Vertical => 1.0 - ny,
            ScanMode::Radial => ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() * 1.414,
            ScanMode::Diagonal => (nx + ny) * 0.5,
        };
        t += (unit(seed, i as u64) - 0.5) * 0.04;
        if is_revealed(p, t) {
            push(
                &mut out,
                RasterCell {
                    x: x as i32,
                    y: y as i32,
                    size: 1,
                    value: field.values[i],
                    alpha: field.values[i],
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn minecraft_fire(
    width: u16,
    height: u16,
    values: &[u16],
    elapsed: u32,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = grid_size(width, height)?;
    if values.len() != size || values.iter().any(|value| *value > 1_000) {
        return Err(RasterError::InvalidBounds);
    }
    if width != 16 || height != 16 {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(
        RasterEffect::MinecraftFire,
        ((elapsed / 16) as u16).min(1_000),
    );
    for y in 0..height {
        for x in 0..width {
            let i = usize::from(y) * usize::from(width) + usize::from(x);
            let below = if y + 1 < height {
                values[i + usize::from(width)]
            } else {
                1_000
            };
            // The seed is arbitrary entropy, so mix it with wrapping arithmetic.
            let mixed = u64::from(elapsed).wrapping_add(seed).wrapping_add(i as u64);
            let cooling = (u16::from((mixed % 7) as u8) * 20).min(120);
            let value = below
                .saturating_sub(cooling)
                .max(values[i].saturating_sub(20));
            if value > 0 {
                push(
                    &mut out,
                    RasterCell {
                        x: i32::from(x),
                        y: i32::from(y),
                        size: 1,
                        value,
                        alpha: value,
                    },
                    config,
                )?;
            }
        }
    }
    Ok(out)
}

fn humandelta_tilefield(
    columns: u16,
    rows: u16,
    elapsed: u32,
    pointer_x: u16,
    pointer_y: u16,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = grid_size(columns, rows)?;
    if size > config.max_samples() as usize || pointer_x > 1_000 || pointer_y > 1_000 {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(
        RasterEffect::HumandeltaTilefield,
        ((elapsed / 16) as u16).min(1_000),
    );
    let time = f64::from(elapsed) / 1_000.0;
    for y in 0..rows {
        for x in 0..columns {
            let dx = f64::from(x) / f64::from(columns) - f64::from(pointer_x) / 1_000.0;
            let dy = f64::from(y) / f64::from(rows) - f64::from(pointer_y) / 1_000.0;
            let wave = ((dx * 18.0 + dy * 11.0 + time * 3.0).sin() * 0.5 + 0.5)
                * (1.0 - (dx * dx + dy * dy).sqrt().min(1.0));
            let value = (wave * 1_000.0) as u16;
            push(
                &mut out,
                RasterCell {
                    x: i32::from(x),
                    y: i32::from(y),
                    size: 1,
                    value,
                    alpha: value,
                },
                config,
            )?;
        }
    }
    Ok(out)
}

fn kinetic_typography(
    field: &RasterField,
    elapsed: u32,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = field_size(field)?;
    let mut out = frame(
        RasterEffect::KineticTypography,
        ((elapsed / 16) as u16).min(1_000),
    );
    let time = f64::from(elapsed) / 1_000.0;
    for i in 0..size {
        let x = i % usize::from(field.width);
        let y = i / usize::from(field.width);
        let n = unit(seed, i as u64);
        let dx = ((time * 2.0 + n * 6.28).sin() * 3.0) as i32;
        let dy = ((time * 1.3 + n * 4.0).cos() * 2.0) as i32;
        push(
            &mut out,
            RasterCell {
                x: x as i32 + dx,
                y: y as i32 + dy,
                size: 1,
                value: field.values[i],
                alpha: field.values[i],
            },
            config,
        )?;
    }
    Ok(out)
}

fn ransom_note(
    choices: &[u16],
    width: u16,
    height: u16,
    seed: u64,
    config: RasterConfig,
) -> Result<RasterFrame, RasterError> {
    let size = grid_size(width, height)?;
    if choices.is_empty()
        || choices.len() > size
        || choices.len() > config.max_samples() as usize
        || choices.iter().any(|choice| *choice > 1_000)
    {
        return Err(RasterError::InvalidBounds);
    }
    let mut out = frame(RasterEffect::RansomNote, 1_000);
    for (i, choice) in choices.iter().enumerate() {
        let x = i % usize::from(width);
        let y = i / usize::from(width);
        let jx = ((unit(seed, i as u64 * 2) - 0.5) * 4.0) as i32;
        let jy = ((unit(seed, i as u64 * 2 + 1) - 0.5) * 4.0) as i32;
        push(
            &mut out,
            RasterCell {
                x: x as i32 + jx,
                y: y as i32 + jy,
                size: 1,
                value: *choice,
                alpha: 1_000,
            },
            config,
        )?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> RasterConfig {
        RasterConfig::new(64, 64, 4096).unwrap()
    }
    fn field(width: u16, height: u16) -> RasterField {
        RasterField {
            width,
            height,
            values: vec![800; usize::from(width) * usize::from(height)],
        }
    }

    #[test]
    fn every_raster_port_has_defining_deterministic_output() {
        let f = field(8, 8);
        let requests = [
            RasterPortRequest::PixelBrushes {
                path: vec![
                    BrushPathPoint {
                        x: 0,
                        y: 0,
                        progress_per_mille: 0,
                        speed_per_mille: 0,
                    },
                    BrushPathPoint {
                        x: 20,
                        y: 20,
                        progress_per_mille: 1_000,
                        speed_per_mille: 500,
                    },
                ],
                brush: BrushSpec {
                    size: 4,
                    spacing_per_mille: 500,
                    jitter_per_mille: 100,
                    scatter_per_mille: 100,
                    speed_size_per_mille: 100,
                    follow_per_mille: 500,
                    hue_drift: 10,
                },
                progress_per_mille: 1_000,
                seed: 7,
            },
            RasterPortRequest::Datamosh {
                columns: 8,
                rows: 8,
                elapsed_millis: 200,
                seed: 7,
            },
            RasterPortRequest::DotCut {
                field: f.clone(),
                from: vec![0; 64],
                progress_per_mille: 500,
                seed: 7,
            },
            RasterPortRequest::FolderEmbroidery {
                patches: vec![EmbroideryPatch {
                    x: 2,
                    y: 2,
                    scale_per_mille: 100,
                    angle_per_mille: 0,
                    seed: 7,
                }],
                progress_per_mille: 1_000,
            },
            RasterPortRequest::BadgeTrail {
                samples: vec![TrailSample {
                    x: 1,
                    y: 1,
                    born_millis: 0,
                }],
                now_millis: 10,
                life_millis: 100,
            },
            RasterPortRequest::TextReveal {
                field: f.clone(),
                progress_per_mille: 500,
                seed: 7,
            },
            RasterPortRequest::LegoReveal {
                field: f.clone(),
                pointer_x_per_mille: 500,
                pointer_y_per_mille: 500,
                active_per_mille: 500,
                progress_per_mille: 1_000,
            },
            RasterPortRequest::WordStickers {
                count: 4,
                width: 8,
                height: 8,
                seed: 7,
            },
            RasterPortRequest::DesignTiles {
                columns: 8,
                rows: 8,
                elapsed_millis: 20,
                seed: 7,
            },
            RasterPortRequest::ImageSphere {
                samples: vec![ImageSample {
                    x_per_mille: 0,
                    y_per_mille: 0,
                    depth_per_mille: 500,
                    value_per_mille: 800,
                }],
                progress_per_mille: 500,
            },
            RasterPortRequest::ImageGalaxy {
                samples: vec![ImageSample {
                    x_per_mille: 0,
                    y_per_mille: 0,
                    depth_per_mille: 500,
                    value_per_mille: 800,
                }],
                elapsed_millis: 20,
                seed: 7,
            },
            RasterPortRequest::ArtefaktAscii {
                field: f.clone(),
                threshold_per_mille: 500,
            },
            RasterPortRequest::JackandaiPixelize {
                field: f.clone(),
                block: 2,
            },
            RasterPortRequest::PixelScan {
                field: f.clone(),
                mode: ScanMode::Diagonal,
                progress_per_mille: 500,
                seed: 7,
            },
            RasterPortRequest::MinecraftFire {
                width: 16,
                height: 16,
                values: vec![500; 256],
                elapsed_millis: 20,
                seed: 7,
            },
            RasterPortRequest::HumandeltaTilefield {
                columns: 8,
                rows: 8,
                elapsed_millis: 20,
                pointer_x_per_mille: 500,
                pointer_y_per_mille: 500,
            },
            RasterPortRequest::KineticTypography {
                field: f.clone(),
                elapsed_millis: 20,
                seed: 7,
            },
            RasterPortRequest::RansomNote {
                choices: vec![500; 8],
                width: 8,
                height: 8,
                seed: 7,
            },
        ];
        for (index, request) in requests.into_iter().enumerate() {
            let left = project(&request, config()).unwrap();
            let right = project(&request, config()).unwrap();
            assert_eq!(left, right);
            assert!(
                !left.cells.is_empty(),
                "empty defining output at {index}: {:?}",
                left.effect
            );
        }
    }

    #[test]
    fn malformed_bounds_pointer_time_and_capacity_fail_closed() {
        assert_eq!(RasterConfig::new(0, 1, 1), Err(RasterError::InvalidBounds));
        assert_eq!(
            RasterConfig::new(4_096, 4_096, 1_000_000),
            Err(RasterError::OverCapacity)
        );
        assert_eq!(
            super::super::RasterPointerSample::new(1_001, 0),
            Err(RasterError::InvalidPointer)
        );
        let elapsed = RasterPortRequest::Datamosh {
            columns: 8,
            rows: 8,
            elapsed_millis: 60_001,
            seed: 7,
        };
        assert_eq!(
            project(&elapsed, config()),
            Err(RasterError::ElapsedOutOfRange)
        );
        let tiny = RasterConfig::new(1, 1, 1).unwrap();
        let generation = super::super::RasterResourceGeneration::new(1);
        let state = super::super::RasterState::new(RasterEffect::PixelBrushes, generation).unwrap();
        let accepted = super::super::reduce_raster(
            tiny,
            state,
            generation,
            1,
            7,
            Some(super::super::RasterIntent::Sample),
        )
        .unwrap();
        assert_eq!(
            super::super::reduce_raster(
                tiny,
                accepted,
                generation,
                1,
                7,
                Some(super::super::RasterIntent::Sample),
            ),
            Err(RasterError::OverCapacity)
        );
    }

    #[test]
    fn fields_reject_wrong_lengths_before_projection() {
        let request = RasterPortRequest::ArtefaktAscii {
            field: RasterField {
                width: 2,
                height: 2,
                values: vec![1],
            },
            threshold_per_mille: 0,
        };
        assert_eq!(project(&request, config()), Err(RasterError::InvalidBounds));
    }

    #[test]
    fn brush_paths_with_extreme_coordinates_are_rejected_not_overflowed() {
        let point = |x: i32, progress_per_mille: u16| BrushPathPoint {
            x,
            y: 0,
            progress_per_mille,
            speed_per_mille: 0,
        };
        let request = RasterPortRequest::PixelBrushes {
            path: vec![point(-1, 0), point(i32::MAX, 1_000)],
            brush: BrushSpec {
                size: 4,
                spacing_per_mille: 500,
                jitter_per_mille: 0,
                scatter_per_mille: 0,
                speed_size_per_mille: 0,
                follow_per_mille: 0,
                hue_drift: 0,
            },
            progress_per_mille: 1_000,
            seed: 7,
        };

        assert_eq!(project(&request, config()), Err(RasterError::InvalidBounds));
    }

    #[test]
    fn fire_accepts_any_seed_without_overflowing() {
        let request = RasterPortRequest::MinecraftFire {
            width: 16,
            height: 16,
            values: vec![500; 256],
            elapsed_millis: 20,
            seed: u64::MAX,
        };

        assert!(project(&request, config()).is_ok());
    }

    #[test]
    fn reveals_and_scans_show_nothing_at_zero_and_everything_at_full_progress() {
        let wide = field(64, 64);
        let cells = 64 * 64;
        let reveal = |progress_per_mille: u16, seed: u64| RasterPortRequest::TextReveal {
            field: wide.clone(),
            progress_per_mille,
            seed,
        };
        let scan =
            |mode: ScanMode, progress_per_mille: u16, seed: u64| RasterPortRequest::PixelScan {
                field: wide.clone(),
                mode,
                progress_per_mille,
                seed,
            };
        let shown = |request: &RasterPortRequest| project(request, config()).unwrap().cells.len();

        for seed in 0..16 {
            assert_eq!(shown(&reveal(0, seed)), 0, "text reveal at 0, seed {seed}");
            assert_eq!(
                shown(&reveal(1_000, seed)),
                cells,
                "text reveal at 1000, seed {seed}"
            );
            for mode in [
                ScanMode::Horizontal,
                ScanMode::Vertical,
                ScanMode::Radial,
                ScanMode::Diagonal,
            ] {
                assert_eq!(shown(&scan(mode, 0, seed)), 0, "{mode:?} at 0, seed {seed}");
                assert_eq!(
                    shown(&scan(mode, 1_000, seed)),
                    cells,
                    "{mode:?} at 1000, seed {seed}"
                );
            }
        }
    }
}
