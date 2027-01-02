//! Deterministic windowed GPU smoke state machine and stage progression.

use std::time::Instant;

use crate::splat::SplatDemo;

use super::phase::{FailedGpuEvidence, GpuRunPhase};
use super::receipt::{
    AdapterIdentity, DeviceLossEvidence, FrameIntervals, GpuSmokeReceipt, close_to,
};
use super::{
    GPU_SMOKE_SCHEMA, GPU_SMOKE_SPLATS, GPU_SMOKE_TIMING_SAMPLES, INITIAL_SIZE,
    RESIZE_FRAME_BUDGET, RESIZE_RESTORED, RESIZE_RETRY_FRAMES, RESIZE_SMALL, WARMUP_FRAMES,
};

/// One action the application must perform for the current frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GpuFrameAction {
    /// Nothing to do yet.
    Wait,
    /// Apply one orbit input through the production renderer.
    Orbit { yaw_delta: f32, pitch_delta: f32 },
    /// Apply one zoom input through the production renderer.
    Zoom { factor: f32 },
    /// Ask the window manager for a logical size.
    Resize { width: f32, height: f32 },
    /// Execute the device-loss drill.
    Drill,
    /// Request another frame so the next interval can be sampled.
    Redraw,
    /// Write the receipt and exit.
    Finish,
}

/// Ordered stages of the bounded GPU smoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuStage {
    /// Waiting for the compositor's adapter identity.
    WaitingAdapter,
    /// Drawing the first frames.
    Warmup,
    /// Applying the two orbit inputs.
    Orbit,
    /// Applying the two zoom inputs.
    Zoom,
    /// Waiting for the first requested resize.
    ResizeSmall,
    /// Waiting for the restored resize.
    ResizeBack,
    /// Running the device-loss drill.
    Drill,
    /// Sampling windowed redraw intervals.
    Timing,
    /// The bounded sequence completed.
    Complete,
}

impl GpuStage {
    /// Stable receipt label for the stage.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::WaitingAdapter => "graphics-adapter",
            Self::Warmup => "initial-render",
            Self::Orbit => "orbit",
            Self::Zoom => "zoom",
            Self::ResizeSmall | Self::ResizeBack => "resize",
            Self::Drill => "device-loss",
            Self::Timing => "frame-intervals",
            Self::Complete => "complete",
        }
    }
}

/// Deterministic windowed GPU smoke state machine.
///
/// The application feeds every redraw timestamp and every observed resize; the
/// returned action is the only way the run makes progress, so a stalled stage
/// is visible in the receipt instead of being guessed.
#[derive(Debug)]
pub struct GpuSmokeRun {
    phase: GpuRunPhase,
    observed_sizes: Vec<(f32, f32)>,
}

impl Default for GpuSmokeRun {
    fn default() -> Self {
        Self::new()
    }
}

