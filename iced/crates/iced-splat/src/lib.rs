//! Iced splat view.
//!
//! Rasterizes through `splat-core` and hands the RGBA pixels to Iced's image
//! handle, which the pinned tiny-skia renderer already supports. The camera
//! type is the shared [`splat_core::orbit::OrbitCamera`], so Ratatui, Iced and
//! Dioxus consume the same clamped state and typed input messages.
//!
//! # GPU decision (#31)
//!
//! Option A: keep the `ibaryshnikov/iced@1296490` pin (wgpu 27) and write our
//! own instanced-quad WGSL pipeline behind an opt-in `gpu` feature. That needs
//! `iced/wgpu` and a lockfile entry for the wgpu 27 graph, which this offline
//! workspace does not carry; the shader widget therefore stays out of the
//! crate until the lockfile is refreshed on a network-enabled host. The CPU
//! path below is the required tiny-skia fallback and works in the headless
//! snapshot harness.

use iced::widget::image::{Handle, Image};
use splat_core::{
    Camera, RenderOptions, SH_MAX_DEGREE, SplatError, SplatScene, Viewport, render_scene,
};

pub use splat_core::orbit::{
    OrbitCamera, OrbitCamera as Orbit, SplatCameraInput, SplatCameraInput as CameraInput,
};

/// Opt-in wgpu 27 shader pipelines, packed from the same camera projection as
/// the CPU raster.
#[cfg(feature = "gpu")]
pub mod gpu;

/// The GPU shader path compiled into this build, if any.
///
/// The crate currently ships only the CPU tiny-skia fallback. This function is
/// a receipt: it returns `None` so a caller cannot claim a GPU render. It
/// becomes `Some("wgpu-27")` only when the opt-in shader widget is actually
/// compiled and tested.
#[must_use]
pub const fn gpu_path() -> Option<&'static str> {
    #[cfg(feature = "gpu")]
    {
        Some(gpu::gpu_path())
    }
    #[cfg(not(feature = "gpu"))]
    {
        None
    }
}

/// Highest spherical-harmonics degree the CPU fallback evaluates.
#[must_use]
pub const fn sh_degree_supported() -> u8 {
    SH_MAX_DEGREE
}

/// Rasterizes `scene` into an Iced RGBA image handle.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn render_handle(
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
) -> Result<Handle, SplatError> {
    render_handle_with_options(scene, camera, width, height, &RenderOptions::default())
}

/// Rasterizes `scene` with explicit render options, including LOD and SH caps.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn render_handle_with_options(
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
    options: &RenderOptions,
) -> Result<Handle, SplatError> {
    let image = render_scene(scene, camera, Viewport::new(width, height), options)?;
    Ok(Handle::from_rgba(
        image.width(),
        image.height(),
        image.into_raw(),
    ))
}

/// Rasterizes `scene` through an orbit camera's projection into a handle.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn render_orbit_handle(
    scene: &SplatScene,
    orbit: &OrbitCamera,
    width: u32,
    height: u32,
) -> Result<Handle, SplatError> {
    render_handle(scene, &orbit.camera(), width, height)
}

/// Rasterizes `scene` into a ready-to-mount Iced image widget.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn splat_image(
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
) -> Result<Image, SplatError> {
    Ok(iced::widget::image(render_handle(
        scene, camera, width, height,
    )?))
}

/// Cached CPU splat frame that re-rasterizes only when typed camera input
/// changes the orbit or the viewport size.
#[derive(Debug)]
pub struct SplatView {
    scene: SplatScene,
    orbit: OrbitCamera,
    width: u32,
    height: u32,
    options: RenderOptions,
    handle: Handle,
    renders: u64,
}

impl SplatView {
    /// Rasterizes the initial frame.
    ///
    /// # Errors
    ///
    /// Returns a typed error for empty or oversized viewports and degenerate
    /// cameras.
    pub fn new(
        scene: SplatScene,
        orbit: OrbitCamera,
        width: u32,
        height: u32,
    ) -> Result<Self, SplatError> {
        Self::new_with_options(scene, orbit, width, height, RenderOptions::default())
    }

    /// Rasterizes the initial frame with explicit render options.
    ///
    /// # Errors
    ///
    /// Returns a typed error for empty or oversized viewports and degenerate
    /// cameras.
    pub fn new_with_options(
        scene: SplatScene,
        orbit: OrbitCamera,
        width: u32,
        height: u32,
        options: RenderOptions,
    ) -> Result<Self, SplatError> {
        let handle = render_handle_with_options(&scene, &orbit.camera(), width, height, &options)?;
        Ok(Self {
            scene,
            orbit,
            width,
            height,
            options,
            handle,
            renders: 1,
        })
    }

    /// Applies typed camera input, re-rasterizing only when the orbit moved.
    ///
    /// # Errors
    ///
    /// Propagates raster errors; the previous frame is retained on failure.
    pub fn apply(&mut self, input: SplatCameraInput) -> Result<bool, SplatError> {
        if !self.orbit.apply(input) {
            return Ok(false);
        }
        self.rerender()?;
        Ok(true)
    }

    /// Replaces the size and re-rasterizes.
    ///
    /// # Errors
    ///
    /// Propagates raster errors; the previous frame is retained on failure.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), SplatError> {
        if width == self.width && height == self.height {
            return Ok(());
        }
        let handle = render_handle_with_options(
            &self.scene,
            &self.orbit.camera(),
            width,
            height,
            &self.options,
        )?;
        self.width = width;
        self.height = height;
        self.handle = handle;
        self.renders += 1;
        Ok(())
    }

    /// The current image handle.
    #[must_use]
    pub fn handle(&self) -> &Handle {
        &self.handle
    }

    /// A ready-to-mount Iced image widget for the current frame.
    #[must_use]
    pub fn image(&self) -> Image {
        iced::widget::image(self.handle.clone())
    }

    /// Number of completed rasterizations.
    #[must_use]
    pub const fn renders(&self) -> u64 {
        self.renders
    }

    /// The current orbit state.
    #[must_use]
    pub const fn orbit(&self) -> &OrbitCamera {
        &self.orbit
    }

    /// The rendered scene.
    #[must_use]
    pub const fn scene(&self) -> &SplatScene {
        &self.scene
    }

    /// The render options used for every frame.
    #[must_use]
    pub const fn options(&self) -> &RenderOptions {
        &self.options
    }

    fn rerender(&mut self) -> Result<(), SplatError> {
        let handle = render_handle_with_options(
            &self.scene,
            &self.orbit.camera(),
            self.width,
            self.height,
            &self.options,
        )?;
        self.handle = handle;
        self.renders += 1;
        Ok(())
    }
}
