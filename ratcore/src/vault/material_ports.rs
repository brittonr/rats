//! Effect-specific material math shared by renderer adapters.
//!
//! The reference shaders are represented here by bounded semantic samples:
//! channel bursts, light fields, ribbons, trails, blur masks, material normals,
//! and vortex positions. Shader text, textures, framebuffers, and media remain
//! renderer-owned.
#![allow(missing_docs)]

use super::super::is_revealed;
use super::{MaterialCapabilities, MaterialEffect, MaterialError, MaterialParameters};

const MAX_SAMPLES: usize = 65_536;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialSample {
    pub x: i32,
    pub y: i32,
    pub value: u16,
    pub alpha: u16,
    pub layer: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialFrame {
    pub effect: MaterialEffect,
    pub progress_per_mille: u16,
    pub samples: Vec<MaterialSample>,
    pub complete: bool,
    pub intent: Option<MaterialIntent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialIntent {
    RequestAudioPlay,
    RequestAudioStop,
    ResourceUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlitchMode {
    Burst,
    Scanline,
    Channel,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightSource {
    pub x_per_mille: i16,
    pub y_per_mille: i16,
    pub intensity_per_mille: u16,
    pub radius: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveBand {
    pub phase_per_mille: u16,
    pub amplitude_per_mille: u16,
    pub width_per_mille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrailPoint {
    pub x: i32,
    pub y: i32,
    pub age_millis: u32,
    pub value_per_mille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialPortContext {
    pub elapsed_millis: u32,
    pub seed: u64,
    pub reduced_motion: bool,
    pub content_revision: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MaterialPortRequest {
    GlitchWord {
        width: u16,
        height: u16,
        mode: GlitchMode,
        intensity_per_mille: u16,
        speed_per_mille: u16,
    },
    AiLights {
        width: u16,
        height: u16,
        lights: Vec<LightSource>,
    },
    SiriWave {
        width: u16,
        height: u16,
        bands: Vec<WaveBand>,
        level_per_mille: u16,
    },
    FadeMotion {
        points: Vec<TrailPoint>,
        trail_millis: u32,
    },
    Chrome {
        width: u16,
        height: u16,
        light: LightSource,
        roughness_per_mille: u16,
    },
    BlurGlow {
        width: u16,
        height: u16,
        radius: u16,
        intensity_per_mille: u16,
    },
    BlurReveal {
        width: u16,
        height: u16,
        progress_per_mille: u16,
        seed: u64,
    },
    GoldScar {
        width: u16,
        height: u16,
        hover_per_mille: u16,
        model_available: bool,
        audio_allowed: bool,
    },
    ChromaGlow {
        width: u16,
        height: u16,
        separation: u16,
        intensity_per_mille: u16,
    },
    Emboss {
        width: u16,
        height: u16,
        light: LightSource,
        depth_per_mille: u16,
    },
    Sandbox {
        field_width: u16,
        field_height: u16,
        values: Vec<u16>,
        threshold_per_mille: u16,
    },
    Midjourney {
        width: u16,
        height: u16,
        glyph_count: u16,
        progress_per_mille: u16,
    },
}

pub fn project(
    request: &MaterialPortRequest,
    context: MaterialPortContext,
    parameters: MaterialParameters,
    capabilities: MaterialCapabilities,
) -> Result<MaterialFrame, MaterialError> {
    parameters.validate()?;
    if context.elapsed_millis > 60_000 {
        return Err(MaterialError::ElapsedOutOfRange);
    }
    match request {
        MaterialPortRequest::GlitchWord {
            width,
            height,
            mode,
            intensity_per_mille,
            speed_per_mille,
        } => glitch(
            *width,
            *height,
            *mode,
            *intensity_per_mille,
            *speed_per_mille,
            context,
            capabilities,
        ),
        MaterialPortRequest::AiLights {
            width,
            height,
            lights,
        } => ai_lights(*width, *height, lights, context),
        MaterialPortRequest::SiriWave {
            width,
            height,
            bands,
            level_per_mille,
        } => siri_wave(*width, *height, bands, *level_per_mille, context),
        MaterialPortRequest::FadeMotion {
            points,
            trail_millis,
        } => fade_motion(points, *trail_millis, context),
        MaterialPortRequest::Chrome {
            width,
            height,
            light,
            roughness_per_mille,
        } => chrome(*width, *height, *light, *roughness_per_mille, context),
        MaterialPortRequest::BlurGlow {
            width,
            height,
            radius,
            intensity_per_mille,
        } => blur_glow(*width, *height, *radius, *intensity_per_mille, context),
        MaterialPortRequest::BlurReveal {
            width,
            height,
            progress_per_mille,
            seed,
        } => blur_reveal(*width, *height, *progress_per_mille, *seed, context),
        MaterialPortRequest::GoldScar {
            width,
            height,
            hover_per_mille,
            model_available,
            audio_allowed,
        } => gold_scar(
            *width,
            *height,
            *hover_per_mille,
            *model_available,
            *audio_allowed,
            context,
            capabilities,
        ),
        MaterialPortRequest::ChromaGlow {
            width,
            height,
            separation,
            intensity_per_mille,
        } => chroma_glow(*width, *height, *separation, *intensity_per_mille, context),
        MaterialPortRequest::Emboss {
            width,
            height,
            light,
            depth_per_mille,
        } => emboss(*width, *height, *light, *depth_per_mille, context),
        MaterialPortRequest::Sandbox {
            field_width,
            field_height,
            values,
            threshold_per_mille,
        } => sandbox(
            *field_width,
            *field_height,
            values,
            *threshold_per_mille,
            context,
        ),
        MaterialPortRequest::Midjourney {
            width,
            height,
            glyph_count,
            progress_per_mille,
        } => midjourney(*width, *height, *glyph_count, *progress_per_mille, context),
    }
}

fn frame(effect: MaterialEffect, progress: u16) -> MaterialFrame {
    MaterialFrame {
        effect,
        progress_per_mille: progress.min(1_000),
        samples: Vec::new(),
        complete: progress >= 1_000,
        intent: None,
    }
}
fn push(out: &mut MaterialFrame, sample: MaterialSample) -> Result<(), MaterialError> {
    if out.samples.len() >= MAX_SAMPLES {
        return Err(MaterialError::OverBudget);
    }
    out.samples.push(sample);
    Ok(())
}
fn check_size(width: u16, height: u16) -> Result<(), MaterialError> {
    if width == 0
        || height == 0
        || width > 4_096
        || height > 4_096
        || u32::from(width) * u32::from(height) > MAX_SAMPLES as u32
    {
        Err(MaterialError::OverBudget)
    } else {
        Ok(())
    }
}
fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}
fn unit(seed: u64, i: u64) -> f64 {
    hash(seed.wrapping_add(i.wrapping_mul(0x9e37_79b9_7f4a_7c15))) as f64 / u64::MAX as f64
}
fn add_sample(
    out: &mut MaterialFrame,
    x: f64,
    y: f64,
    value: f64,
    alpha: f64,
    layer: u8,
) -> Result<(), MaterialError> {
    push(
        out,
        MaterialSample {
            x: x.round() as i32,
            y: y.round() as i32,
            value: (value.clamp(0.0, 1.0) * 1_000.0) as u16,
            alpha: (alpha.clamp(0.0, 1.0) * 1_000.0) as u16,
            layer,
        },
    )
}

fn glitch(
    width: u16,
    height: u16,
    mode: GlitchMode,
    intensity: u16,
    speed: u16,
    c: MaterialPortContext,
    caps: MaterialCapabilities,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if intensity > 1_000 || speed > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let progress = if c.reduced_motion || caps.reduced_motion {
        1_000
    } else {
        ((u64::from(c.elapsed_millis) * u64::from(speed.max(1)) / 25) % 1_001) as u16
    };
    let mut out = frame(MaterialEffect::GlitchWord, progress);
    let amount = f64::from(intensity) / 1_000.0;
    let lines = height.min(64);
    for y in 0..lines {
        let n = unit(c.seed, u64::from(y));
        let band = match mode {
            GlitchMode::Burst => (n - 0.5) * amount * 12.0,
            GlitchMode::Scanline => {
                if y % 3 == 0 {
                    amount * 8.0
                } else {
                    0.0
                }
            }
            GlitchMode::Channel => amount * 4.0,
        };
        add_sample(
            &mut out,
            f64::from(width) * 0.5 + band,
            f64::from(y),
            n,
            if band == 0.0 { 0.3 } else { 0.9 },
            y as u8 % 3,
        )?;
    }
    Ok(out)
}

fn ai_lights(
    width: u16,
    height: u16,
    lights: &[LightSource],
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if lights.is_empty() || lights.len() > 8 {
        return Err(MaterialError::OverBudget);
    }
    let mut out = frame(MaterialEffect::AiLights, 1_000);
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let mut value = 0.0;
            for light in lights {
                if light.x_per_mille.unsigned_abs() > 1_000
                    || light.y_per_mille.unsigned_abs() > 1_000
                    || light.intensity_per_mille > 1_000
                    || light.radius == 0
                {
                    return Err(MaterialError::InvalidParameter);
                }
                let dx = f64::from(x) / f64::from(width)
                    - f64::from(light.x_per_mille) / 1_000.0 * 0.5
                    - 0.5;
                let dy = f64::from(y) / f64::from(height)
                    - f64::from(light.y_per_mille) / 1_000.0 * 0.5
                    - 0.5;
                let d = (dx * dx + dy * dy).sqrt();
                value += f64::from(light.intensity_per_mille) / 1_000.0
                    * (1.0 - d * 8.0 / f64::from(light.radius)).max(0.0);
            }
            let phase =
                (f64::from(c.elapsed_millis) / 1000.0 + f64::from(x + y) * 0.01).sin() * 0.05;
            add_sample(
                &mut out,
                f64::from(x),
                f64::from(y),
                value + phase,
                value,
                0,
            )?;
        }
    }
    Ok(out)
}

fn siri_wave(
    width: u16,
    height: u16,
    bands: &[WaveBand],
    level: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if bands.is_empty() || bands.len() > 64 || level > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(MaterialEffect::SiriWave, 1_000);
    for (index, band) in bands.iter().enumerate() {
        if band.amplitude_per_mille > 1_000
            || band.width_per_mille == 0
            || band.width_per_mille > 1_000
            || band.phase_per_mille > 1_000
        {
            return Err(MaterialError::InvalidParameter);
        }
        let phase = f64::from(band.phase_per_mille) / 1_000.0 * std::f64::consts::TAU
            + f64::from(c.elapsed_millis) / 1_000.0 * 2.0;
        for x in (0..width).step_by(2) {
            let wave = (f64::from(x) / f64::from(width) * std::f64::consts::TAU * 2.0 + phase)
                .sin()
                * f64::from(band.amplitude_per_mille)
                / 1_000.0
                * f64::from(level)
                / 1_000.0;
            let y = f64::from(height) * 0.5 + wave * f64::from(height) * 0.4;
            add_sample(&mut out, f64::from(x), y, wave.abs(), 0.7, index as u8)?;
        }
    }
    Ok(out)
}

fn fade_motion(
    points: &[TrailPoint],
    trail_millis: u32,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    if trail_millis == 0 || trail_millis > 10_000 || points.len() > MAX_SAMPLES {
        return Err(MaterialError::OverBudget);
    }
    let mut out = frame(MaterialEffect::FadeMotion, 1_000);
    for point in points {
        if point.age_millis > trail_millis || point.value_per_mille > 1_000 {
            return Err(MaterialError::InvalidParameter);
        }
        let life = 1.0 - f64::from(point.age_millis) / f64::from(trail_millis);
        let drift = f64::from(c.elapsed_millis % 1000) * 0.001 * (1.0 - life);
        add_sample(
            &mut out,
            f64::from(point.x) + drift,
            f64::from(point.y),
            f64::from(point.value_per_mille) / 1_000.0,
            life,
            0,
        )?;
    }
    Ok(out)
}

fn chrome(
    width: u16,
    height: u16,
    light: LightSource,
    roughness: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if roughness > 1_000 || light.radius == 0 || light.intensity_per_mille > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(MaterialEffect::Chrome, 1_000);
    let lx = f64::from(light.x_per_mille) / 1_000.0;
    let ly = f64::from(light.y_per_mille) / 1_000.0;
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let nx = f64::from(x) / f64::from(width) * 2.0 - 1.0;
            let ny = f64::from(y) / f64::from(height) * 2.0 - 1.0;
            let rr = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
            let dot = (nx * lx + ny * ly + rr * 0.7).max(0.0);
            let spec = dot.powf((1.0 - f64::from(roughness) / 1_000.0) * 32.0 + 1.0)
                * f64::from(light.intensity_per_mille)
                / 1_000.0;
            let shimmer = (f64::from(c.elapsed_millis) / 300.0 + nx * 4.0).sin() * 0.05;
            add_sample(
                &mut out,
                f64::from(x),
                f64::from(y),
                spec + shimmer + 0.15,
                spec,
                0,
            )?;
        }
    }
    Ok(out)
}

fn blur_glow(
    width: u16,
    height: u16,
    radius: u16,
    intensity: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if radius == 0 || radius > 256 || intensity > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(
        MaterialEffect::BlurGlow,
        if c.reduced_motion {
            1_000
        } else {
            ((u64::from(c.elapsed_millis) * 2) % 1_001) as u16
        },
    );
    let sigma = f64::from(radius) / 3.0;
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let dx = f64::from(x) - f64::from(width) * 0.5;
            let dy = f64::from(y) - f64::from(height) * 0.5;
            let d = (dx * dx + dy * dy).sqrt();
            let glow = (-d * d / (2.0 * sigma * sigma)).exp() * f64::from(intensity) / 1_000.0;
            add_sample(&mut out, f64::from(x), f64::from(y), glow, glow, 0)?;
        }
    }
    Ok(out)
}

fn blur_reveal(
    width: u16,
    height: u16,
    progress: u16,
    seed: u64,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if progress > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    // Reduced motion shows the finished reveal, and says so.
    let progress = if c.reduced_motion { 1_000 } else { progress };
    let mut out = frame(MaterialEffect::BlurReveal, progress);
    let p = f64::from(progress) / 1_000.0;
    for y in (0..height).step_by(3) {
        for x in (0..width).step_by(3) {
            let diagonal = (f64::from(x) / f64::from(width) + f64::from(y) / f64::from(height))
                * 0.5
                + (unit(seed, u64::from(y) * u64::from(width) + u64::from(x)) - 0.5) * 0.08;
            if is_revealed(p, diagonal) {
                let edge = (1.0 - (p - diagonal).abs() * 5.0).clamp(0.0, 1.0);
                add_sample(
                    &mut out,
                    f64::from(x),
                    f64::from(y),
                    0.7 + edge * 0.3,
                    edge,
                    0,
                )?;
            }
        }
    }
    Ok(out)
}

fn gold_scar(
    width: u16,
    height: u16,
    hover: u16,
    model: bool,
    audio: bool,
    c: MaterialPortContext,
    caps: MaterialCapabilities,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if hover > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(MaterialEffect::GoldScar, if model { 1_000 } else { 0 });
    let available = model && caps.canvas;
    if !available {
        out.intent = Some(MaterialIntent::ResourceUnavailable);
    }
    let glow = f64::from(hover) / 1_000.0;
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let d = ((f64::from(x) / f64::from(width) - 0.5).powi(2)
                + (f64::from(y) / f64::from(height) - 0.5).powi(2))
            .sqrt();
            add_sample(
                &mut out,
                f64::from(x),
                f64::from(y),
                (1.0 - d * 2.0).max(0.0) * (0.25 + glow * 0.75),
                if available { 1.0 } else { 0.35 },
                0,
            )?;
        }
    }
    if available && audio && caps.webgl && glow > 0.5 {
        out.intent = Some(MaterialIntent::RequestAudioPlay);
    } else if available && audio && caps.webgl && glow <= 0.5 {
        out.intent = Some(MaterialIntent::RequestAudioStop);
    }
    let _ = c;
    Ok(out)
}

