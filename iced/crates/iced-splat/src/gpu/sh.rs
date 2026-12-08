//! GPU spherical-harmonics evaluation for degrees 0-3.
//!
//! The compute shader evaluates the same real-SH basis as
//! `splat_core::ShCoefficients::shade_capped`, on the same direction (camera to
//! primitive) and the same coefficient order. `tests/gpu.rs` compares the two
//! within a stated tolerance on fixture scenes.

use iced::wgpu;
use iced::wgpu::util::DeviceExt;

use splat_core::{SH_REST_COEFFICIENTS, SplatScene};

use crate::gpu::wgsl::{SH_FUNCTION_WGSL, SH_WGSL};

/// Rest coefficients per channel in the staging layout.
pub const SH_STRIDE_FLOATS: usize = 6 + 3 * SH_REST_COEFFICIENTS;

/// Scenes above this many degree-3 Gaussians exceed one default 128 MiB
/// storage-buffer binding. Larger scenes keep the CPU SH path, the same
/// documented fallback the CPU rasterizer already implements.
pub const MAX_GPU_SH_PRIMITIVES: usize = 128 * 1024 * 1024 / (SH_STRIDE_FLOATS * 4);

/// A GPU SH evaluation failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuShError {
    /// The scene has more primitives than one storage binding holds.
    TooManyPrimitives,
    /// The scene has no Gaussian set.
    NoGaussians,
    /// The device or readback failed.
    Readback,
}

/// Evaluates rest SH on the GPU for every Gaussian in the first Gaussian set.
///
/// Primitive colours are considered in scene order; the returned vector has one
/// RGB triple per Gaussian, already containing the degree-0 tag colour.
///
/// # Errors
///
/// Returns a typed error for a scene without Gaussians, a scene above the
/// binding cap, or a failed readback.
pub fn evaluate_gaussians(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &SplatScene,
    camera_position: [f32; 3],
    max_degree: u8,
) -> Result<Vec<[f32; 3]>, GpuShError> {
    let gaussians = scene
        .sets()
        .iter()
        .find_map(|set| match set {
            splat_core::PrimitiveSet::Gaussians(items) => Some(items),
            _ => None,
        })
        .ok_or(GpuShError::NoGaussians)?;
    if gaussians.len() > MAX_GPU_SH_PRIMITIVES {
        return Err(GpuShError::TooManyPrimitives);
    }
    if gaussians.is_empty() {
        return Ok(Vec::new());
    }
    let count = u32::try_from(gaussians.len()).map_err(|_| GpuShError::TooManyPrimitives)?;

    let mut staging = Vec::with_capacity(gaussians.len() * SH_STRIDE_FLOATS);
    for gaussian in gaussians {
        staging.extend_from_slice(&gaussian.position);
        staging.extend_from_slice(&gaussian.color);
        let rest = gaussian.higher_sh.as_ref().map(|sh| *sh.rest());
        for coefficient in 0..SH_REST_COEFFICIENTS {
            match rest.as_ref().and_then(|rest| rest.get(coefficient)) {
                Some(rgb) => staging.extend_from_slice(rgb),
                None => staging.extend_from_slice(&[0.0, 0.0, 0.0]),
            }
        }
    }

    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("splat gpu sh"),
        source: wgpu::ShaderSource::Wgsl(format!("{SH_FUNCTION_WGSL}\n{SH_WGSL}").into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("splat gpu sh layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            storage_entry(1, true),
            storage_entry(2, false),
        ],
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("splat gpu sh pipeline"),
        layout: Some(
            &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("splat gpu sh pipeline layout"),
                bind_group_layouts: &[&layout],
                push_constant_ranges: &[],
            }),
        ),
        module: &module,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let mut params = [0_u8; 32];
    params[0..4].copy_from_slice(&count.to_le_bytes());
    params[4..8].copy_from_slice(&u32::from(max_degree.min(3)).to_le_bytes());
    for (slot, value) in camera_position.iter().enumerate() {
        params[16 + slot * 4..20 + slot * 4].copy_from_slice(&value.to_le_bytes());
    }
    let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("splat gpu sh params"),
        contents: &params,
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let primitives = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("splat gpu sh primitives"),
        contents: &float_bytes(&staging),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let output_bytes = u64::from(count) * 16;
    let colors = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("splat gpu sh colours"),
        size: output_bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("splat gpu sh readback"),
        size: output_bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("splat gpu sh bind group"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: primitives.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: colors.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("splat gpu sh encoder"),
    });
    {
        let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("splat gpu sh compute"),
            timestamp_writes: None,
        });
        compute.set_bind_group(0, &bind_group, &[]);
        compute.set_pipeline(&pipeline);
        compute.dispatch_workgroups(count.div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&colors, 0, &readback, 0, output_bytes);
    queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return Err(GpuShError::Readback);
    }
    let mapped = slice.get_mapped_range();
    if mapped.len() != output_bytes as usize {
        return Err(GpuShError::Readback);
    }
    let colours = mapped
        .chunks_exact(4)
        .map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .collect::<Vec<f32>>();
    drop(mapped);
    readback.unmap();
    Ok(colours
        .chunks_exact(4)
        .map(|rgba| [rgba[0], rgba[1], rgba[2]])
        .collect())
}

fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn float_bytes(values: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}
