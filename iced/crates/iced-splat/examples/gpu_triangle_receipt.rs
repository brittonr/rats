//! One local GPU frame observation for the opaque-mesh and soft-triangle
//! pipelines.
//!
//! Writes a `rats.splat-gpu-receipt.v1` receipt to stdout. Every sample draws
//! through the real `iced-splat` wgpu pipelines on the host adapter into an
//! offscreen target, waits for the GPU, and reads the pixels back. Fixtures are
//! generated in memory from fixed seeds.
//!
//! Usage:
//! `cargo run --offline -p iced-splat --features gpu --example gpu_triangle_receipt`
//!
//! The numbers are one local observation, not a performance budget. This does
//! not measure a windowed swapchain, a browser, the CPU pack on the widget
//! update path, or another adapter.

use std::future::Future;
use std::process::ExitCode;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::Instant;

use iced::wgpu;
use iced::widget::shader::Pipeline;
use iced_splat::gpu::{Globals, SplatBuffers, SplatPipeline, SplatPrimitive};
use splat_core::{Camera, RenderOptions, SplatScene, Viewport, fixture, render_scene, sort_scene};

const SCHEMA: &str = "rats.splat-gpu-receipt.v1";
const WARMUPS: usize = 2;
const SAMPLES: usize = 9;
const MESH_SEED: u64 = 3;
const MESH_GRID: u32 = 1001;
const MESH_TRIANGLES: usize = 2_000_000;
const SOFT_SEED: u64 = 11;
const SOFT_TRIANGLES: usize = 65_536;
const SOFT_WINDOW_FIXTURE: usize = 24;
const CORE_SMALL: (u32, u32) = (80, 48);
const CORE_LARGE: (u32, u32) = (400, 120);
const MESH_TOLERANCE: f32 = 20.0;
const SOFT_TOLERANCE: f32 = 32.0;

fn main() -> ExitCode {
    match run() {
        Ok(receipt) => {
            print!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("gpu_triangle_receipt: {error}");
            ExitCode::from(2)
        }
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    struct ThreadWake(std::thread::Thread);
    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(ThreadWake(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}

struct Device {
    device: wgpu::Device,
    queue: wgpu::Queue,
    info: wgpu::AdapterInfo,
}

fn device() -> Device {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
        ..Default::default()
    });
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .expect("a Vulkan or GL adapter is required for the GPU receipt");
    let info = adapter.get_info();
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("splat gpu receipt"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        ..Default::default()
    }))
    .expect("device");
    Device {
        device,
        queue,
        info,
    }
}

fn mean_absolute_error(reference: &[u8], actual: &[u8]) -> f32 {
    let mut total = 0_u64;
    for (left, right) in reference.iter().zip(actual) {
        total += u64::from(left.abs_diff(*right));
    }
    total as f32 / reference.len() as f32
}

fn coverage(pixels: &[u8]) -> usize {
    pixels.chunks_exact(4).filter(|pixel| pixel[3] > 0).count()
}

fn semantic_hash(pixels: &[u8]) -> String {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET;
    for byte in pixels {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
    }
    format!("{hash:016x}")
}

fn primitive(scene: &SplatScene, camera: &Camera, width: u32, height: u32) -> SplatPrimitive {
    let sorted = sort_scene(scene, camera).expect("sorts");
    let buffers =
        SplatBuffers::build(scene, camera, width, height, Some(sorted.orders())).expect("packs");
    let globals = Globals::new(camera, width, height).expect("globals");
    SplatPrimitive::new(Arc::new(buffers), globals, 1)
}

/// Draws one offscreen frame through the real pipeline and reads it back.
fn render(
    device: &Device,
    pipeline: &mut SplatPipeline,
    primitive: &SplatPrimitive,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = device.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("splat gpu receipt target"),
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
    pipeline.prepare(primitive, &device.device, &device.queue, width, height);
    let mut encoder = device
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
    }
    pipeline.draw(
        &mut encoder,
        &view,
        iced::Rectangle {
            x: 0,
            y: 0,
            width,
            height,
        },
        &primitive.stats(),
    );
    let bytes_per_row = width * 4;
    let padded_row = bytes_per_row.div_ceil(256) * 256;
    let buffer = device.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("splat gpu receipt readback"),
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
    device.queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let mapped = slice.get_mapped_range();
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        let start = (row * padded_row) as usize;
        pixels.extend_from_slice(&mapped[start..start + bytes_per_row as usize]);
    }
    drop(mapped);
    buffer.unmap();
    pixels
}

struct Measurement {
    id: &'static str,
    mode: &'static str,
    fixture: &'static str,
    primitives: usize,
    viewport: &'static str,
    min_us: u128,
    median_us: u128,
    p95_us: u128,
    max_us: u128,
    semantic_hash: String,
    coverage: String,
}

