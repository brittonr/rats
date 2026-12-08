//! Real wgpu 27 execution tests for the opt-in GPU path.
//!
//! Every test here creates a headless Vulkan device, so it only runs when the
//! `gpu` feature is enabled on a host with a Vulkan adapter. Nothing is
//! simulated: the assertions compare real GPU output with the CPU reference.

#![cfg(feature = "gpu")]

use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use iced::wgpu;
use iced::widget::shader::{Pipeline, Primitive};
use iced_splat::gpu::sh::{self, MAX_GPU_SH_PRIMITIVES};
use iced_splat::gpu::sort::{self, GpuSort, SortBackend};
use iced_splat::gpu::{self, Globals, PackStats, SplatBuffers, SplatPipeline, SplatPrimitive};
use splat_core::{
    Camera, PrimitiveSet, RenderOptions, SH_MAX_DEGREE, SplatScene, Viewport, fixture,
    render_scene, sort_scene,
};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 64;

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
    adapter: String,
    backend: String,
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
    .expect("a Vulkan or GL adapter is required for the GPU tests");
    let info = adapter.get_info();
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("splat gpu test"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        ..Default::default()
    }))
    .expect("device");
    Device {
        device,
        queue,
        adapter: info.name,
        backend: format!("{:?}", info.backend),
    }
}

fn primitive(scene: &SplatScene, camera: &Camera, width: u32, height: u32) -> SplatPrimitive {
    let sorted = sort_scene(scene, camera).expect("sorts");
    let buffers =
        SplatBuffers::build(scene, camera, width, height, Some(sorted.orders())).expect("packs");
    let globals = Globals::new(camera, width, height).expect("globals");
    SplatPrimitive::new(Arc::new(buffers), globals, 1)
}

/// Renders a primitive offscreen and returns straight RGBA8 bytes.
fn render(device: &Device, primitive: &SplatPrimitive, width: u32, height: u32) -> Vec<u8> {
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = device.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("splat test target"),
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
    let mut pipeline = SplatPipeline::new(&device.device, &device.queue, format);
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
        label: Some("splat test readback"),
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

#[test]
fn gpu_path_is_reported_only_with_the_feature() {
    assert_eq!(iced_splat::gpu_path(), Some("wgpu-27"));
    assert_eq!(gpu::gpu_path(), "wgpu-27");
}

#[test]
fn shader_primitive_counts_gpu_draws() {
    let device = device();
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, 32, 32);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = device.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("splat draw counter target"),
        size: wgpu::Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut pipeline = SplatPipeline::new(&device.device, &device.queue, format);
    pipeline.prepare(&packed, &device.device, &device.queue, 32, 32);
    assert_eq!(packed.draws(), 0);
    let mut encoder = device
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    packed.render(
        &pipeline,
        &mut encoder,
        &view,
        &iced::Rectangle {
            x: 0,
            y: 0,
            width: 32,
            height: 32,
        },
    );
    device.queue.submit([encoder.finish()]);
    device
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    assert_eq!(packed.draws(), 1);
}

#[test]
fn gaussian_gpu_matches_cpu_raster() {
    let device = device();
    eprintln!("adapter={} backend={}", device.adapter, device.backend);
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, WIDTH, HEIGHT);
    assert!(packed.stats().gaussians > 0);
    let gpu = render(&device, &packed, WIDTH, HEIGHT);
    let cpu = render_scene(
        &scene,
        &camera,
        Viewport::new(WIDTH, HEIGHT),
        &RenderOptions::default(),
    )
    .expect("cpu raster");
    let cpu = cpu.as_raw();
    assert!(coverage(&gpu) > 0, "GPU frame is empty");
    assert!(coverage(&cpu) > 0, "CPU frame is empty");
    let error = mean_absolute_error(cpu, &gpu);
    eprintln!("gaussian MAE = {error:.2}/255");
    assert!(
        error < 24.0,
        "GPU/CPU mean absolute error {error} exceeds 24/255"
    );
}

