//! Iced-showcase mount for the opt-in wgpu splat widget.
//!
//! Built only with the `splat-gpu` feature, because the `shader` widget needs
//! Iced's wgpu renderer. The scene is the deterministic `gaussian_cloud`
//! fixture; arrow keys orbit, `+`/`-` zoom and `r` resets. The camera update
//! only posts depth keys to the sort worker; the rebuilt primitive is picked
//! up on a later frame.

use std::sync::Arc;

use iced::widget::{column, text};
use iced::{Element, Fill, Length};
use iced_splat::gpu::{SplatPrimitive, SplatProgram, SplatRenderer};
use splat_core::SplatCameraInput;
use splat_core::fixture;
use splat_core::orbit::OrbitCamera;

const VIEW_HEIGHT: f32 = 420.0;
const SCENE_SEED: u64 = 7;
const SCENE_COUNT: usize = 120_000;

/// Camera and worker state for the mounted widget.
pub struct SplatDemo {
    renderer: SplatRenderer,
    primitive: Arc<SplatPrimitive>,
    camera_changes: u64,
}

impl SplatDemo {
    /// Builds the fixture renderer, or `None` when the scene cannot pack.
    #[must_use]
    pub fn new() -> Option<Self> {
        Self::with_count(SCENE_SEED, SCENE_COUNT, 900, 420)
    }

    /// Builds a renderer for `count` fixture Gaussians at a physical viewport.
    #[must_use]
    pub fn with_count(seed: u64, count: usize, width: u32, height: u32) -> Option<Self> {
        let scene = fixture::gaussian_cloud(seed, count);
        let renderer = SplatRenderer::new(scene, OrbitCamera::default(), width, height).ok()?;
        let primitive = renderer.primitive();
        Some(Self {
            renderer,
            primitive,
            camera_changes: 0,
        })
    }

    /// Applies one typed camera input; returns whether the camera moved.
    pub fn apply(&mut self, input: SplatCameraInput) -> bool {
        let moved = self.renderer.apply(input).unwrap_or(false);
        if moved {
            self.camera_changes = self.camera_changes.saturating_add(1);
        }
        moved
    }

    /// Applies a key press if it is a splat control.
    pub fn handle_key(&mut self, key: iced::keyboard::Key) -> bool {
        use iced::keyboard::Key;
        let input = match key.as_ref() {
            Key::Named(iced::keyboard::key::Named::ArrowLeft) => {
                Some(SplatCameraInput::Orbit { yaw_delta: -0.08, pitch_delta: 0.0 })
            }
            Key::Named(iced::keyboard::key::Named::ArrowRight) => {
                Some(SplatCameraInput::Orbit { yaw_delta: 0.08, pitch_delta: 0.0 })
            }
            Key::Named(iced::keyboard::key::Named::ArrowUp) => {
                Some(SplatCameraInput::Orbit { yaw_delta: 0.0, pitch_delta: 0.08 })
            }
            Key::Named(iced::keyboard::key::Named::ArrowDown) => {
                Some(SplatCameraInput::Orbit { yaw_delta: 0.0, pitch_delta: -0.08 })
            }
            Key::Character("+") | Key::Character("=") => {
                Some(SplatCameraInput::Zoom { factor: 0.9 })
            }
            Key::Character("-") | Key::Character("_") => {
                Some(SplatCameraInput::Zoom { factor: 1.1 })
            }
            Key::Character("r") | Key::Character("R") => Some(SplatCameraInput::Reset),
            _ => None,
        };
        match input {
            Some(input) => self.apply(input),
            None => false,
        }
    }

    /// Takes a finished worker sort and swaps in the rebuilt primitive.
    pub fn poll(&mut self) -> bool {
        if !self.renderer.poll().unwrap_or(false) {
            return false;
        }
        self.primitive = self.renderer.primitive();
        true
    }

    /// Repacks for a new physical viewport; returns whether the size changed.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        match self.renderer.resize(width, height) {
            Ok(changed) => {
                if changed {
                    self.primitive = self.renderer.primitive();
                }
                changed
            }
            Err(_) => false,
        }
    }

    /// GPU draws the Iced shader backend executed for every primitive revision.
    #[must_use]
    pub fn draws(&self) -> u64 {
        self.renderer.draws()
    }

    /// Renderer counters for a receipt.
    #[must_use]
    pub fn stats(&self) -> iced_splat::gpu::RendererStats {
        self.renderer.stats()
    }

    /// Packed Gaussian count of the current primitive.
    #[must_use]
    pub fn packed_gaussians(&self) -> u32 {
        self.primitive.stats().gaussians
    }

    /// Number of accepted camera changes.
    #[must_use]
    pub fn camera_changes(&self) -> u64 {
        self.camera_changes
    }

    /// The mounted shader widget.
    #[must_use]
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let stats = iced_splat::gpu::SplatRenderer::stats(&self.renderer);
        column![
            text(format!(
                "splat: {} gaussians · {} packs · {} worker sorts · {} camera changes · sort-pending={}",
                self.primitive.stats().gaussians,
                stats.packs,
                stats.worker_sorts,
                self.camera_changes,
                stats.sort_pending
            ))
            .size(13),
            iced::widget::shader(SplatProgram::<Message>::new(Arc::clone(&self.primitive)))
                .width(Fill)
                .height(Length::Fixed(VIEW_HEIGHT)),
        ]
        .spacing(6)
        .into()
    }

    /// Whether the last submitted sort is still running.
    #[must_use]
    pub fn sort_pending(&self) -> bool {
        self.renderer.stats().sort_pending
    }
}