impl Measurement {
    fn line(&self) -> String {
        format!(
            "measurement={} mode={} fixture={} primitives={} viewport={} warmups={} samples={} min_us={} median_us={} p95_us={} max_us={} semantic_hash={} coverage={}",
            self.id,
            self.mode,
            self.fixture,
            self.primitives,
            self.viewport,
            WARMUPS,
            SAMPLES,
            self.min_us,
            self.median_us,
            self.p95_us,
            self.max_us,
            self.semantic_hash,
            self.coverage
        )
    }
}

fn measure(
    device: &Device,
    id: &'static str,
    mode: &'static str,
    fixture: &'static str,
    primitives: usize,
    viewport: &'static str,
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
) -> Result<Measurement, String> {
    let primitive = primitive(scene, camera, width, height);
    let mut pipeline = SplatPipeline::new(
        &device.device,
        &device.queue,
        wgpu::TextureFormat::Rgba8Unorm,
    );
    for _ in 0..WARMUPS {
        let _ = render(device, &mut pipeline, &primitive, width, height);
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    let mut hashes = Vec::with_capacity(SAMPLES);
    let mut last_pixels = Vec::new();
    for _ in 0..SAMPLES {
        let start = Instant::now();
        let pixels = render(device, &mut pipeline, &primitive, width, height);
        samples.push(start.elapsed().as_micros());
        hashes.push(semantic_hash(&pixels));
        last_pixels = pixels;
    }
    if hashes.windows(2).any(|pair| pair[0] != pair[1]) {
        return Err(format!("{id} samples produced different pixels"));
    }
    if coverage(&last_pixels) == 0 {
        return Err(format!("{id} frame is empty"));
    }
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let p95 = samples[(samples.len() * 95).div_ceil(100) - 1];
    Ok(Measurement {
        id,
        mode,
        fixture,
        primitives,
        viewport,
        min_us: samples[0],
        median_us: median,
        p95_us: p95,
        max_us: *samples.last().expect("samples"),
        semantic_hash: hashes.pop().expect("hash"),
        coverage: format!("covered-pixels-{}", coverage(&last_pixels)),
    })
}

fn run() -> Result<String, String> {
    if cfg!(debug_assertions) {
        return Err("run with --release; debug host frames are not measured evidence".into());
    }
    let device = device();
    let camera = Camera::look_at([0.0, 0.0, 4.0], [0.0, 0.0, 0.0]).with_clip(0.1, 20.0);
    let mesh = fixture::triangle_mesh(MESH_SEED, MESH_GRID);
    let soft = fixture::soft_triangle_cloud(SOFT_SEED, SOFT_TRIANGLES);
    let mesh_counts = match mesh.sets() {
        [splat_core::PrimitiveSet::Mesh(mesh)] => (mesh.vertices.len(), mesh.faces.len()),
        _ => return Err("mesh fixture shape".into()),
    };
    let soft_count = match soft.sets() {
        [splat_core::PrimitiveSet::SoftTriangles(items)] => items.len(),
        _ => return Err("soft-triangle fixture shape".into()),
    };
    if mesh_counts.1 != MESH_TRIANGLES {
        return Err(format!(
            "mesh fixture has {} triangles, expected {MESH_TRIANGLES}",
            mesh_counts.1
        ));
    }
    if soft_count != SOFT_TRIANGLES {
        return Err(format!(
            "soft-triangle fixture has {soft_count} triangles, expected {SOFT_TRIANGLES}"
        ));
    }

    let mut measurements = Vec::new();
    for (width, height, label) in [
        (CORE_SMALL.0, CORE_SMALL.1, "core-80x48"),
        (CORE_LARGE.0, CORE_LARGE.1, "core-400x120"),
    ] {
        measurements.push(measure(
            &device,
            if width == CORE_SMALL.0 {
                "frame-opaque-mesh-2m-80x48"
            } else {
                "frame-opaque-mesh-2m-400x120"
            },
            "gpu-offscreen-frame",
            "triangle-mesh-1001",
            MESH_TRIANGLES,
            label,
            &mesh,
            &camera,
            width,
            height,
        )?);
        measurements.push(measure(
            &device,
            if width == CORE_SMALL.0 {
                "frame-soft-triangles-64k-80x48"
            } else {
                "frame-soft-triangles-64k-400x120"
            },
            "gpu-offscreen-frame",
            "soft-triangle-cloud-64k",
            SOFT_TRIANGLES,
            label,
            &soft,
            &camera,
            width,
            height,
        )?);
    }

    let mesh_gpu = render(
        &device,
        &mut SplatPipeline::new(
            &device.device,
            &device.queue,
            wgpu::TextureFormat::Rgba8Unorm,
        ),
        &primitive(&mesh, &camera, CORE_SMALL.0, CORE_SMALL.1),
        CORE_SMALL.0,
        CORE_SMALL.1,
    );
    let mesh_cpu = render_scene(
        &mesh,
        &camera,
        Viewport::new(CORE_SMALL.0, CORE_SMALL.1),
        &RenderOptions::default(),
    )
    .map_err(|error| error.to_string())?;
    let mesh_mae = mean_absolute_error(mesh_cpu.as_raw(), &mesh_gpu);
    if mesh_mae >= MESH_TOLERANCE {
        return Err(format!(
            "mesh GPU/CPU MAE {mesh_mae} exceeds {MESH_TOLERANCE}/255"
        ));
    }

    let soft_gpu = render(
        &device,
        &mut SplatPipeline::new(
            &device.device,
            &device.queue,
            wgpu::TextureFormat::Rgba8Unorm,
        ),
        &primitive(&soft, &camera, CORE_SMALL.0, CORE_SMALL.1),
        CORE_SMALL.0,
        CORE_SMALL.1,
    );
    let soft_cpu = render_scene(
        &soft,
        &camera,
        Viewport::new(CORE_SMALL.0, CORE_SMALL.1),
        &RenderOptions::default(),
    )
    .map_err(|error| error.to_string())?;
    let soft_mae = mean_absolute_error(soft_cpu.as_raw(), &soft_gpu);
    if soft_mae >= SOFT_TOLERANCE {
        return Err(format!(
            "soft-triangle GPU/CPU MAE {soft_mae} exceeds {SOFT_TOLERANCE}/255"
        ));
    }

    // Per-primitive window parity is measured on the sparse fixture used by
    // the checked GPU test: dense overlap adds 8-bit GPU blending drift that
    // is not a window-function difference.
    let soft_window = fixture::soft_triangle_cloud(SOFT_SEED, SOFT_WINDOW_FIXTURE);
    let window_gpu = render(
        &device,
        &mut SplatPipeline::new(
            &device.device,
            &device.queue,
            wgpu::TextureFormat::Rgba8Unorm,
        ),
        &primitive(&soft_window, &camera, 64, 64),
        64,
        64,
    );
    let window_cpu = render_scene(
        &soft_window,
        &camera,
        Viewport::new(64, 64),
        &RenderOptions::default(),
    )
    .map_err(|error| error.to_string())?;
    let window_mae = mean_absolute_error(window_cpu.as_raw(), &window_gpu);
    if window_mae >= SOFT_TOLERANCE {
        return Err(format!(
            "soft-window GPU/CPU MAE {window_mae} exceeds {SOFT_TOLERANCE}/255"
        ));
    }

    let mut receipt = String::new();
    receipt.push_str(&format!("schema={SCHEMA}\n"));
    receipt.push_str(&format!(
        "target={}-{}\n",
        std::env::consts::ARCH,
        std::env::consts::OS
    ));
    receipt.push_str(&format!("adapter={}\n", device.info.name));
    receipt.push_str(&format!("adapter_backend={:?}\n", device.info.backend));
    receipt.push_str(&format!(
        "adapter_device_type={:?}\n",
        device.info.device_type
    ));
    receipt.push_str(&format!("adapter_driver={}\n", device.info.driver));
    receipt.push_str(&format!(
        "adapter_driver_info={}\n",
        device.info.driver_info
    ));
    receipt.push_str("profile=release\n");
    receipt.push_str(&format!("warmups={WARMUPS}\n"));
    receipt.push_str(&format!("samples={SAMPLES}\n"));
    receipt.push_str("camera=orbit-default-z4-fov55\n");
    receipt.push_str("viewport=core-80x48,core-400x120\n");
    receipt.push_str(&format!(
        "fixture=triangle-mesh-1001 seed={MESH_SEED} vertices={} triangles={MESH_TRIANGLES}\n",
        mesh_counts.0
    ));
    receipt.push_str(&format!(
        "fixture=soft-triangle-cloud-64k seed={SOFT_SEED} primitives={SOFT_TRIANGLES}\n"
    ));
    receipt.push_str("scene_pack=excluded-from-frame-timing\n");
    receipt.push_str("frame_path=clear+prepare-noop+draw+submit+poll+readback\n");
    receipt.push_str(&format!(
        "parity=mesh_mae={mesh_mae:.2}/255 tolerance={MESH_TOLERANCE}/255,soft_mae={soft_mae:.2}/255 tolerance={SOFT_TOLERANCE}/255,viewport=core-80x48\n"
    ));
    receipt.push_str(&format!(
        "parity_soft_window=fixture=soft-triangle-cloud-24 count={SOFT_WINDOW_FIXTURE} mae={window_mae:.2}/255 tolerance={SOFT_TOLERANCE}/255 viewport=64x64\n"
    ));
    receipt.push_str("nonclaim=offscreen-target-not-a-window-swapchain\n");
    receipt.push_str("nonclaim=one-local-adapter-identity\n");
    receipt.push_str("nonclaim=no-webgl-or-browser-frame\n");
    receipt.push_str("claim=single-local-observation-not-a-performance-budget\n");
    for measurement in &measurements {
        receipt.push_str(&measurement.line());
        receipt.push('\n');
    }
    Ok(receipt)
}