#[test]
fn opaque_mesh_gpu_matches_cpu_depth_buffer() {
    let device = device();
    let scene = fixture::triangle_mesh(7, 9);
    let camera = Camera::look_at([0.0, 0.0, 3.2], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, WIDTH, HEIGHT);
    assert_eq!(packed.stats().mesh_indices, 2 * 8 * 8 * 3);
    let gpu = render(&device, &packed, WIDTH, HEIGHT);
    let cpu = render_scene(
        &scene,
        &camera,
        Viewport::new(WIDTH, HEIGHT),
        &RenderOptions::default(),
    )
    .expect("cpu raster");
    let error = mean_absolute_error(cpu.as_raw(), &gpu);
    eprintln!("mesh MAE = {error:.2}/255");
    assert!(coverage(&gpu) > 0, "GPU mesh frame is empty");
    assert!(
        error < 20.0,
        "mesh GPU/CPU mean absolute error {error} exceeds 20/255"
    );
}

#[test]
fn soft_triangle_window_is_one_at_the_incenter_and_zero_on_edges() {
    // The Rust reference the WGSL mirrors.
    let window = splat_core::SoftTriangleWindow::new([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], 1.0)
        .expect("window");
    let incenter = window.incenter();
    assert!((window.coverage_at(incenter) - 1.0).abs() < 1.0e-4);
    for edge_point in [[0.5, 0.0], [0.0, 0.5], [0.5, 0.5]] {
        assert!(window.coverage_at(edge_point).abs() < 1.0e-4);
    }
    assert_eq!(window.coverage_at([1.5, 1.5]), 0.0);
    assert_eq!(window.coverage_at([-0.5, 0.2]), 0.0);
}

#[test]
fn soft_triangle_gpu_matches_cpu_within_tolerance() {
    let device = device();
    let scene = fixture::soft_triangle_cloud(11, 24);
    let camera = Camera::look_at([0.0, 0.0, 3.4], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, WIDTH, HEIGHT);
    assert!(packed.stats().soft_triangles > 0);
    let gpu = render(&device, &packed, WIDTH, HEIGHT);
    let cpu = render_scene(
        &scene,
        &camera,
        Viewport::new(WIDTH, HEIGHT),
        &RenderOptions::default(),
    )
    .expect("cpu raster");
    let error = mean_absolute_error(cpu.as_raw(), &gpu);
    eprintln!("soft triangle MAE = {error:.2}/255");
    assert!(coverage(&gpu) > 0, "GPU soft-triangle frame is empty");
    assert!(error < 32.0, "soft-triangle MAE {error} exceeds 32/255");
}

#[test]
fn gpu_sort_matches_cpu_order_including_ties() {
    let device = device();
    let gpu = GpuSort::new(&device.device);
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let scene = fixture::gaussian_cloud(7, 20_000);
    let keys = gpu::gaussian_sort_keys(&scene, &camera).expect("keys");
    let gpu_order = gpu
        .sort(&device.device, &device.queue, &keys)
        .expect("gpu sort");
    let cpu_order = splat_core::radix_sort(&keys);
    assert_eq!(
        gpu_order, cpu_order,
        "GPU order differs from the CPU radix order"
    );

    // Explicit duplicates: every key equal, so the tie rule must be index
    // order on both paths.
    let tied = vec![4_242_u16; 4_096];
    assert_eq!(
        gpu.sort(&device.device, &device.queue, &tied)
            .expect("tied sort"),
        splat_core::radix_sort(&tied)
    );
    // Mixed duplicates across a few keys.
    let mixed: Vec<u16> = (0..10_000).map(|index| (index % 37) as u16).collect();
    assert_eq!(
        gpu.sort(&device.device, &device.queue, &mixed)
            .expect("mixed sort"),
        splat_core::radix_sort(&mixed)
    );
    assert_eq!(sort::select_sort_backend(true), SortBackend::GpuRadix);
    assert_eq!(sort::select_sort_backend(false), SortBackend::Cpu);
}

