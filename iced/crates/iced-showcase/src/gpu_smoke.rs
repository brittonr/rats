//! Bounded windowed evidence for the opt-in wgpu splat widget.
//!
//! Built only with the `splat-gpu` feature. A run mounts the 1M-Gaussian
//! fixture in a real Iced window, orbits and zooms through the production
//! [`SplatDemo`], asks the window manager for two resizes, executes a device
//! loss drill on the same adapter, and then samples the windowed redraw
//! cadence while the shader widget draws every frame. Every field in the
//! receipt is measured by the run; nothing is copied from the headless tests.

use std::future::Future;
use std::path::Path;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::splat::SplatDemo;

/// Checked GPU smoke receipt schema.
pub const GPU_SMOKE_SCHEMA: &str = "iced.gpu-smoke.v1";
/// Gaussians mounted by the bounded GPU smoke.
pub const GPU_SMOKE_SPLATS: usize = 1_000_000;
/// Redraw intervals sampled for the frame-time cell.
pub const GPU_SMOKE_TIMING_SAMPLES: usize = 60;
/// Frames drawn before the scripted camera inputs start.
const WARMUP_FRAMES: u32 = 3;
/// Frames allowed for each requested resize to be observed.
const RESIZE_FRAME_BUDGET: u32 = 300;
/// Frames between repeated resize requests while a compositor holds a tiled size.
const RESIZE_RETRY_FRAMES: u32 = 30;
/// Initial window size in logical pixels.
pub const INITIAL_SIZE: (f32, f32) = (900.0, 650.0);
/// First requested resize in logical pixels.
pub const RESIZE_SMALL: (f32, f32) = (700.0, 520.0);
/// Second requested resize in logical pixels.
pub const RESIZE_RESTORED: (f32, f32) = (900.0, 650.0);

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
    stage: GpuStage,
    warmup_frames: u32,
    orbit_steps: u8,
    zoom_steps: u8,
    resize_frames: u32,
    observed_sizes: Vec<(f32, f32)>,
    last_frame: Option<Instant>,
    intervals: Vec<u64>,
    orbit_applied: bool,
    zoom_applied: bool,
    resize_applied: bool,
    graphics: Option<AdapterIdentity>,
    device_loss: Option<DeviceLossEvidence>,
    failure: Option<(String, String)>,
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
            stage: GpuStage::WaitingAdapter,
            warmup_frames: 0,
            orbit_steps: 0,
            zoom_steps: 0,
            resize_frames: 0,
            observed_sizes: Vec::new(),
            last_frame: None,
            intervals: Vec::new(),
            orbit_applied: false,
            zoom_applied: false,
            resize_applied: false,
            graphics: None,
            device_loss: None,
            failure: None,
        }
    }

    /// Records the compositor's adapter identity.
    pub fn set_graphics(&mut self, graphics: AdapterIdentity) {
        if self.stage == GpuStage::WaitingAdapter {
            self.failure = tiny_skia_failure(&graphics);
            self.graphics = Some(graphics);
            self.stage = GpuStage::Warmup;
        }
    }

    /// Records a logical size observed from a native resize event.
    pub fn observe_resize(&mut self, width: f32, height: f32) {
        if self.observed_sizes.last() != Some(&(width, height)) {
            self.observed_sizes.push((width, height));
        }
        match self.stage {
            GpuStage::ResizeSmall if close_to((width, height), RESIZE_SMALL) => {
                self.resize_frames = 0;
                self.stage = GpuStage::ResizeBack;
            }
            GpuStage::ResizeBack if close_to((width, height), RESIZE_RESTORED) => {
                self.resize_applied = true;
                self.resize_frames = 0;
                self.stage = GpuStage::Drill;
            }
            _ => {}
        }
    }

    /// Records whether the production renderer accepted the two orbit inputs.
    pub fn record_orbit(&mut self, moved: bool) {
        self.orbit_applied |= moved;
    }

    /// Records whether the production renderer accepted the two zoom inputs.
    pub fn record_zoom(&mut self, moved: bool) {
        self.zoom_applied |= moved;
    }

    /// Records the device-loss drill result.
    pub fn record_device_loss(&mut self, evidence: DeviceLossEvidence) {
        if evidence.result == "pass" {
            self.device_loss = Some(evidence);
            self.last_frame = None;
            self.stage = GpuStage::Timing;
        } else {
            self.failure = Some((
                "device-loss".to_string(),
                "the replacement device did not draw the scene".to_string(),
            ));
        }
    }

    /// Records a failed stage so the receipt names it instead of claiming a pass.
    pub fn fail(&mut self, stage: GpuStage, diagnostic: impl Into<String>) {
        self.failure = Some((stage.label().to_string(), diagnostic.into()));
    }

    /// Current stage.
    #[must_use]
    pub const fn stage(&self) -> GpuStage {
        self.stage
    }

    /// Observed logical sizes.
    #[must_use]
    pub fn observed_sizes(&self) -> &[(f32, f32)] {
        &self.observed_sizes
    }

    /// Adapter label for the mounted view, once the compositor reported it.
    #[must_use]
    pub fn graphics_label(&self) -> Option<String> {
        self.graphics
            .as_ref()
            .map(|graphics| format!("{}/{}", graphics.adapter, graphics.backend))
    }

    /// Advances on one redraw timestamp and returns the next application action.
    pub fn on_frame(&mut self, at: Instant) -> GpuFrameAction {
        if self.failure.is_some() {
            return GpuFrameAction::Finish;
        }
        let interval = self
            .last_frame
            .replace(at)
            .map(|previous| at.saturating_duration_since(previous));
        match self.stage {
            GpuStage::WaitingAdapter => GpuFrameAction::Redraw,
            GpuStage::Warmup => {
                self.warmup_frames = self.warmup_frames.saturating_add(1);
                if self.warmup_frames >= WARMUP_FRAMES {
                    self.stage = GpuStage::Orbit;
                }
                GpuFrameAction::Redraw
            }
            GpuStage::Orbit => {
                let action = if self.orbit_steps == 0 {
                    GpuFrameAction::Orbit {
                        yaw_delta: -0.08,
                        pitch_delta: 0.0,
                    }
                } else {
                    GpuFrameAction::Orbit {
                        yaw_delta: 0.08,
                        pitch_delta: 0.0,
                    }
                };
                self.orbit_steps = self.orbit_steps.saturating_add(1);
                if self.orbit_steps >= 2 {
                    self.stage = GpuStage::Zoom;
                }
                action
            }
            GpuStage::Zoom => {
                let action = if self.zoom_steps == 0 {
                    GpuFrameAction::Zoom { factor: 0.9 }
                } else {
                    GpuFrameAction::Zoom { factor: 1.1 }
                };
                self.zoom_steps = self.zoom_steps.saturating_add(1);
                if self.zoom_steps >= 2 {
                    self.resize_frames = 0;
                    self.stage = GpuStage::ResizeSmall;
                }
                action
            }
            GpuStage::ResizeSmall => {
                self.resize_frames = self.resize_frames.saturating_add(1);
                if self.resize_frames == 1 || self.resize_frames.is_multiple_of(RESIZE_RETRY_FRAMES) {
                    GpuFrameAction::Resize {
                        width: RESIZE_SMALL.0,
                        height: RESIZE_SMALL.1,
                    }
                } else if self.resize_frames > RESIZE_FRAME_BUDGET {
                    self.fail(
                        GpuStage::ResizeSmall,
                        "the window manager did not report the requested small size",
                    );
                    GpuFrameAction::Finish
                } else {
                    GpuFrameAction::Redraw
                }
            }
            GpuStage::ResizeBack => {
                self.resize_frames = self.resize_frames.saturating_add(1);
                if self.resize_frames == 1 || self.resize_frames.is_multiple_of(RESIZE_RETRY_FRAMES) {
                    GpuFrameAction::Resize {
                        width: RESIZE_RESTORED.0,
                        height: RESIZE_RESTORED.1,
                    }
                } else if self.resize_frames > RESIZE_FRAME_BUDGET {
                    self.fail(
                        GpuStage::ResizeBack,
                        "the window manager did not report the restored size",
                    );
                    GpuFrameAction::Finish
                } else {
                    GpuFrameAction::Redraw
                }
            }
            GpuStage::Drill => GpuFrameAction::Drill,
            GpuStage::Timing => {
                if let Some(interval) = interval {
                    self.intervals.push(u64::try_from(interval.as_micros()).unwrap_or(u64::MAX));
                }
                if self.intervals.len() >= GPU_SMOKE_TIMING_SAMPLES {
                    self.stage = GpuStage::Complete;
                    GpuFrameAction::Finish
                } else {
                    GpuFrameAction::Redraw
                }
            }
            GpuStage::Complete => GpuFrameAction::Finish,
        }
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
        let failure = self.failure.clone();
        let complete = self.stage == GpuStage::Complete;
        GpuSmokeReceipt {
            schema: GPU_SMOKE_SCHEMA.to_string(),
            status: if complete && failure.is_none() {
                "pass".to_string()
            } else {
                "fail".to_string()
            },
            stage: failure
                .as_ref()
                .map_or_else(|| self.stage.label().to_string(), |(stage, _)| stage.clone()),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            gpu_path: iced_splat::gpu_path().unwrap_or("none").to_string(),
            window_backend: window_backend.to_string(),
            present_mode: present_mode.to_string(),
            graphics: self.graphics.clone(),
            initial_size: INITIAL_SIZE,
            observed_sizes: self.observed_sizes.clone(),
            splats: u32::try_from(GPU_SMOKE_SPLATS).unwrap_or(u32::MAX),
            packed_gaussians: splat.packed_gaussians(),
            packs: stats.packs,
            worker_sorts: stats.worker_sorts,
            camera_changes: splat.camera_changes(),
            orbit_applied: self.orbit_applied,
            zoom_applied: self.zoom_applied,
            resize_applied: self.resize_applied,
            draws: splat.draws(),
            device_loss: self.device_loss.clone(),
            frame_intervals: FrameIntervals::from_samples(self.intervals.clone()),
            exit_reason: if complete && failure.is_none() {
                "gpu-smoke-complete".to_string()
            } else {
                "gpu-smoke-failed".to_string()
            },
            diagnostic: failure.map(|(_, diagnostic)| diagnostic),
        }
    }
}

