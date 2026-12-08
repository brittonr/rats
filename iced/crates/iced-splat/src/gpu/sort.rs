//! GPU sort over `(16-bit depth key, 32-bit index)` composites.
//!
//! The network orders the 48-bit composite `(key << 32) | index`, which is
//! exactly the order `splat_core::radix_sort` defines (key ascending, then
//! submission index). It is selectable at runtime against the CPU sort.
//!
//! The implementation is a **bitonic sort**, not a radix sort. A stable LSD
//! radix scatter needs a per-element rank (decoupled look-back or a block scan)
//! to keep equal bytes in order; an atomic-`add` scatter is unstable and was
//! measured to break tie order on 200+ element fixtures, so it is not shipped.
//! `docs/splat-rendering.md` records the radix gap and the unlock condition.

use iced::wgpu;
use iced::wgpu::util::DeviceExt;

use crate::gpu::wgsl::SORT_WGSL;

/// Which implementation produced an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBackend {
    /// `splat_core::radix_sort`, the fallback on every target.
    Cpu,
    /// The wgpu 27 bitonic network.
    Gpu,
}

impl SortBackend {
    /// Stable label for receipts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cpu => "cpu-radix",
            Self::Gpu => "gpu-bitonic",
        }
    }
}

/// Chooses the GPU sort when a device is available, the CPU sort otherwise.
#[must_use]
pub const fn select_sort_backend(gpu_available: bool) -> SortBackend {
    if gpu_available {
        SortBackend::Gpu
    } else {
        SortBackend::Cpu
    }
}

/// Elements one workgroup covers per dispatch.
pub const SORT_WORKGROUP: u32 = 256;

/// A GPU sort failure. Never panics on driver-side failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuSortError {
    /// The device reported an error while polling for the readback.
    DevicePoll,
    /// The readback buffer could not be mapped.
    Readback,
    /// The caller passed more keys than the 32-bit index can address.
    TooManyKeys,
}

/// Bitonic sort pipelines for one device.
pub struct GpuSort {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl std::fmt::Debug for GpuSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuSort").finish_non_exhaustive()
    }
}

impl GpuSort {
    /// Builds the compute pipeline once per device.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("splat gpu bitonic sort"),
            source: wgpu::ShaderSource::Wgsl(SORT_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("splat gpu sort layout"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("splat gpu sort pipeline"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("splat gpu sort pipeline layout"),
                bind_group_layouts: &[&layout],
                push_constant_ranges: &[],
            })),
            module: &module,
            entry_point: Some("main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    /// Sorts `keys` and returns the stable index order.
    ///
    /// # Errors
    ///
    /// Returns [`GpuSortError`] for an unsupported key count or a failed
    /// readback; it never trusts a partial order.
    pub fn sort(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        keys: &[u16],
    ) -> Result<Vec<u32>, GpuSortError> {
        if keys.len() > u32::MAX as usize {
            return Err(GpuSortError::TooManyKeys);
        }
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let count = u32::try_from(keys.len()).map_err(|_| GpuSortError::TooManyKeys)?;
        let padded = count.next_power_of_two();
        let mut values: Vec<[u32; 2]> = Vec::with_capacity(padded as usize);
        for (index, key) in keys.iter().enumerate() {
            values.push([u32::from(*key), index as u32]);
        }
        values.resize(padded as usize, [u32::MAX, u32::MAX]);

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("splat bitonic values"),
            contents: &element_bytes(&values),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        });
        let pairs = padded / 2;
        let groups = pairs.div_ceil(SORT_WORKGROUP);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("splat bitonic encoder"),
        });
        let mut size = 2_u32;
        while size <= padded {
            let mut stride = size / 2;
            while stride >= 1 {
                // Each step carries its own tiny uniform: a shared buffer
                // rewritten between passes of one submission would make every
                // dispatch observe the final values.
                let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("splat bitonic params"),
                    contents: &sort_params(padded, size, stride),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("splat bitonic bind group"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: params.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: buffer.as_entire_binding(),
                        },
                    ],
                });
                let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("splat bitonic pass"),
                    timestamp_writes: None,
                });
                compute.set_bind_group(0, &bind_group, &[]);
                compute.set_pipeline(&self.pipeline);
                compute.dispatch_workgroups(groups, 1, 1);
                drop(compute);
                if stride == 1 {
                    break;
                }
                stride /= 2;
            }
            size *= 2;
        }

        let byte_size = u64::from(padded) * 8;
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat bitonic readback"),
            size: byte_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(&buffer, 0, &staging, 0, byte_size);
        queue.submit([encoder.finish()]);

        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
            return Err(GpuSortError::DevicePoll);
        }
        let mapped = slice.get_mapped_range();
        if mapped.len() != byte_size as usize {
            return Err(GpuSortError::Readback);
        }
        let order: Vec<u32> = mapped
            .chunks_exact(8)
            .map(|bytes| {
                u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])
            })
            .take(count as usize)
            .collect();
        drop(mapped);
        staging.unmap();
        Ok(order)
    }
}

fn sort_params(count: u32, size: u32, stride: u32) -> [u8; 16] {
    let mut params = [0_u8; 16];
    params[0..4].copy_from_slice(&count.to_le_bytes());
    params[4..8].copy_from_slice(&size.to_le_bytes());
    params[8..12].copy_from_slice(&stride.to_le_bytes());
    params
}

fn element_bytes(values: &[[u32; 2]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 8);
    for value in values {
        bytes.extend_from_slice(&value[0].to_le_bytes());
        bytes.extend_from_slice(&value[1].to_le_bytes());
    }
    bytes
}
