//! Bounded windowed evidence for the opt-in wgpu splat widget.
//!
//! Built only with the `splat-gpu` feature. A run mounts the 1M-Gaussian
//! fixture in a real Iced window, orbits and zooms through the production
//! [`crate::splat::SplatDemo`], asks the window manager for two resizes,
//! executes a device loss drill on the same adapter, and then samples the
//! windowed redraw cadence while the shader widget draws every frame. Every
//! field in the receipt is measured by the run; nothing is copied from the
//! headless tests.

use std::future::Future;

mod phase;
mod receipt;
mod state;
#[cfg(test)]
mod tests;

pub use receipt::{
    AdapterIdentity, DeviceLossEvidence, FrameIntervals, GpuSmokeReceipt, present_mode_label,
    read_gpu_smoke_receipt, validate_gpu_smoke_receipt, write_gpu_smoke_receipt,
};
pub use state::{GpuFrameAction, GpuSmokeRun, GpuStage};

/// Checked GPU smoke receipt schema.
pub const GPU_SMOKE_SCHEMA: &str = "iced.gpu-smoke.v1";
/// Gaussians mounted by the bounded GPU smoke.
pub const GPU_SMOKE_SPLATS: usize = 1_000_000;
/// Redraw intervals sampled for the frame-time cell.
pub const GPU_SMOKE_TIMING_SAMPLES: usize = 60;
/// Frames drawn before the scripted camera inputs start.
pub(crate) const WARMUP_FRAMES: u32 = 3;
/// Frames allowed for each requested resize to be observed.
pub(crate) const RESIZE_FRAME_BUDGET: u32 = 300;
/// Frames between repeated resize requests while a compositor holds a tiled size.
pub(crate) const RESIZE_RETRY_FRAMES: u32 = 30;
/// Initial window size in logical pixels.
pub const INITIAL_SIZE: (f32, f32) = (900.0, 650.0);
/// First requested resize in logical pixels.
pub const RESIZE_SMALL: (f32, f32) = (700.0, 520.0);
/// Second requested resize in logical pixels.
pub const RESIZE_RESTORED: (f32, f32) = (900.0, 650.0);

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
        use iced::wgpu;
        use iced::widget::shader::{Pipeline, Primitive};
        use iced_splat::gpu::{Globals, SplatBuffers, SplatPipeline, SplatPrimitive};

        let (width, height) = (64_u32, 64_u32);
        let sorted =
            splat_core::sort_scene(&self.scene, &self.camera).map_err(|e| e.to_string())?;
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
    use std::task::{Context, Poll, Waker};

    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}
