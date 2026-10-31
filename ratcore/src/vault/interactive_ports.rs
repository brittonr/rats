//! Effect-specific controlled interaction and geometry projections.
//!
//! The outputs are semantic samples and typed intents. DOM layout, pointer
//! capture, SVG/CSS paint, video playback, and document persistence stay at
//! renderer/application edges.
#![allow(missing_docs)]

use super::{InteractiveEffect, InteractiveError, InteractiveIntent};

const MAX_SAMPLES: usize = 65_536;
/// Largest absolute card, pointer or handle coordinate a request may carry.
const MAX_COORDINATE: u32 = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InteractiveSample {
    pub x: i32,
    pub y: i32,
    pub value: u16,
    pub alpha: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveFrame {
    pub effect: InteractiveEffect,
    pub samples: Vec<InteractiveSample>,
    pub progress_per_mille: u16,
    pub intent: Option<InteractiveIntent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InteractiveContext {
    pub revision: u64,
    pub expected_revision: u64,
    pub elapsed_millis: u32,
    pub reduced_motion: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerMode {
    Default,
    Crosshair,
    Magnetic,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDepthPreset {
    Flat,
    Lifted,
    Pressed,
    Glass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealDirection {
    LeftToRight,
    RightToLeft,
    TopToBottom,
    BottomToTop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GradientBar {
    pub start_per_mille: u16,
    pub end_per_mille: u16,
    pub value_per_mille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmoState {
    pub hovered: bool,
    pub focused: bool,
    pub playing: bool,
    pub poster_available: bool,
    pub media_authorized: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InteractivePortRequest {
    LiquidUi {
        cards: Vec<CardGeometry>,
        softness_per_mille: u16,
        pointer_x: i32,
        pointer_y: i32,
    },
    Squircle {
        width: u16,
        height: u16,
        exponent_per_mille: u16,
        radius: u16,
        segments: u16,
    },
    Cursors {
        mode: PointerMode,
        pointer_x: i32,
        pointer_y: i32,
        target_x: i32,
        target_y: i32,
    },
    Typer {
        grapheme_count: u16,
        grapheme_widths: Vec<u16>,
        progress_per_mille: u16,
    },
    ColorDepth {
        preset: ColorDepthPreset,
        pressed: bool,
        focused: bool,
    },
    GhostyReveal {
        width: u16,
        height: u16,
        direction: RevealDirection,
        softness_per_mille: u16,
        progress_per_mille: u16,
    },
    DiaGradient {
        bars: Vec<GradientBar>,
        curve_per_mille: u16,
        blur: u16,
        progress_per_mille: u16,
    },
    VectorEditor {
        points: Vec<ControlPoint>,
        selected: Option<u16>,
        drag_dx: i32,
        drag_dy: i32,
    },
    Amo {
        state: AmoState,
        activate: bool,
    },
}

pub fn project(
    request: &InteractivePortRequest,
    context: InteractiveContext,
) -> Result<InteractiveFrame, InteractiveError> {
    if context.revision != context.expected_revision {
        return Err(InteractiveError::StaleSnapshot);
    }
    if context.elapsed_millis > 60_000 {
        return Err(InteractiveError::ElapsedOutOfRange);
    }
    match request {
        InteractivePortRequest::LiquidUi {
            cards,
            softness_per_mille,
            pointer_x,
            pointer_y,
        } => liquid_ui(cards, *softness_per_mille, *pointer_x, *pointer_y, context),
        InteractivePortRequest::Squircle {
            width,
            height,
            exponent_per_mille,
            radius,
            segments,
        } => squircle(*width, *height, *exponent_per_mille, *radius, *segments),
        InteractivePortRequest::Cursors {
            mode,
            pointer_x,
            pointer_y,
            target_x,
            target_y,
        } => cursors(*mode, *pointer_x, *pointer_y, *target_x, *target_y),
        InteractivePortRequest::Typer {
            grapheme_count,
            grapheme_widths,
            progress_per_mille,
        } => typer(
            *grapheme_count,
            grapheme_widths,
            *progress_per_mille,
            context,
        ),
        InteractivePortRequest::ColorDepth {
            preset,
            pressed,
            focused,
        } => color_depth(*preset, *pressed, *focused),
        InteractivePortRequest::GhostyReveal {
            width,
            height,
            direction,
            softness_per_mille,
            progress_per_mille,
        } => ghosty_reveal(
            *width,
            *height,
            *direction,
            *softness_per_mille,
            *progress_per_mille,
        ),
        InteractivePortRequest::DiaGradient {
            bars,
            curve_per_mille,
            blur,
            progress_per_mille,
        } => dia_gradient(bars, *curve_per_mille, *blur, *progress_per_mille),
        InteractivePortRequest::VectorEditor {
            points,
            selected,
            drag_dx,
            drag_dy,
        } => vector_editor(points, *selected, *drag_dx, *drag_dy),
        InteractivePortRequest::Amo { state, activate } => amo(*state, *activate),
    }
}

fn frame(
    effect: InteractiveEffect,
    progress: u16,
    intent: Option<InteractiveIntent>,
) -> InteractiveFrame {
    InteractiveFrame {
        effect,
        samples: Vec::new(),
        progress_per_mille: progress.min(1_000),
        intent,
    }
}
fn push(out: &mut InteractiveFrame, sample: InteractiveSample) -> Result<(), InteractiveError> {
    if out.samples.len() >= MAX_SAMPLES {
        return Err(InteractiveError::OverCapacity);
    }
    out.samples.push(sample);
    Ok(())
}
fn check_size(width: u16, height: u16) -> Result<(), InteractiveError> {
    if width == 0 || height == 0 || width > 4_096 || height > 4_096 {
        Err(InteractiveError::InvalidGeometry)
    } else {
        Ok(())
    }
}
fn normalize(value: f64) -> u16 {
    (value.clamp(0.0, 1.0) * 1_000.0).round() as u16
}

fn liquid_ui(
    cards: &[CardGeometry],
    softness: u16,
    pointer_x: i32,
    pointer_y: i32,
    _context: InteractiveContext,
) -> Result<InteractiveFrame, InteractiveError> {
    if cards.is_empty() || cards.len() > 64 || softness > 1_000 {
        return Err(InteractiveError::OverCapacity);
    }
    if cards.iter().any(|card| {
        card.width == 0 || card.height == 0 || card.width > 4_096 || card.height > 4_096
    }) {
        return Err(InteractiveError::InvalidGeometry);
    }
    if cards.iter().any(|card| {
        card.x.unsigned_abs() > MAX_COORDINATE || card.y.unsigned_abs() > MAX_COORDINATE
    }) || pointer_x.unsigned_abs() > MAX_COORDINATE
        || pointer_y.unsigned_abs() > MAX_COORDINATE
    {
        return Err(InteractiveError::InvalidGeometry);
    }
    let mut out = frame(
        InteractiveEffect::LiquidUi,
        1_000,
        Some(InteractiveIntent::ProposeChange),
    );
    for (index, card) in cards.iter().enumerate() {
        push(
            &mut out,
            InteractiveSample {
                x: card.x + i32::from(card.width) / 2,
                y: card.y + i32::from(card.height) / 2,
                value: normalize(
                    1.0 - (f64::from(pointer_x - card.x).abs() / f64::from(card.width)).min(1.0),
                ),
                alpha: 1_000,
            },
        )?;
        for other in cards.iter().skip(index + 1) {
            let dx = f64::from(
                card.x + i32::from(card.width) / 2 - other.x - i32::from(other.width) / 2,
            );
            let dy = f64::from(
                card.y + i32::from(card.height) / 2 - other.y - i32::from(other.height) / 2,
            );
            let reach = f64::from(softness) / 1_000.0 * 128.0 + 1.0;
            let join = (1.0 - (dx * dx + dy * dy).sqrt() / reach).clamp(0.0, 1.0);
            if join > 0.0 {
                push(
                    &mut out,
                    InteractiveSample {
                        x: (f64::from(card.x + other.x) / 2.0).round() as i32,
                        y: (f64::from(card.y + other.y) / 2.0).round() as i32,
                        value: normalize(join),
                        alpha: normalize(join),
                    },
                )?;
            }
        }
    }
    let _ = pointer_y;
    Ok(out)
}

fn squircle(
    width: u16,
    height: u16,
    exponent: u16,
    radius: u16,
    segments: u16,
) -> Result<InteractiveFrame, InteractiveError> {
    check_size(width, height)?;
    if exponent < 100
        || exponent > 8_000
        || radius == 0
        || radius > width.min(height) / 2
        || segments < 4
        || segments > 512
    {
        return Err(InteractiveError::InvalidGeometry);
    }
    let mut out = frame(InteractiveEffect::Squircle, 1_000, None);
    let n = f64::from(exponent) / 1_000.0;
    let rx = f64::from(width - radius) / 2.0;
    let ry = f64::from(height - radius) / 2.0;
    for i in 0..segments {
        let a = f64::from(i) / f64::from(segments) * std::f64::consts::TAU;
        let ca = a.cos();
        let sa = a.sin();
        let x = f64::from(width) / 2.0 + rx * ca.signum() * ca.abs().powf(2.0 / n);
        let y = f64::from(height) / 2.0 + ry * sa.signum() * sa.abs().powf(2.0 / n);
        push(
            &mut out,
            InteractiveSample {
                x: x.round() as i32,
                y: y.round() as i32,
                value: normalize((ca.abs() + sa.abs()) / 2.0),
                alpha: 1_000,
            },
        )?;
    }
    Ok(out)
}

fn cursors(
    mode: PointerMode,
    px: i32,
    py: i32,
    tx: i32,
    ty: i32,
) -> Result<InteractiveFrame, InteractiveError> {
    if px.unsigned_abs() > 16_384
        || py.unsigned_abs() > 16_384
        || tx.unsigned_abs() > 16_384
        || ty.unsigned_abs() > 16_384
    {
        return Err(InteractiveError::InvalidGeometry);
    }
    let value = match mode {
        PointerMode::Default => 100,
        PointerMode::Crosshair => 500,
        PointerMode::Magnetic => 800,
        PointerMode::Hidden => 0,
    };
    let mut out = frame(
        InteractiveEffect::Cursors,
        1_000,
        if mode == PointerMode::Hidden {
            Some(InteractiveIntent::Unsupported)
        } else {
            None
        },
    );
    if mode != PointerMode::Hidden {
        push(
            &mut out,
            InteractiveSample {
                x: px,
                y: py,
                value,
                alpha: 1_000,
            },
        )?;
        push(
            &mut out,
            InteractiveSample {
                x: tx,
                y: ty,
                value,
                alpha: 700,
            },
        )?;
    }
    Ok(out)
}

fn typer(
    graphemes: u16,
    widths: &[u16],
    progress: u16,
    context: InteractiveContext,
) -> Result<InteractiveFrame, InteractiveError> {
    if graphemes == 0 || graphemes > 4_096 || progress > 1_000 {
        return Err(InteractiveError::OverCapacity);
    }
    if widths.len() != usize::from(graphemes)
        || widths.iter().any(|width| *width == 0 || *width > 256)
    {
        return Err(InteractiveError::InvalidGeometry);
    }
    let progress = if context.reduced_motion {
        1_000
    } else {
        progress
    };
    let mut out = frame(InteractiveEffect::Typer, progress, None);
    let visible = ((u32::from(graphemes) * u32::from(progress)) / 1_000) as usize;
    let mut x = 0_i32;
    for (index, width) in widths.iter().enumerate() {
        if index >= visible {
            break;
        }
        push(
            &mut out,
            InteractiveSample {
                x,
                y: 0,
                value: 1_000,
                alpha: 1_000,
            },
        )?;
        x += i32::from(*width);
    }
    Ok(out)
}

fn color_depth(
    preset: ColorDepthPreset,
    pressed: bool,
    focused: bool,
) -> Result<InteractiveFrame, InteractiveError> {
    let base: u16 = match preset {
        ColorDepthPreset::Flat => 250,
        ColorDepthPreset::Lifted => 650,
        ColorDepthPreset::Pressed => 400,
        ColorDepthPreset::Glass => 800,
    };
    let value = base
        .saturating_add(if pressed { 100 } else { 0 })
        .saturating_add(if focused { 50 } else { 0 })
        .min(1_000);
    let mut out = frame(InteractiveEffect::ColorDepth, 1_000, None);
    push(
        &mut out,
        InteractiveSample {
            x: 0,
            y: 0,
            value,
            alpha: if focused { 1_000 } else { 700 },
        },
    )?;
    Ok(out)
}

fn ghosty_reveal(
    width: u16,
    height: u16,
    direction: RevealDirection,
    softness: u16,
    progress: u16,
) -> Result<InteractiveFrame, InteractiveError> {
    check_size(width, height)?;
    if softness > 1_000 || progress > 1_000 {
        return Err(InteractiveError::InvalidGeometry);
    }
    let mut out = frame(InteractiveEffect::GhostyReveal, progress, None);
    let p = f64::from(progress) / 1_000.0;
    let soft = (f64::from(softness) / 1_000.0 * 0.3).max(0.001);
    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            let t = match direction {
                RevealDirection::LeftToRight => f64::from(x) / f64::from(width),
                RevealDirection::RightToLeft => 1.0 - f64::from(x) / f64::from(width),
                RevealDirection::TopToBottom => f64::from(y) / f64::from(height),
                RevealDirection::BottomToTop => 1.0 - f64::from(y) / f64::from(height),
            };
            // The soft band (width 2 * soft, centred on the leading edge) sweeps
            // from fully before t = 0 at progress 0 to fully past t = 1 at
            // progress 1, so nothing shows at 0 and everything is opaque at 1.
            let alpha = ((p * (1.0 + 2.0 * soft) - t) / (2.0 * soft)).clamp(0.0, 1.0);
            if alpha > 0.0 {
                push(
                    &mut out,
                    InteractiveSample {
                        x: i32::from(x),
                        y: i32::from(y),
                        value: normalize(alpha),
                        alpha: normalize(alpha),
                    },
                )?;
            }
        }
    }
    Ok(out)
}

fn dia_gradient(
    bars: &[GradientBar],
    curve: u16,
    blur: u16,
    progress: u16,
) -> Result<InteractiveFrame, InteractiveError> {
    if bars.is_empty() || bars.len() > 128 || curve > 1_000 || blur > 256 || progress > 1_000 {
        return Err(InteractiveError::OverCapacity);
    }
    let mut out = frame(InteractiveEffect::DiaGradient, progress, None);
    let p = f64::from(progress) / 1_000.0;
    for (index, bar) in bars.iter().enumerate() {
        if bar.start_per_mille > bar.end_per_mille
            || bar.end_per_mille > 1_000
            || bar.value_per_mille > 1_000
        {
            return Err(InteractiveError::InvalidGeometry);
        }
        let center =
            (f64::from(bar.start_per_mille) + f64::from(bar.end_per_mille)) * 0.5 / 1_000.0;
        let curve = 1.0 + f64::from(curve) / 1_000.0 * 3.0;
        let value =
            (center.powf(curve) * p * f64::from(bar.value_per_mille) / 1_000.0).clamp(0.0, 1.0);
        push(
            &mut out,
            InteractiveSample {
                x: index as i32,
                y: (center * 1_000.0) as i32,
                value: normalize(value),
                alpha: normalize((value + f64::from(blur) / 256.0 * 0.2).min(1.0)),
            },
        )?;
    }
    Ok(out)
}

fn vector_editor(
    points: &[ControlPoint],
    selected: Option<u16>,
    dx: i32,
    dy: i32,
) -> Result<InteractiveFrame, InteractiveError> {
    if points.len() < 2
        || points.len() > 4_096
        || selected.is_some_and(|index| usize::from(index) >= points.len())
    {
        return Err(InteractiveError::OverCapacity);
    }
    if points.iter().any(|point| {
        point.x.unsigned_abs() > MAX_COORDINATE || point.y.unsigned_abs() > MAX_COORDINATE
    }) {
        return Err(InteractiveError::InvalidGeometry);
    }
    // The dragged handle must stay inside the bound the input points obey.
    let in_bounds = |value: i32, delta: i32| {
        value
            .checked_add(delta)
            .is_some_and(|moved| moved.unsigned_abs() <= MAX_COORDINATE)
    };
    if let Some(index) = selected
        && !(in_bounds(points[usize::from(index)].x, dx)
            && in_bounds(points[usize::from(index)].y, dy))
    {
        return Err(InteractiveError::InvalidGeometry);
    }
    let mut out = frame(
        InteractiveEffect::VectorEditor,
        1_000,
        selected.map(|_| InteractiveIntent::ProposeChange),
    );
    // The dragged handle moves first, so its segment's midpoint must be taken from where the
    // handle is now, not from where it was.
    let moved: Vec<(i32, i32)> = points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let dragged = selected == Some(index as u16);
            (
                point.x + if dragged { dx } else { 0 },
                point.y + if dragged { dy } else { 0 },
            )
        })
        .collect();
    for (index, (x, y)) in moved.iter().copied().enumerate() {
        let selected = selected == Some(index as u16);
        push(
            &mut out,
            InteractiveSample {
                x,
                y,
                value: if selected { 1_000 } else { 700 },
                alpha: 1_000,
            },
        )?;
    }
    for pair in moved.windows(2) {
        push(
            &mut out,
            InteractiveSample {
                x: (pair[0].0 + pair[1].0) / 2,
                y: (pair[0].1 + pair[1].1) / 2,
                value: 400,
                alpha: 800,
            },
        )?;
    }
    Ok(out)
}

fn amo(state: AmoState, activate: bool) -> Result<InteractiveFrame, InteractiveError> {
    let mut out = frame(InteractiveEffect::Amo, 1_000, None);
    let visible = state.poster_available || state.media_authorized;
    let intent = if activate {
        if !state.media_authorized {
            Some(InteractiveIntent::Unsupported)
        } else if state.playing {
            Some(InteractiveIntent::RequestPause)
        } else {
            Some(InteractiveIntent::RequestPlay)
        }
    } else {
        None
    };
    out.intent = intent;
    push(
        &mut out,
        InteractiveSample {
            x: 0,
            y: 0,
            value: if visible { 900 } else { 300 },
            alpha: if visible { 1_000 } else { 500 },
        },
    )?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn context() -> InteractiveContext {
        InteractiveContext {
            revision: 4,
            expected_revision: 4,
            elapsed_millis: 16,
            reduced_motion: false,
        }
    }

    #[test]
    fn all_interactive_effects_project_defining_behavior() {
        let requests = [
            InteractivePortRequest::LiquidUi {
                cards: vec![
                    CardGeometry {
                        x: 0,
                        y: 0,
                        width: 20,
                        height: 20,
                    },
                    CardGeometry {
                        x: 24,
                        y: 0,
                        width: 20,
                        height: 20,
                    },
                ],
                softness_per_mille: 500,
                pointer_x: 3,
                pointer_y: 3,
            },
            InteractivePortRequest::Squircle {
                width: 40,
                height: 20,
                exponent_per_mille: 400,
                radius: 4,
                segments: 16,
            },
            InteractivePortRequest::Cursors {
                mode: PointerMode::Magnetic,
                pointer_x: 1,
                pointer_y: 2,
                target_x: 3,
                target_y: 4,
            },
            InteractivePortRequest::Typer {
                grapheme_count: 8,
                grapheme_widths: vec![1; 8],
                progress_per_mille: 500,
            },
            InteractivePortRequest::ColorDepth {
                preset: ColorDepthPreset::Glass,
                pressed: true,
                focused: true,
            },
            InteractivePortRequest::GhostyReveal {
                width: 32,
                height: 16,
                direction: RevealDirection::LeftToRight,
                softness_per_mille: 200,
                progress_per_mille: 500,
            },
            InteractivePortRequest::DiaGradient {
                bars: vec![GradientBar {
                    start_per_mille: 0,
                    end_per_mille: 500,
                    value_per_mille: 800,
                }],
                curve_per_mille: 500,
                blur: 4,
                progress_per_mille: 500,
            },
            InteractivePortRequest::VectorEditor {
                points: vec![ControlPoint { x: 0, y: 0 }, ControlPoint { x: 10, y: 10 }],
                selected: Some(1),
                drag_dx: 2,
                drag_dy: 3,
            },
            InteractivePortRequest::Amo {
                state: AmoState {
                    hovered: true,
                    focused: true,
                    playing: false,
                    poster_available: true,
                    media_authorized: true,
                },
                activate: true,
            },
        ];
        for request in requests {
            let a = project(&request, context()).unwrap();
            let b = project(&request, context()).unwrap();
            assert_eq!(a, b);
            assert!(!a.samples.is_empty());
        }
    }

    #[test]
    fn stale_interactive_projection_is_rejected() {
        let request = InteractivePortRequest::Cursors {
            mode: PointerMode::Default,
            pointer_x: 0,
            pointer_y: 0,
            target_x: 0,
            target_y: 0,
        };
        let mut c = context();
        c.expected_revision = 3;
        assert_eq!(project(&request, c), Err(InteractiveError::StaleSnapshot));
    }

    #[test]
    fn amo_projection_preserves_application_media_authority() {
        let request = InteractivePortRequest::Amo {
            state: AmoState {
                hovered: true,
                focused: true,
                playing: true,
                poster_available: true,
                media_authorized: true,
            },
            activate: true,
        };
        let frame = project(&request, context()).unwrap();
        assert_eq!(frame.intent, Some(InteractiveIntent::RequestPause));
    }

    #[test]
    fn extreme_card_pointer_and_drag_values_are_rejected_not_overflowed() {
        let liquid = |card_x: i32, pointer_x: i32| InteractivePortRequest::LiquidUi {
            cards: vec![CardGeometry {
                x: card_x,
                y: 0,
                width: 2,
                height: 2,
            }],
            softness_per_mille: 500,
            pointer_x,
            pointer_y: 0,
        };
        let drag = |dx: i32| InteractivePortRequest::VectorEditor {
            points: vec![
                ControlPoint { x: 16_384, y: 0 },
                ControlPoint { x: 0, y: 0 },
            ],
            selected: Some(0),
            drag_dx: dx,
            drag_dy: 0,
        };

        for request in [
            liquid(i32::MAX, 0),
            liquid(i32::MIN, 0),
            liquid(0, i32::MIN),
            drag(i32::MAX),
            drag(1),
        ] {
            assert_eq!(
                project(&request, context()),
                Err(InteractiveError::InvalidGeometry),
                "{request:?}"
            );
        }
        assert!(project(&liquid(16_384, -16_384), context()).is_ok());
        assert!(project(&drag(-16_384), context()).is_ok());
    }

    #[test]
    fn ghosty_reveal_is_empty_at_zero_and_fully_opaque_at_full_progress() {
        for direction in [
            RevealDirection::LeftToRight,
            RevealDirection::RightToLeft,
            RevealDirection::TopToBottom,
            RevealDirection::BottomToTop,
        ] {
            let at = |progress_per_mille: u16| {
                let request = InteractivePortRequest::GhostyReveal {
                    width: 64,
                    height: 32,
                    direction,
                    softness_per_mille: 200,
                    progress_per_mille,
                };
                project(&request, context()).unwrap()
            };

            assert!(at(0).samples.is_empty(), "{direction:?} at 0");
            let full = at(1_000);
            assert_eq!(full.samples.len(), 16 * 8, "{direction:?} at 1000");
            assert!(
                full.samples.iter().all(|sample| sample.alpha == 1_000),
                "{direction:?} at 1000"
            );
        }
    }

    #[test]
    fn a_dragged_vector_handle_moves_the_midpoint_of_its_segment() {
        let request = InteractivePortRequest::VectorEditor {
            points: vec![ControlPoint { x: 0, y: 0 }, ControlPoint { x: 10, y: 10 }],
            selected: Some(1),
            drag_dx: 2,
            drag_dy: 3,
        };

        let frame = project(&request, context()).unwrap();
        let at = |x: i32, y: i32| {
            frame
                .samples
                .iter()
                .any(|sample| sample.x == x && sample.y == y)
        };

        // The handle moved to (12, 13), so its segment now runs (0, 0)..(12, 13).
        assert!(at(12, 13), "the handle itself: {:?}", frame.samples);
        assert!(at(6, 6), "the moved midpoint: {:?}", frame.samples);
        assert!(!at(5, 5), "the midpoint stayed at the old place");
    }
}