impl GpuSmokeRun {
    /// Starts the bounded sequence.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            phase: GpuRunPhase::WaitingAdapter,
            observed_sizes: Vec::new(),
        }
    }

    /// Records the compositor's adapter identity.
    pub fn set_graphics(&mut self, graphics: AdapterIdentity) {
        if !matches!(self.phase, GpuRunPhase::WaitingAdapter) {
            return;
        }
        if let Some((failed_stage, diagnostic)) = tiny_skia_failure(&graphics) {
            self.phase = GpuRunPhase::Failed(Box::new(FailedGpuEvidence {
                reached_stage: GpuStage::Warmup,
                failed_stage,
                diagnostic,
                graphics: Some(graphics),
                orbit_applied: false,
                zoom_applied: false,
                resize_applied: false,
                device_loss: None,
                intervals: Vec::new(),
            }));
        } else {
            self.phase = GpuRunPhase::Warmup {
                graphics,
                frames: 0,
            };
        }
    }

    /// Records a logical size observed from a native resize event.
    pub fn observe_resize(&mut self, width: f32, height: f32) {
        if self.observed_sizes.last() != Some(&(width, height)) {
            self.observed_sizes.push((width, height));
        }
        let next = match std::mem::replace(&mut self.phase, GpuRunPhase::WaitingAdapter) {
            GpuRunPhase::ResizeSmall {
                graphics,
                orbit_applied,
                zoom_applied,
                ..
            } if close_to((width, height), RESIZE_SMALL) => GpuRunPhase::ResizeBack {
                graphics,
                orbit_applied,
                zoom_applied,
                wait_frames: 0,
            },
            GpuRunPhase::ResizeBack {
                graphics,
                orbit_applied,
                zoom_applied,
                ..
            } if close_to((width, height), RESIZE_RESTORED) => GpuRunPhase::Drill {
                graphics,
                orbit_applied,
                zoom_applied,
                resize_applied: true,
            },
            other => other,
        };
        self.phase = next;
    }

    /// Records whether the production renderer accepted the two orbit inputs.
    pub fn record_orbit(&mut self, moved: bool) {
        match &mut self.phase {
            GpuRunPhase::Orbit { applied, .. } => *applied |= moved,
            GpuRunPhase::Zoom { orbit_applied, .. } => *orbit_applied |= moved,
            _ => {}
        }
    }

    /// Records whether the production renderer accepted the two zoom inputs.
    pub fn record_zoom(&mut self, moved: bool) {
        match &mut self.phase {
            GpuRunPhase::Zoom { applied, .. } => *applied |= moved,
            GpuRunPhase::ResizeSmall { zoom_applied, .. } => *zoom_applied |= moved,
            _ => {}
        }
    }

    /// Records the device-loss drill result.
    pub fn record_device_loss(&mut self, evidence: DeviceLossEvidence) {
        let phase = std::mem::replace(&mut self.phase, GpuRunPhase::WaitingAdapter);
        self.phase = match phase {
            GpuRunPhase::Drill {
                graphics,
                orbit_applied,
                zoom_applied,
                resize_applied,
            } => {
                if evidence.result == "pass" {
                    GpuRunPhase::Timing {
                        graphics,
                        orbit_applied,
                        zoom_applied,
                        resize_applied,
                        device_loss: evidence,
                        last_frame: None,
                        intervals: Vec::with_capacity(GPU_SMOKE_TIMING_SAMPLES),
                    }
                } else {
                    GpuRunPhase::Drill {
                        graphics,
                        orbit_applied,
                        zoom_applied,
                        resize_applied,
                    }
                    .into_failed(
                        "device-loss".to_string(),
                        "the replacement device did not draw the scene".to_string(),
                    )
                }
            }
            other => other,
        };
    }

    /// Records a failed stage so the receipt names it instead of claiming a pass.
    pub fn fail(&mut self, stage: GpuStage, diagnostic: impl Into<String>) {
        let phase = std::mem::replace(&mut self.phase, GpuRunPhase::WaitingAdapter);
        self.phase = phase.into_failed(stage.label().to_string(), diagnostic.into());
    }

    /// Current stage.
    #[must_use]
    pub const fn stage(&self) -> GpuStage {
        self.phase.stage()
    }

    /// Observed logical sizes.
    #[must_use]
    pub fn observed_sizes(&self) -> &[(f32, f32)] {
        &self.observed_sizes
    }

    /// Adapter label for the mounted view, once the compositor reported it.
    #[must_use]
    pub fn graphics_label(&self) -> Option<String> {
        self.phase
            .graphics()
            .map(|graphics| format!("{}/{}", graphics.adapter, graphics.backend))
    }

    /// Advances on one redraw timestamp and returns the next application action.
    pub fn on_frame(&mut self, at: Instant) -> GpuFrameAction {
        let phase = std::mem::replace(&mut self.phase, GpuRunPhase::WaitingAdapter);
        let (next_phase, action) = advance_phase(phase, at);
        self.phase = next_phase;
        action
    }

    /// Builds the receipt from the state machine and live renderer counters.
    #[must_use]
    pub fn receipt(
        &self,
        splat: &SplatDemo,
        window_backend: &str,
        present_mode: &str,
    ) -> GpuSmokeReceipt {
        let stats = splat.stats();
        let parts = self.phase.receipt_parts();
        GpuSmokeReceipt {
            schema: GPU_SMOKE_SCHEMA.to_string(),
            status: parts.status.to_string(),
            stage: parts.stage,
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            gpu_path: iced_splat::gpu_path().unwrap_or("none").to_string(),
            window_backend: window_backend.to_string(),
            present_mode: present_mode.to_string(),
            graphics: parts.graphics,
            initial_size: INITIAL_SIZE,
            observed_sizes: self.observed_sizes.clone(),
            splats: u32::try_from(GPU_SMOKE_SPLATS).unwrap_or(u32::MAX),
            packed_gaussians: splat.packed_gaussians(),
            packs: stats.packs,
            worker_sorts: stats.worker_sorts,
            camera_changes: splat.camera_changes(),
            orbit_applied: parts.orbit_applied,
            zoom_applied: parts.zoom_applied,
            resize_applied: parts.resize_applied,
            draws: splat.draws(),
            device_loss: parts.device_loss,
            frame_intervals: FrameIntervals::from_samples(parts.intervals),
            exit_reason: parts.exit_reason.to_string(),
            diagnostic: parts.diagnostic,
        }
    }
}

