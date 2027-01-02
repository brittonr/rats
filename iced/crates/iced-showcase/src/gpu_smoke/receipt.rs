//! Receipt data models, validation, environment label, and JSON file I/O for GPU smoke runs.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{
    GPU_SMOKE_SCHEMA, GPU_SMOKE_SPLATS, GPU_SMOKE_TIMING_SAMPLES, INITIAL_SIZE, RESIZE_RESTORED,
    RESIZE_SMALL,
};

/// Adapter identity the compositor reported through `iced::system::information`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterIdentity {
    /// Graphics backend, for example `Vulkan` or `tiny-skia`.
    pub backend: String,
    /// Adapter model, for example the RADV device name.
    pub adapter: String,
}

/// Redraw interval statistics in microseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameIntervals {
    /// Intervals sampled.
    pub samples: u32,
    /// Median interval.
    pub p50_us: u64,
    /// 95th percentile interval.
    pub p95_us: u64,
    /// Shortest interval.
    pub min_us: u64,
    /// Longest interval.
    pub max_us: u64,
}

impl FrameIntervals {
    /// Summarizes sampled microseconds; returns `None` for an empty sample.
    #[must_use]
    pub fn from_samples(mut samples: Vec<u64>) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        samples.sort_unstable();
        let index = |percent: usize| {
            samples
                .len()
                .saturating_mul(percent)
                .div_ceil(100)
                .saturating_sub(1)
                .min(samples.len().saturating_sub(1))
        };
        Some(Self {
            samples: u32::try_from(samples.len()).unwrap_or(u32::MAX),
            p50_us: samples[index(50)],
            p95_us: samples[index(95)],
            min_us: samples[0],
            max_us: samples[samples.len() - 1],
        })
    }
}

/// In-process device-loss recovery evidence for the production splat pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceLossEvidence {
    /// Drill result, `pass` when both devices drew covered pixels.
    pub result: String,
    /// Scope of the proof. It is a fresh-device rebuild on the same adapter,
    /// not an injected loss of the Iced compositor's own device.
    pub scope: String,
    /// Adapter the drill ran on.
    pub adapter: String,
    /// Graphics backend the drill ran on.
    pub backend: String,
    /// Covered pixels from the first device before it was destroyed.
    pub first_coverage: u64,
    /// Covered pixels from the replacement device.
    pub recovered_coverage: u64,
}

/// One checked windowed GPU smoke receipt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpuSmokeReceipt {
    /// Receipt schema.
    pub schema: String,
    /// `pass` or `fail`.
    pub status: String,
    /// Last reached stage.
    pub stage: String,
    /// Cargo target triple.
    pub target: String,
    /// Pinned Iced release.
    pub iced_version: String,
    /// Opt-in renderer path.
    pub gpu_path: String,
    /// Window path the run took, `x11` or `wayland`.
    pub window_backend: String,
    /// Present mode the compositor used, from `ICED_PRESENT_MODE` or the default.
    pub present_mode: String,
    /// Adapter identity reported by the compositor.
    pub graphics: Option<AdapterIdentity>,
    /// Initial logical window size.
    pub initial_size: (f32, f32),
    /// Logical sizes the run observed after asking for a resize.
    pub observed_sizes: Vec<(f32, f32)>,
    /// Gaussians requested by the fixture.
    pub splats: u32,
    /// Gaussians packed into the current primitive.
    pub packed_gaussians: u32,
    /// Primitive packs on the UI thread.
    pub packs: u64,
    /// Completed worker sorts.
    pub worker_sorts: u64,
    /// Camera changes accepted by the production renderer.
    pub camera_changes: u64,
    /// Whether both orbit inputs moved the camera.
    pub orbit_applied: bool,
    /// Whether both zoom inputs moved the camera.
    pub zoom_applied: bool,
    /// Whether both requested resizes were observed and repacked.
    pub resize_applied: bool,
    /// GPU draws the Iced shader backend executed.
    pub draws: u64,
    /// Device-loss drill evidence.
    pub device_loss: Option<DeviceLossEvidence>,
    /// Windowed redraw interval statistics.
    pub frame_intervals: Option<FrameIntervals>,
    /// How the run ended.
    pub exit_reason: String,
    /// Failure diagnostic.
    pub diagnostic: Option<String>,
}

impl GpuSmokeReceipt {
    /// Builds a fail-closed receipt for a run that never reached the sequence.
    #[must_use]
    pub fn failed(
        stage: &str,
        diagnostic: impl Into<String>,
        present_mode: impl Into<String>,
    ) -> Self {
        Self {
            schema: GPU_SMOKE_SCHEMA.to_string(),
            status: "fail".to_string(),
            stage: stage.to_string(),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            gpu_path: iced_splat::gpu_path().unwrap_or("none").to_string(),
            window_backend: "none".to_string(),
            present_mode: present_mode.into(),
            graphics: None,
            initial_size: INITIAL_SIZE,
            observed_sizes: Vec::new(),
            splats: u32::try_from(GPU_SMOKE_SPLATS).unwrap_or(u32::MAX),
            packed_gaussians: 0,
            packs: 0,
            worker_sorts: 0,
            camera_changes: 0,
            orbit_applied: false,
            zoom_applied: false,
            resize_applied: false,
            draws: 0,
            device_loss: None,
            frame_intervals: None,
            exit_reason: "gpu-smoke-failed".to_string(),
            diagnostic: Some(diagnostic.into()),
        }
    }
}