#[test]
fn gpu_sort_backends_match_cpu_on_tie_heavy_200_element_fixtures() {
    let device = device();
    let gpu = GpuSort::new(&device.device);
    let mut fixtures = Vec::new();
    fixtures.push(("all-tied-200", vec![7_u16; 200]));
    fixtures.push(("descending-200", (0..200_u16).rev().collect()));
    fixtures.push((
        "five-buckets-200",
        (0..200_u16).map(|index| (index * 13) % 5).collect(),
    ));
    fixtures.push((
        "two-buckets-210",
        (0..210_u16)
            .map(|index| if index % 3 == 0 { 0 } else { 9 })
            .collect(),
    ));
    for (label, keys) in fixtures {
        let expected = splat_core::radix_sort(&keys);
        for backend in [
            SortBackend::Cpu,
            SortBackend::GpuRadix,
            SortBackend::GpuBitonic,
        ] {
            let order = gpu
                .sort_with(&device.device, &device.queue, backend, &keys)
                .expect("sorts");
            assert_eq!(
                order,
                expected,
                "{label} diverged on backend {}",
                backend.label()
            );
        }
    }
    assert_eq!(SortBackend::GpuRadix.label(), "gpu-radix-lsd");
    assert_eq!(SortBackend::GpuBitonic.label(), "gpu-bitonic");
    assert_eq!(SortBackend::Cpu.label(), "cpu-radix");
    assert!(SortBackend::GpuRadix.is_gpu());
    assert!(!SortBackend::Cpu.is_gpu());
}

#[test]
fn gpu_radix_matches_cpu_on_one_million_keys_including_ties() {
    let device = device();
    let gpu = GpuSort::new(&device.device);
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let scene = fixture::gaussian_cloud(7, 1_000_000);
    let scene_keys = gpu::gaussian_sort_keys(&scene, &camera).expect("keys");
    // One million keys over 37 buckets: ties are spread across every block,
    // so the per-block prefix scan has to preserve block and thread order.
    let tied: Vec<u16> = (0..1_000_000_u32)
        .map(|index| (index % 37) as u16)
        .collect();
    for (label, keys) in [("gaussian-cloud-1m", &scene_keys), ("tied-37-1m", &tied)] {
        let expected = splat_core::radix_sort(keys);
        for backend in [SortBackend::GpuRadix, SortBackend::GpuBitonic] {
            let started = std::time::Instant::now();
            let order = gpu
                .sort_with(&device.device, &device.queue, backend, keys)
                .expect("sorts");
            eprintln!(
                "{label} {} = {} us",
                backend.label(),
                started.elapsed().as_micros()
            );
            assert_eq!(order, expected, "{label} diverged on {}", backend.label());
        }
    }
}

#[test]
fn gpu_radix_sorts_five_million_keys_in_cpu_order() {
    let device = device();
    let gpu = GpuSort::new(&device.device);
    let keys: Vec<u16> = (0..5_000_000_u32)
        .map(|index| ((index.wrapping_mul(2_654_435_761)) >> 24) as u16)
        .collect();
    let expected = splat_core::radix_sort(&keys);
    let started = std::time::Instant::now();
    let order = gpu
        .sort(&device.device, &device.queue, &keys)
        .expect("5m gpu sort");
    eprintln!("gpu-radix-lsd 5m = {} us", started.elapsed().as_micros());
    assert_eq!(
        order, expected,
        "5M GPU radix order differs from the CPU radix order"
    );
}