fn advance_phase(phase: GpuRunPhase, at: Instant) -> (GpuRunPhase, GpuFrameAction) {
    match phase {
        GpuRunPhase::Failed(evidence) => (GpuRunPhase::Failed(evidence), GpuFrameAction::Finish),
        GpuRunPhase::WaitingAdapter => (GpuRunPhase::WaitingAdapter, GpuFrameAction::Redraw),
        GpuRunPhase::Warmup { graphics, frames } => {
            let next_frames = frames.saturating_add(1);
            let next = if next_frames >= WARMUP_FRAMES {
                GpuRunPhase::Orbit {
                    graphics,
                    steps: 0,
                    applied: false,
                }
            } else {
                GpuRunPhase::Warmup {
                    graphics,
                    frames: next_frames,
                }
            };
            (next, GpuFrameAction::Redraw)
        }
        GpuRunPhase::Orbit {
            graphics,
            steps,
            applied,
        } => {
            let yaw_delta = if steps == 0 { -0.08 } else { 0.08 };
            let action = GpuFrameAction::Orbit {
                yaw_delta,
                pitch_delta: 0.0,
            };
            let next_steps = steps.saturating_add(1);
            let next = if next_steps >= 2 {
                GpuRunPhase::Zoom {
                    graphics,
                    orbit_applied: applied,
                    steps: 0,
                    applied: false,
                }
            } else {
                GpuRunPhase::Orbit {
                    graphics,
                    steps: next_steps,
                    applied,
                }
            };
            (next, action)
        }
        GpuRunPhase::Zoom {
            graphics,
            orbit_applied,
            steps,
            applied,
        } => {
            let action = GpuFrameAction::Zoom {
                factor: if steps == 0 { 0.9 } else { 1.1 },
            };
            let next_steps = steps.saturating_add(1);
            let next = if next_steps >= 2 {
                GpuRunPhase::ResizeSmall {
                    graphics,
                    orbit_applied,
                    zoom_applied: applied,
                    wait_frames: 0,
                }
            } else {
                GpuRunPhase::Zoom {
                    graphics,
                    orbit_applied,
                    steps: next_steps,
                    applied,
                }
            };
            (next, action)
        }
        GpuRunPhase::ResizeSmall {
            graphics,
            orbit_applied,
            zoom_applied,
            wait_frames,
        } => advance_resize(
            GpuRunPhase::ResizeSmall {
                graphics,
                orbit_applied,
                zoom_applied,
                wait_frames: wait_frames.saturating_add(1),
            },
            wait_frames.saturating_add(1),
            RESIZE_SMALL,
            GpuStage::ResizeSmall,
            "the window manager did not report the requested small size",
        ),
        GpuRunPhase::ResizeBack {
            graphics,
            orbit_applied,
            zoom_applied,
            wait_frames,
        } => advance_resize(
            GpuRunPhase::ResizeBack {
                graphics,
                orbit_applied,
                zoom_applied,
                wait_frames: wait_frames.saturating_add(1),
            },
            wait_frames.saturating_add(1),
            RESIZE_RESTORED,
            GpuStage::ResizeBack,
            "the window manager did not report the restored size",
        ),
        GpuRunPhase::Drill { .. } => (phase, GpuFrameAction::Drill),
        GpuRunPhase::Timing {
            graphics,
            orbit_applied,
            zoom_applied,
            resize_applied,
            device_loss,
            mut last_frame,
            mut intervals,
        } => {
            if let Some(previous) = last_frame.replace(at) {
                let delta = at.saturating_duration_since(previous);
                intervals.push(u64::try_from(delta.as_micros()).unwrap_or(u64::MAX));
            }
            if intervals.len() >= GPU_SMOKE_TIMING_SAMPLES {
                (
                    GpuRunPhase::Complete {
                        graphics,
                        orbit_applied,
                        zoom_applied,
                        resize_applied,
                        device_loss,
                        intervals,
                    },
                    GpuFrameAction::Finish,
                )
            } else {
                (
                    GpuRunPhase::Timing {
                        graphics,
                        orbit_applied,
                        zoom_applied,
                        resize_applied,
                        device_loss,
                        last_frame,
                        intervals,
                    },
                    GpuFrameAction::Redraw,
                )
            }
        }
        GpuRunPhase::Complete { .. } => (phase, GpuFrameAction::Finish),
    }
}

fn advance_resize(
    next_phase: GpuRunPhase,
    next_frames: u32,
    target_size: (f32, f32),
    stage: GpuStage,
    timeout_diagnostic: &str,
) -> (GpuRunPhase, GpuFrameAction) {
    if next_frames == 1 || next_frames.is_multiple_of(RESIZE_RETRY_FRAMES) {
        (
            next_phase,
            GpuFrameAction::Resize {
                width: target_size.0,
                height: target_size.1,
            },
        )
    } else if next_frames > RESIZE_FRAME_BUDGET {
        (
            next_phase.into_failed(stage.label().to_string(), timeout_diagnostic.to_string()),
            GpuFrameAction::Finish,
        )
    } else {
        (next_phase, GpuFrameAction::Redraw)
    }
}

fn tiny_skia_failure(graphics: &AdapterIdentity) -> Option<(String, String)> {
    if graphics.backend == "tiny-skia" || graphics.adapter == "CPU" {
        Some((
            "graphics-adapter".to_string(),
            format!(
                "the run selected the {} renderer ({}), not the opt-in wgpu path",
                graphics.backend, graphics.adapter
            ),
        ))
    } else {
        None
    }
}