/// Present mode the compositor was configured with, as a receipt label.
#[must_use]
pub fn present_mode_label() -> String {
    std::env::var("ICED_PRESENT_MODE").unwrap_or_else(|_| "auto-vsync".to_string())
}

pub(super) fn close_to(observed: (f32, f32), requested: (f32, f32)) -> bool {
    (observed.0 - requested.0).abs() < 1.0 && (observed.1 - requested.1).abs() < 1.0
}

/// Validates a GPU smoke receipt's structure and pass claims.
#[must_use]
pub fn validate_gpu_smoke_receipt(receipt: &GpuSmokeReceipt) -> Vec<String> {
    let mut issues = Vec::new();
    if receipt.schema != GPU_SMOKE_SCHEMA {
        issues.push("schema is not iced.gpu-smoke.v1".to_string());
    }
    if receipt.target != crate::TARGET_TRIPLE || receipt.iced_version != crate::ICED_VERSION {
        issues.push("target or Iced release differs from the pinned build".to_string());
    }
    if receipt.gpu_path != "wgpu-27" {
        issues.push("gpu_path does not name the opt-in wgpu 27 path".to_string());
    }
    if receipt.status == "pass" && !matches!(receipt.window_backend.as_str(), "x11" | "wayland") {
        issues.push("window_backend is not x11 or wayland".to_string());
    }
    match receipt.status.as_str() {
        "pass" => validate_passing_receipt(receipt, &mut issues),
        "fail" => {
            if receipt
                .diagnostic
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty()
            {
                issues.push("failing receipt has no diagnostic".to_string());
            }
        }
        other => issues.push(format!("status {other} is not pass or fail")),
    }
    issues
}

fn validate_passing_receipt(receipt: &GpuSmokeReceipt, issues: &mut Vec<String>) {
    if receipt.stage != "complete" || receipt.exit_reason != "gpu-smoke-complete" {
        issues.push("passing receipt did not reach the complete stage".to_string());
    }
    if receipt.diagnostic.is_some() {
        issues.push("passing receipt carries a diagnostic".to_string());
    }
    if !receipt.orbit_applied || !receipt.zoom_applied {
        issues.push("passing receipt lacks an accepted orbit or zoom".to_string());
    }
    if !receipt.resize_applied || receipt.observed_sizes.len() < 2 {
        issues.push("passing receipt did not observe both resizes".to_string());
    }
    let small_index = receipt
        .observed_sizes
        .iter()
        .position(|&(width, height)| close_to((width, height), RESIZE_SMALL));
    let restored_after_small = small_index.is_some_and(|index| {
        receipt
            .observed_sizes
            .get(index + 1..)
            .is_some_and(|later| {
                later
                    .iter()
                    .any(|&(width, height)| close_to((width, height), RESIZE_RESTORED))
            })
    });
    if small_index.is_none() || !restored_after_small {
        issues.push(
            "passing receipt did not observe the requested small then restored sizes".to_string(),
        );
    }
    if receipt.draws == 0 {
        issues.push("passing receipt has no GPU draw".to_string());
    }
    match &receipt.graphics {
        Some(graphics) if graphics.backend != "tiny-skia" && graphics.adapter != "CPU" => {}
        _ => issues.push("passing receipt lacks a non-tiny-skia adapter identity".to_string()),
    }
    match &receipt.device_loss {
        Some(evidence)
            if evidence.result == "pass"
                && evidence.first_coverage > 0
                && evidence.recovered_coverage > 0 => {}
        _ => issues.push("passing receipt lacks device-loss recovery".to_string()),
    }
    match &receipt.frame_intervals {
        Some(intervals)
            if intervals.samples >= u32::try_from(GPU_SMOKE_TIMING_SAMPLES).unwrap_or(60)
                && intervals.p50_us > 0 => {}
        _ => issues.push("passing receipt lacks frame intervals".to_string()),
    }
    if receipt.packed_gaussians == 0 {
        issues.push("passing receipt packed no Gaussians".to_string());
    }
}

/// Writes one canonical JSON GPU receipt.
///
/// # Errors
///
/// Returns filesystem or JSON serialization failures.
pub fn write_gpu_smoke_receipt(
    path: impl AsRef<Path>,
    receipt: &GpuSmokeReceipt,
) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(receipt).map_err(|error| error.to_string())?;
    let mut content = bytes;
    content.push(b'\n');
    std::fs::write(path, content).map_err(|error| error.to_string())
}

/// Reads one JSON GPU receipt.
///
/// # Errors
///
/// Returns filesystem or JSON decoding failures.
pub fn read_gpu_smoke_receipt(path: impl AsRef<Path>) -> Result<GpuSmokeReceipt, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}