#[test]
fn renderer_sort_backend_is_runtime_selectable() {
    let device = device();
    let scene = fixture::gaussian_cloud(11, 4_096);
    let mut renderer = gpu::SplatRenderer::new(scene, splat_core::OrbitCamera::default(), 48, 32)
        .expect("renderer");
    assert_eq!(renderer.sort_backend(), SortBackend::Cpu);
    assert!(!renderer.set_sort_backend(SortBackend::GpuRadix));
    assert_eq!(renderer.sort_backend(), SortBackend::Cpu);
    renderer.enable_gpu_sort(&device.device);
    assert_eq!(renderer.sort_backend(), SortBackend::GpuRadix);
    let cpu = renderer
        .gpu_order_with(&device.device, &device.queue, SortBackend::Cpu)
        .expect("cpu order");
    for backend in [SortBackend::GpuRadix, SortBackend::GpuBitonic] {
        assert!(renderer.set_sort_backend(backend));
        assert_eq!(renderer.sort_backend(), backend);
        let order = renderer
            .gpu_order(&device.device, &device.queue)
            .expect("selected order");
        assert_eq!(order, cpu, "renderer backend {} diverged", backend.label());
    }
    assert!(renderer.set_sort_backend(SortBackend::Cpu));
    assert_eq!(renderer.sort_backend(), SortBackend::Cpu);
    assert_eq!(
        renderer
            .gpu_order(&device.device, &device.queue)
            .expect("cpu order"),
        cpu
    );
}

#[test]
fn sh_gpu_matches_cpu_within_tolerance() {
    let device = device();
    let scene = fixture::shaded_gaussians();
    let camera = Camera::look_at([0.7, 0.4, 2.6], [0.0, 0.0, 0.0]);
    let gpu = sh::evaluate_gaussians(
        &device.device,
        &device.queue,
        &scene,
        camera.position,
        SH_MAX_DEGREE,
    )
    .expect("gpu sh");
    let gaussians = scene
        .sets()
        .iter()
        .find_map(|set| match set {
            PrimitiveSet::Gaussians(items) => Some(items),
            _ => None,
        })
        .expect("gaussians");
    assert_eq!(gpu.len(), gaussians.len());
    let mut worst = 0.0_f32;
    let mut worst_at = (0_usize, 0_usize, 0.0_f32, 0.0_f32);
    for (index, gaussian) in gaussians.iter().enumerate() {
        let direction = [
            gaussian.position[0] - camera.position[0],
            gaussian.position[1] - camera.position[1],
            gaussian.position[2] - camera.position[2],
        ];
        let rest = gaussian
            .higher_sh
            .as_ref()
            .map(|sh| sh.shade_capped(direction, SH_MAX_DEGREE))
            .unwrap_or([0.0; 3]);
        for channel in 0..3 {
            let expected = gaussian.color[channel] + rest[channel];
            let error = (expected - gpu[index][channel]).abs();
            if error > worst {
                worst = error;
                worst_at = (index, channel, expected, gpu[index][channel]);
            }
        }
    }
    eprintln!(
        "worst SH channel error = {worst:.6} at gaussian {} channel {} expected {} actual {} degree {:?}",
        worst_at.0,
        worst_at.1,
        worst_at.2,
        worst_at.3,
        gaussians[worst_at.0]
            .higher_sh
            .as_ref()
            .map(|sh| sh.degree())
    );
    assert!(worst < 1.0e-4, "SH GPU/CPU error {worst} exceeds 1e-4");
    assert!(scene.sets().iter().all(
        |set| !matches!(set, PrimitiveSet::Gaussians(items) if items.len() > MAX_GPU_SH_PRIMITIVES)
    ));
}

#[test]
fn resize_recreates_the_depth_texture_without_panicking() {
    let device = device();
    let scene = fixture::triangle_mesh(3, 5);
    let camera = Camera::look_at([0.0, 0.0, 2.5], [0.0, 0.0, 0.0]);
    let mut pipeline = SplatPipeline::new(
        &device.device,
        &device.queue,
        wgpu::TextureFormat::Rgba8Unorm,
    );
    for (width, height) in [(32, 32), (96, 48), (17, 129)] {
        let packed = primitive(&scene, &camera, width, height);
        pipeline.prepare(&packed, &device.device, &device.queue, width, height);
    }
}