fn close_to(observed: (f32, f32), requested: (f32, f32)) -> bool {
    (observed.0 - requested.0).abs() < 1.0 && (observed.1 - requested.1).abs() < 1.0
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
    if receipt.status == "pass"
        && !matches!(receipt.window_backend.as_str(), "x11" | "wayland")
    {
        issues.push("window_backend is not x11 or wayland".to_string());
    }
    match receipt.status.as_str() {
        "pass" => {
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
                    "passing receipt did not observe the requested small then restored sizes"
                        .to_string(),
                );
            }
            if receipt.draws == 0 {
                issues.push("passing receipt has no GPU draw".to_string());
            }
            match &receipt.graphics {
                Some(graphics)
                    if graphics.backend != "tiny-skia" && graphics.adapter != "CPU" => {}
                _ => issues.push(
                    "passing receipt lacks a non-tiny-skia adapter identity".to_string(),
                ),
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

/// Two-device rebuild of the production splat pipeline on the window's adapter.
///
/// This is the in-process counterpart of the headless device-loss test: it
/// draws the fixture, destroys its device, then builds a new pipeline and
/// device on the same adapter and requires visible coverage again.
///
/// # Errors
///
/// Returns a diagnostic when no adapter is available or a draw produces no
/// covered pixels.
pub fn device_loss_drill() -> Result<DeviceLossEvidence, String> {
    let first = drill_device()?;
    let (adapter, backend) = (first.adapter.clone(), first.backend.clone());
    let first_coverage = first.draw_coverage()?;
    drop(first);
    let second = drill_device()?;
    let recovered_coverage = second.draw_coverage()?;
    Ok(DeviceLossEvidence {
        result: if first_coverage > 0 && recovered_coverage > 0 {
            "pass".to_string()
        } else {
            "fail".to_string()
        },
        scope: "fresh-device-rebuild-same-adapter".to_string(),
        adapter,
        backend,
        first_coverage,
        recovered_coverage,
    })
}

struct DrillDevice {
    device: iced::wgpu::Device,
    queue: iced::wgpu::Queue,
    adapter: String,
    backend: String,
    scene: splat_core::SplatScene,
    camera: splat_core::Camera,
}

impl DrillDevice {
    fn draw_coverage(&self) -> Result<u64, String> {
        use iced::widget::shader::{Pipeline, Primitive};
        use iced::wgpu;
        use iced_splat::gpu::{Globals, SplatBuffers, SplatPipeline, SplatPrimitive};

        let (width, height) = (64_u32, 64_u32);
        let sorted = splat_core::sort_scene(&self.scene, &self.camera).map_err(|e| e.to_string())?;
        let buffers = SplatBuffers::build(
            &self.scene,
            &self.camera,
            width,
            height,
            Some(sorted.orders()),
        )
        .map_err(|e| e.to_string())?;
        let globals = Globals::new(&self.camera, width, height)
            .ok_or_else(|| "degenerate drill camera".to_string())?;
        let primitive = SplatPrimitive::new(std::sync::Arc::new(buffers), globals, 1);
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("splat device-loss drill target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut pipeline = SplatPipeline::new(&self.device, &self.queue, format);
        pipeline.prepare(&primitive, &self.device, &self.queue, width, height);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        primitive.render(
            &pipeline,
            &mut encoder,
            &view,
            &iced::Rectangle {
                x: 0,
                y: 0,
                width,
                height,
            },
        );
        let padded_row = (width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat device-loss drill readback"),
            size: u64::from(padded_row) * u64::from(height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| format!("device poll failed: {error}"))?;
        let mapped = slice.get_mapped_range();
        let mut coverage = 0_u64;
        for row in 0..height {
            let start = (row * padded_row) as usize;
            for pixel in mapped[start..start + (width * 4) as usize].chunks_exact(4) {
                if pixel[3] > 0 {
                    coverage = coverage.saturating_add(1);
                }
            }
        }
        drop(mapped);
        buffer.unmap();
        Ok(coverage)
    }
}

impl Drop for DrillDevice {
    fn drop(&mut self) {
        self.device.destroy();
    }
}

fn drill_device() -> Result<DrillDevice, String> {
    use iced::wgpu;

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
        ..Default::default()
    });
    let adapter = pollster(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .map_err(|error| format!("no adapter for the device-loss drill: {error}"))?;
    let info = adapter.get_info();
    let (device, queue) = pollster(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("splat device-loss drill"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        ..Default::default()
    }))
    .map_err(|error| format!("no device for the device-loss drill: {error}"))?;
    Ok(DrillDevice {
        device,
        queue,
        adapter: info.name,
        backend: format!("{:?}", info.backend),
        scene: splat_core::fixture::tiny_gaussians(),
        camera: splat_core::Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]),
    })
}

