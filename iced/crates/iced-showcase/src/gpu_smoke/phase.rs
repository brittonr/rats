//! Per-stage payload enum for deterministic GPU smoke runs.

use std::time::Instant;

use super::receipt::{AdapterIdentity, DeviceLossEvidence};
use super::state::GpuStage;

/// Partial evidence preserved when a GPU smoke run fails mid-sequence.
#[derive(Debug, Clone)]
pub(super) struct FailedGpuEvidence {
    pub(super) reached_stage: GpuStage,
    pub(super) failed_stage: String,
    pub(super) diagnostic: String,
    pub(super) graphics: Option<AdapterIdentity>,
    pub(super) orbit_applied: bool,
    pub(super) zoom_applied: bool,
    pub(super) resize_applied: bool,
    pub(super) device_loss: Option<DeviceLossEvidence>,
    pub(super) intervals: Vec<u64>,
}

pub(super) struct ReceiptPhaseParts {
    pub(super) status: &'static str,
    pub(super) stage: String,
    pub(super) graphics: Option<AdapterIdentity>,
    pub(super) orbit_applied: bool,
    pub(super) zoom_applied: bool,
    pub(super) resize_applied: bool,
    pub(super) device_loss: Option<DeviceLossEvidence>,
    pub(super) intervals: Vec<u64>,
    pub(super) exit_reason: &'static str,
    pub(super) diagnostic: Option<String>,
}

/// Per-stage payload enum making illegal GPU smoke state combinations unrepresentable.
#[derive(Debug)]
pub(super) enum GpuRunPhase {
    WaitingAdapter,
    Warmup {
        graphics: AdapterIdentity,
        frames: u32,
    },
    Orbit {
        graphics: AdapterIdentity,
        steps: u8,
        applied: bool,
    },
    Zoom {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        steps: u8,
        applied: bool,
    },
    ResizeSmall {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        zoom_applied: bool,
        wait_frames: u32,
    },
    ResizeBack {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        zoom_applied: bool,
        wait_frames: u32,
    },
    Drill {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        zoom_applied: bool,
        resize_applied: bool,
    },
    Timing {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        zoom_applied: bool,
        resize_applied: bool,
        device_loss: DeviceLossEvidence,
        last_frame: Option<Instant>,
        intervals: Vec<u64>,
    },
    Complete {
        graphics: AdapterIdentity,
        orbit_applied: bool,
        zoom_applied: bool,
        resize_applied: bool,
        device_loss: DeviceLossEvidence,
        intervals: Vec<u64>,
    },
    Failed(Box<FailedGpuEvidence>),
}

impl GpuRunPhase {
    pub(super) const fn stage(&self) -> GpuStage {
        match self {
            Self::WaitingAdapter => GpuStage::WaitingAdapter,
            Self::Warmup { .. } => GpuStage::Warmup,
            Self::Orbit { .. } => GpuStage::Orbit,
            Self::Zoom { .. } => GpuStage::Zoom,
            Self::ResizeSmall { .. } => GpuStage::ResizeSmall,
            Self::ResizeBack { .. } => GpuStage::ResizeBack,
            Self::Drill { .. } => GpuStage::Drill,
            Self::Timing { .. } => GpuStage::Timing,
            Self::Complete { .. } => GpuStage::Complete,
            Self::Failed(evidence) => evidence.reached_stage,
        }
    }

    pub(super) fn graphics(&self) -> Option<&AdapterIdentity> {
        match self {
            Self::WaitingAdapter => None,
            Self::Warmup { graphics, .. }
            | Self::Orbit { graphics, .. }
            | Self::Zoom { graphics, .. }
            | Self::ResizeSmall { graphics, .. }
            | Self::ResizeBack { graphics, .. }
            | Self::Drill { graphics, .. }
            | Self::Timing { graphics, .. }
            | Self::Complete { graphics, .. } => Some(graphics),
            Self::Failed(evidence) => evidence.graphics.as_ref(),
        }
    }

    pub(super) fn receipt_parts(&self) -> ReceiptPhaseParts {
        let mut parts = ReceiptPhaseParts {
            status: "fail",
            stage: self.stage().label().to_string(),
            graphics: self.graphics().cloned(),
            orbit_applied: false,
            zoom_applied: false,
            resize_applied: false,
            device_loss: None,
            intervals: Vec::new(),
            exit_reason: "gpu-smoke-failed",
            diagnostic: None,
        };
        match self {
            Self::WaitingAdapter | Self::Warmup { .. } => {}
            Self::Orbit { applied, .. } => {
                parts.orbit_applied = *applied;
            }
            Self::Zoom {
                orbit_applied,
                applied,
                ..
            } => {
                parts.orbit_applied = *orbit_applied;
                parts.zoom_applied = *applied;
            }
            Self::ResizeSmall {
                orbit_applied,
                zoom_applied,
                ..
            }
            | Self::ResizeBack {
                orbit_applied,
                zoom_applied,
                ..
            } => {
                parts.orbit_applied = *orbit_applied;
                parts.zoom_applied = *zoom_applied;
            }
            Self::Drill {
                orbit_applied,
                zoom_applied,
                resize_applied,
                ..
            } => {
                parts.orbit_applied = *orbit_applied;
                parts.zoom_applied = *zoom_applied;
                parts.resize_applied = *resize_applied;
            }
            Self::Timing {
                orbit_applied,
                zoom_applied,
                resize_applied,
                device_loss,
                intervals,
                ..
            } => {
                parts.orbit_applied = *orbit_applied;
                parts.zoom_applied = *zoom_applied;
                parts.resize_applied = *resize_applied;
                parts.device_loss = Some(device_loss.clone());
                parts.intervals = intervals.clone();
            }
            Self::Complete {
                orbit_applied,
                zoom_applied,
                resize_applied,
                device_loss,
                intervals,
                ..
            } => {
                parts.status = "pass";
                parts.orbit_applied = *orbit_applied;
                parts.zoom_applied = *zoom_applied;
                parts.resize_applied = *resize_applied;
                parts.device_loss = Some(device_loss.clone());
                parts.intervals = intervals.clone();
                parts.exit_reason = "gpu-smoke-complete";
            }
            Self::Failed(evidence) => {
                parts.stage = evidence.failed_stage.clone();
                parts.orbit_applied = evidence.orbit_applied;
                parts.zoom_applied = evidence.zoom_applied;
                parts.resize_applied = evidence.resize_applied;
                parts.device_loss = evidence.device_loss.clone();
                parts.intervals = evidence.intervals.clone();
                parts.diagnostic = Some(evidence.diagnostic.clone());
            }
        }
        parts
    }

    pub(super) fn into_failed(self, failed_stage: String, diagnostic: String) -> Self {
        if let Self::Failed(existing) = self {
            return Self::Failed(existing);
        }
        let reached_stage = self.stage();
        let parts = self.receipt_parts();
        Self::Failed(Box::new(FailedGpuEvidence {
            reached_stage,
            failed_stage,
            diagnostic,
            graphics: parts.graphics,
            orbit_applied: parts.orbit_applied,
            zoom_applied: parts.zoom_applied,
            resize_applied: parts.resize_applied,
            device_loss: parts.device_loss,
            intervals: parts.intervals,
        }))
    }
}