fn chroma_glow(
    width: u16,
    height: u16,
    separation: u16,
    intensity: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if separation > 256 || intensity > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(
        MaterialEffect::ChromaGlow,
        if c.reduced_motion {
            1_000
        } else {
            ((u64::from(c.elapsed_millis) * 3) % 1_001) as u16
        },
    );
    let center = f64::from(width.min(height)) * 0.5;
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let d = ((f64::from(x) - f64::from(width) * 0.5).powi(2)
                + (f64::from(y) - f64::from(height) * 0.5).powi(2))
            .sqrt();
            let glow = (-d / center.max(1.0) * 4.0).exp() * f64::from(intensity) / 1_000.0;
            add_sample(
                &mut out,
                f64::from(x) - f64::from(separation) * glow,
                f64::from(y),
                glow,
                glow,
                0,
            )?;
            add_sample(
                &mut out,
                f64::from(x) + f64::from(separation) * glow,
                f64::from(y),
                glow,
                glow,
                1,
            )?;
        }
    }
    Ok(out)
}

fn emboss(
    width: u16,
    height: u16,
    light: LightSource,
    depth: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if depth > 1_000 || light.intensity_per_mille > 1_000 {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(MaterialEffect::Emboss, 1_000);
    let lx = f64::from(light.x_per_mille) / 1_000.0;
    let ly = f64::from(light.y_per_mille) / 1_000.0;
    for y in (0..height).step_by(3) {
        for x in (0..width).step_by(3) {
            let nx = f64::from(x) / f64::from(width) * 2.0 - 1.0;
            let ny = f64::from(y) / f64::from(height) * 2.0 - 1.0;
            let normal = (nx * lx + ny * ly).clamp(-1.0, 1.0);
            let value = 0.5 + normal * f64::from(depth) / 2_000.0;
            add_sample(&mut out, f64::from(x), f64::from(y), value, 0.8, 0)?;
        }
    }
    let _ = c;
    Ok(out)
}

fn sandbox(
    width: u16,
    height: u16,
    values: &[u16],
    threshold: u16,
    _c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    let size = usize::from(width) * usize::from(height);
    if values.len() != size || threshold > 1_000 || values.iter().any(|v| *v > 1_000) {
        return Err(MaterialError::InvalidParameter);
    }
    let mut out = frame(MaterialEffect::Sandbox, 1_000);
    for (i, value) in values.iter().enumerate() {
        if *value >= threshold {
            add_sample(
                &mut out,
                (i % usize::from(width)) as f64,
                (i / usize::from(width)) as f64,
                f64::from(*value) / 1_000.0,
                f64::from(*value) / 1_000.0,
                0,
            )?;
        }
    }
    Ok(out)
}

fn midjourney(
    width: u16,
    height: u16,
    glyph_count: u16,
    progress: u16,
    c: MaterialPortContext,
) -> Result<MaterialFrame, MaterialError> {
    check_size(width, height)?;
    if glyph_count == 0 || glyph_count > 4_096 || progress > 1_000 {
        return Err(MaterialError::OverBudget);
    }
    let mut out = frame(MaterialEffect::Midjourney, progress);
    let p = f64::from(progress) / 1_000.0;
    let time = if c.reduced_motion {
        1.0
    } else {
        f64::from(c.elapsed_millis) / 1_000.0
    };
    for i in 0..glyph_count as u64 {
        let a = unit(c.seed, i) * std::f64::consts::TAU + time * (1.0 - p);
        let radius =
            (1.0 - p) * f64::from(width.min(height)) * (0.15 + unit(c.seed, i + 100) * 0.7);
        let x = f64::from(width) * 0.5 + a.cos() * radius;
        let y = f64::from(height) * 0.5 + a.sin() * radius;
        add_sample(
            &mut out,
            x,
            y,
            unit(c.seed, i + 200),
            0.25 + p * 0.75,
            (i % 4) as u8,
        )?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> MaterialParameters {
        MaterialParameters {
            passes: 2,
            radius: 8,
            bands: 8,
            glyphs: 64,
        }
    }
    fn ctx() -> MaterialPortContext {
        MaterialPortContext {
            elapsed_millis: 100,
            seed: 7,
            reduced_motion: false,
            content_revision: 1,
        }
    }
    fn caps() -> MaterialCapabilities {
        MaterialCapabilities {
            css_svg: true,
            canvas: true,
            webgl: true,
            terminal_cells: true,
            reduced_motion: false,
        }
    }

    #[test]
    fn all_material_effects_have_real_deterministic_projection() {
        let requests = [
            MaterialPortRequest::GlitchWord {
                width: 32,
                height: 16,
                mode: GlitchMode::Burst,
                intensity_per_mille: 500,
                speed_per_mille: 500,
            },
            MaterialPortRequest::AiLights {
                width: 32,
                height: 16,
                lights: vec![LightSource {
                    x_per_mille: 0,
                    y_per_mille: 0,
                    intensity_per_mille: 800,
                    radius: 100,
                }],
            },
            MaterialPortRequest::SiriWave {
                width: 32,
                height: 16,
                bands: vec![WaveBand {
                    phase_per_mille: 0,
                    amplitude_per_mille: 500,
                    width_per_mille: 100,
                }],
                level_per_mille: 800,
            },
            MaterialPortRequest::FadeMotion {
                points: vec![TrailPoint {
                    x: 1,
                    y: 1,
                    age_millis: 10,
                    value_per_mille: 800,
                }],
                trail_millis: 100,
            },
            MaterialPortRequest::Chrome {
                width: 32,
                height: 16,
                light: LightSource {
                    x_per_mille: 500,
                    y_per_mille: -500,
                    intensity_per_mille: 800,
                    radius: 100,
                },
                roughness_per_mille: 300,
            },
            MaterialPortRequest::BlurGlow {
                width: 32,
                height: 16,
                radius: 8,
                intensity_per_mille: 800,
            },
            MaterialPortRequest::BlurReveal {
                width: 32,
                height: 16,
                progress_per_mille: 500,
                seed: 7,
            },
            MaterialPortRequest::GoldScar {
                width: 32,
                height: 16,
                hover_per_mille: 500,
                model_available: true,
                audio_allowed: true,
            },
            MaterialPortRequest::ChromaGlow {
                width: 32,
                height: 16,
                separation: 8,
                intensity_per_mille: 800,
            },
            MaterialPortRequest::Emboss {
                width: 32,
                height: 16,
                light: LightSource {
                    x_per_mille: 500,
                    y_per_mille: 500,
                    intensity_per_mille: 800,
                    radius: 100,
                },
                depth_per_mille: 500,
            },
            MaterialPortRequest::Sandbox {
                field_width: 4,
                field_height: 4,
                values: vec![800; 16],
                threshold_per_mille: 500,
            },
            MaterialPortRequest::Midjourney {
                width: 32,
                height: 16,
                glyph_count: 64,
                progress_per_mille: 500,
            },
        ];
        for request in requests {
            let a = project(&request, ctx(), params(), caps()).unwrap();
            let b = project(&request, ctx(), params(), caps()).unwrap();
            assert_eq!(a, b);
            assert!(!a.samples.is_empty());
        }
    }

    #[test]
    fn invalid_material_input_fails_before_projection() {
        let request = MaterialPortRequest::BlurGlow {
            width: 0,
            height: 4,
            radius: 1,
            intensity_per_mille: 1,
        };
        assert_eq!(
            project(&request, ctx(), params(), caps()),
            Err(MaterialError::OverBudget)
        );
    }

    #[test]
    fn gold_scar_emits_resource_and_audio_intents_without_acquiring_either() {
        let request = MaterialPortRequest::GoldScar {
            width: 16,
            height: 16,
            hover_per_mille: 800,
            model_available: true,
            audio_allowed: true,
        };
        let frame = project(&request, ctx(), params(), caps()).unwrap();
        assert_eq!(frame.intent, Some(MaterialIntent::RequestAudioPlay));
        let denied = MaterialPortRequest::GoldScar {
            width: 16,
            height: 16,
            hover_per_mille: 800,
            model_available: false,
            audio_allowed: true,
        };
        let frame = project(&denied, ctx(), params(), caps()).unwrap();
        assert_eq!(frame.intent, Some(MaterialIntent::ResourceUnavailable));
    }

    #[test]
    fn out_of_range_light_coordinates_are_rejected_even_at_the_integer_minimum() {
        for (x_per_mille, y_per_mille) in [(i16::MIN, 0), (0, i16::MIN), (1_001, 0), (0, -1_001)] {
            let request = MaterialPortRequest::AiLights {
                width: 32,
                height: 16,
                lights: vec![LightSource {
                    x_per_mille,
                    y_per_mille,
                    intensity_per_mille: 800,
                    radius: 100,
                }],
            };
            assert_eq!(
                project(&request, ctx(), params(), caps()),
                Err(MaterialError::InvalidParameter),
                "({x_per_mille}, {y_per_mille})"
            );
        }
    }

    #[test]
    fn blur_reveal_shows_nothing_at_zero_and_every_cell_at_full_progress_for_any_seed() {
        // Seeded noise perturbs each cell's threshold, so a plain `threshold <= progress` shows
        // some cells before the reveal starts and hides others when it has finished.
        let cells = 22 * 22; // a 64x64 field is sampled every third cell
        let shown = |progress_per_mille: u16, seed: u64| {
            let request = MaterialPortRequest::BlurReveal {
                width: 64,
                height: 64,
                progress_per_mille,
                seed,
            };
            project(&request, ctx(), params(), caps())
                .unwrap()
                .samples
                .len()
        };

        for seed in 0..16 {
            assert_eq!(shown(0, seed), 0, "at 0, seed {seed}");
            assert_eq!(shown(1_000, seed), cells, "at 1000, seed {seed}");
        }
    }

    #[test]
    fn reduced_motion_reveal_reports_completion_like_the_other_effects() {
        let request = MaterialPortRequest::BlurReveal {
            width: 32,
            height: 16,
            progress_per_mille: 100,
            seed: 7,
        };
        let reduced = MaterialPortContext {
            reduced_motion: true,
            ..ctx()
        };

        let frame = project(&request, reduced, params(), caps()).unwrap();

        assert!(frame.complete);
        assert_eq!(frame.progress_per_mille, 1_000);
    }
}