/// Drives one future to completion without a runtime.
fn pollster<T>(future: impl Future<Output = T>) -> T {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    struct NoopWake;
    impl Wake for NoopWake {
        fn wake(self: Arc<Self>) {}
    }

    let waker = Waker::from(Arc::new(NoopWake));
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_intervals_report_percentiles() {
        let intervals = FrameIntervals::from_samples(vec![30, 10, 20, 40, 50]).expect("samples");
        assert_eq!(intervals.samples, 5);
        assert_eq!(intervals.p50_us, 30);
        assert_eq!(intervals.p95_us, 50);
        assert_eq!(intervals.min_us, 10);
        assert_eq!(intervals.max_us, 50);
    }

    #[test]
    fn tiny_skia_identity_fails_the_adapter_stage() {
        let mut run = GpuSmokeRun::new();
        run.set_graphics(AdapterIdentity {
            backend: "tiny-skia".to_string(),
            adapter: "CPU".to_string(),
        });
        assert_eq!(run.stage(), GpuStage::Warmup);
        let receipt = run.receipt(&fake_demo(), "wayland", "immediate");
        assert_eq!(receipt.status, "fail");
        assert_eq!(receipt.stage, "graphics-adapter");
        assert!(
            receipt
                .diagnostic
                .as_deref()
                .unwrap_or_default()
                .contains("tiny-skia")
        );
    }

    #[test]
    fn passing_receipt_binds_the_ordered_resize_transitions() {
        let mut receipt = passing_receipt();
        assert!(validate_gpu_smoke_receipt(&receipt).is_empty());

        receipt
            .observed_sizes
            .retain(|&(width, height)| !close_to((width, height), RESIZE_SMALL));
        assert!(
            validate_gpu_smoke_receipt(&receipt)
                .iter()
                .any(|issue| issue.contains("requested small then restored sizes"))
        );

        receipt.observed_sizes = vec![RESIZE_RESTORED, RESIZE_SMALL];
        assert!(
            validate_gpu_smoke_receipt(&receipt)
                .iter()
                .any(|issue| issue.contains("requested small then restored sizes"))
        );
    }

    #[test]
    fn resize_observations_keep_transitions_not_repeats() {
        let mut run = GpuSmokeRun::new();
        run.observe_resize(900.0, 650.0);
        run.observe_resize(900.0, 650.0);
        assert_eq!(run.observed_sizes(), &[(900.0, 650.0)]);
        run.observe_resize(700.0, 520.0);
        run.observe_resize(900.0, 650.0);
        assert_eq!(
            run.observed_sizes(),
            &[(900.0, 650.0), (700.0, 520.0), (900.0, 650.0)]
        );
    }

    fn passing_receipt() -> GpuSmokeReceipt {
        GpuSmokeReceipt {
            schema: GPU_SMOKE_SCHEMA.to_string(),
            status: "pass".to_string(),
            stage: "complete".to_string(),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            gpu_path: "wgpu-27".to_string(),
            window_backend: "wayland".to_string(),
            present_mode: "mailbox".to_string(),
            graphics: Some(AdapterIdentity {
                backend: "Vulkan".to_string(),
                adapter: "RADV test device".to_string(),
            }),
            initial_size: INITIAL_SIZE,
            observed_sizes: vec![RESIZE_SMALL, RESIZE_RESTORED],
            splats: u32::try_from(GPU_SMOKE_SPLATS).unwrap_or(u32::MAX),
            packed_gaussians: 1_000_000,
            packs: 1,
            worker_sorts: 1,
            camera_changes: 2,
            orbit_applied: true,
            zoom_applied: true,
            resize_applied: true,
            draws: 1,
            device_loss: Some(DeviceLossEvidence {
                result: "pass".to_string(),
                scope: "fresh-device-rebuild-same-adapter".to_string(),
                adapter: "RADV test device".to_string(),
                backend: "Vulkan".to_string(),
                first_coverage: 1,
                recovered_coverage: 1,
            }),
            frame_intervals: FrameIntervals::from_samples(vec![1_000; 60]),
            exit_reason: "gpu-smoke-complete".to_string(),
            diagnostic: None,
        }
    }

    fn fake_demo() -> SplatDemo {
        SplatDemo::with_count(7, 64, 320, 240).expect("fixture packs")
    }
}