#[test]
fn rebuilding_the_pipeline_on_a_fresh_device_after_loss_does_not_panic() {
    let first = device();
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, 32, 32);
    let mut pipeline =
        SplatPipeline::new(&first.device, &first.queue, wgpu::TextureFormat::Rgba8Unorm);
    pipeline.prepare(&packed, &first.device, &first.queue, 32, 32);
    // Force the device to be lost, then rebuild everything on a new device the
    // way `iced_wgpu` does when it recreates its renderer.
    drop(pipeline);
    first.device.destroy();
    drop(first);

    let second = device();
    let mut recovered = SplatPipeline::new(
        &second.device,
        &second.queue,
        wgpu::TextureFormat::Rgba8Unorm,
    );
    recovered.prepare(&packed, &second.device, &second.queue, 32, 32);
    let pixels = render(&second, &packed, 32, 32);
    assert!(coverage(&pixels) > 0);
}

#[test]
fn sort_worker_runs_off_the_calling_thread_and_returns_the_cpu_order() {
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let scene = fixture::gaussian_cloud(7, 1_000_000);
    let keys = gpu::gaussian_sort_keys(&scene, &camera).expect("keys");
    let expected = splat_core::radix_sort(&keys);
    let mut worker = gpu::SortWorker::new();
    let start = std::time::Instant::now();
    let epoch = worker.submit(keys);
    let submit_micros = start.elapsed().as_micros();
    assert!(epoch > 0);
    // Submission must be cheap: it hands ownership to the worker and returns.
    eprintln!("sort submit = {submit_micros} us for 1M keys");
    assert!(
        submit_micros < 20_000,
        "submit blocked for {submit_micros} us"
    );
    let mut order = None;
    for _ in 0..600 {
        if let Some((received_epoch, received, micros)) = worker.try_recv() {
            assert_eq!(received_epoch, epoch);
            eprintln!("worker sort = {micros} us for 1M keys");
            order = Some(received);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(order.expect("worker result"), expected);
}

#[test]
fn renderer_reports_packs_and_worker_sorts() {
    let scene = fixture::tiny_gaussians();
    let mut renderer = gpu::SplatRenderer::new(scene, splat_core::OrbitCamera::default(), 48, 32)
        .expect("renderer");
    assert_eq!(renderer.stats().packs, 1);
    assert!(
        renderer
            .apply(splat_core::SplatCameraInput::Orbit {
                yaw_delta: 0.2,
                pitch_delta: 0.1,
            })
            .expect("applies")
    );
    assert!(renderer.stats().sort_pending);
    for _ in 0..300 {
        if renderer.poll().expect("polls") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(renderer.stats().worker_sorts, 1);
    assert!(renderer.stats().packs >= 2);
    assert!(renderer.primitive().stats().gaussians > 0);
}

#[test]
fn packing_is_bounded_by_primitive_count() {
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let packed = primitive(&scene, &camera, 16, 16);
    let count = packed.buffers.stats.gaussians as usize;
    assert_eq!(
        packed.buffers.gaussians.len(),
        count * gpu::GAUSSIAN_STRIDE_FLOATS
    );
    assert!(packed.stats() != PackStats::default());
}

#[test]
fn gpu_sort_matches_cpu_on_small_and_power_of_two_boundaries() {
    let device = device();
    let gpu = GpuSort::new(&device.device);
    for keys in [
        Vec::new(),
        vec![0_u16; 1],
        vec![0_u16; 100],
        vec![0_u16; 200],
        (0..200_u16).collect::<Vec<_>>(),
        (0..200_u16).map(|index| index % 7).collect::<Vec<_>>(),
        (0..257_u16)
            .map(|index| (index * 31) % 13)
            .collect::<Vec<_>>(),
    ] {
        assert_eq!(
            gpu.sort(&device.device, &device.queue, &keys)
                .expect("sorts"),
            splat_core::radix_sort(&keys)
        );
    }
}
