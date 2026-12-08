//! GPU sort over `(16-bit depth key, 32-bit index)` pairs.
//!
//! The primary backend is a stable LSD radix sort in four 4-bit digit passes.
//! It reproduces `splat_core::radix_sort` exactly, including submission order
//! for equal keys: each pass groups 1,024-element blocks, ranks elements
//! inside a block from per-thread histograms in thread order, and adds the
//! exclusive per-block offsets in block order. No atomic scatter is used, so
//! tie order cannot depend on scheduling.
//!
//! A bitonic network over the 48-bit composite `(key << 32) | index`
//! (O(n log²n)) is kept as a second GPU backend, and the CPU radix sort stays
//! the fallback. [`SortBackend`] is the runtime selector; [`GpuSort::sort`]
//! runs the radix backend and [`GpuSort::sort_with`] runs any of the three.

use iced::wgpu;
use iced::wgpu::util::DeviceExt;

use crate::gpu::wgsl::{RADIX_WGSL, SORT_WGSL};

/// Where a returned order came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBackend {
    /// `splat_core::radix_sort`, the fallback on every target.
    Cpu,
    /// The wgpu 27 stable LSD radix sort.
    GpuRadix,
    /// The wgpu 27 bitonic network over `(key << 32) | index`.
    GpuBitonic,
}

impl SortBackend {
    /// Stable label for receipts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cpu => "cpu-radix",
            Self::GpuRadix => "gpu-radix-lsd",
            Self::GpuBitonic => "gpu-bitonic",
        }
    }

    /// Whether this backend executes on the GPU.
    #[must_use]
    pub const fn is_gpu(self) -> bool {
        !matches!(self, Self::Cpu)
    }
}

/// Chooses the radix GPU sort when a device is available, the CPU sort
/// otherwise.
#[must_use]
pub const fn select_sort_backend(gpu_available: bool) -> SortBackend {
    if gpu_available {
        SortBackend::GpuRadix
    } else {
        SortBackend::Cpu
    }
}

/// Elements one bitonic workgroup covers per dispatch.
pub const SORT_WORKGROUP: u32 = 256;

/// Elements one radix workgroup covers: 128 threads, 8 elements per thread.
pub const RADIX_BLOCK: u32 = 1_024;

/// 4-bit digit passes over a 16-bit depth key.
pub const RADIX_PASSES: u32 = 4;

/// A GPU sort failure. Never panics on driver-side failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuSortError {
    /// The device reported an error while polling for the readback.
    DevicePoll,
    /// The readback buffer could not be mapped.
    Readback,
    /// The caller passed more keys than the 32-bit index or the device's
    /// storage-buffer binding limit can address.
    TooManyKeys,
}

/// GPU sort pipelines for one device: stable radix and the bitonic fallback.
pub struct GpuSort {
    radix: RadixSort,
    bitonic: BitonicSort,
}

impl std::fmt::Debug for GpuSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuSort").finish_non_exhaustive()
    }
}

impl GpuSort {
    /// Builds both compute pipelines once per device.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            radix: RadixSort::new(device),
            bitonic: BitonicSort::new(device),
        }
    }

    /// Sorts `keys` with the primary GPU backend and returns the stable index
    /// order.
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
        self.sort_with(device, queue, SortBackend::GpuRadix, keys)
    }

    /// Sorts `keys` with an explicit backend.
    ///
    /// `SortBackend::Cpu` returns `splat_core::radix_sort` without touching the
    /// device, so a caller can keep one selection path for receipts.
    ///
    /// # Errors
    ///
    /// Returns [`GpuSortError`] for an unsupported key count or a failed
    /// readback; it never trusts a partial order.
    pub fn sort_with(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        backend: SortBackend,
        keys: &[u16],
    ) -> Result<Vec<u32>, GpuSortError> {
        match backend {
            SortBackend::Cpu => Ok(splat_core::radix_sort(keys)),
            SortBackend::GpuRadix => self.radix.sort(device, queue, keys),
            SortBackend::GpuBitonic => self.bitonic.sort(device, queue, keys),
        }
    }
}

/// Stable 4-bit-digit LSD radix pipelines.
struct RadixSort {
    histogram: wgpu::ComputePipeline,
    scan: wgpu::ComputePipeline,
    scatter: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl RadixSort {
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("splat gpu radix sort"),
            source: wgpu::ShaderSource::Wgsl(RADIX_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("splat radix layout"),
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
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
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
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("splat radix pipeline layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = |label, entry_point| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry_point),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };
        Self {
            histogram: pipeline("splat radix histogram", "histogram"),
            scan: pipeline("splat radix scan", "scan"),
            scatter: pipeline("splat radix scatter", "scatter"),
            layout,
        }
    }

    fn sort(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        keys: &[u16],
    ) -> Result<Vec<u32>, GpuSortError> {
        // One element is two u32 values; the whole array is one storage
        // binding, so the device's binding limit caps the key count.
        let binding_keys = device.limits().max_storage_buffer_binding_size as usize / 8;
        if keys.len() > u32::MAX as usize || keys.len() > binding_keys {
            return Err(GpuSortError::TooManyKeys);
        }
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let count = u32::try_from(keys.len()).map_err(|_| GpuSortError::TooManyKeys)?;
        let blocks = count.div_ceil(RADIX_BLOCK);
        let padded = blocks * RADIX_BLOCK;
        let mut values: Vec<u8> = Vec::with_capacity(padded as usize * 8);
        for (index, key) in keys.iter().enumerate() {
            values.extend_from_slice(&u32::from(*key).to_le_bytes());
            values.extend_from_slice(&(index as u32).to_le_bytes());
        }
        // Padding positions are never read: every kernel guards `position <
        // count`, and the readback takes only `count` pairs.
        values.resize(padded as usize * 8, 0);

        let byte_size = u64::from(padded) * 8;
        let usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST;
        let buffer_a = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("splat radix values a"),
            contents: &values,
            usage,
        });
        let buffer_b = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat radix values b"),
            size: byte_size,
            usage,
            mapped_at_creation: false,
        });
        let hist_size = u64::from(blocks) * u64::from(RADIX_BINS) * 4;
        let block_hist = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat radix block histograms"),
            size: hist_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let digit_bases = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat radix digit bases"),
            size: u64::from(RADIX_BINS) * 4,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("splat radix encoder"),
        });
        let mut source = &buffer_a;
        let mut target = &buffer_b;
        for pass in 0..RADIX_PASSES {
            // Each pass carries its own tiny uniform: a shared buffer rewritten
            // between passes of one submission would make every dispatch
            // observe the final shift.
            let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("splat radix params"),
                contents: &radix_params(count, blocks, pass * 4),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("splat radix bind group"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: params.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: source.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: target.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: block_hist.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: digit_bases.as_entire_binding(),
                    },
                ],
            });
            for (pipeline, groups) in [
                (&self.histogram, blocks),
                (&self.scan, 1),
                (&self.scatter, blocks),
            ] {
                let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("splat radix pass"),
                    timestamp_writes: None,
                });
                compute.set_pipeline(pipeline);
                compute.set_bind_group(0, &bind_group, &[]);
                compute.dispatch_workgroups(groups, 1, 1);
            }
            std::mem::swap(&mut source, &mut target);
        }

        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat radix readback"),
            size: byte_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(source, 0, &staging, 0, byte_size);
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
            .map(|bytes| u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]))
            .take(count as usize)
            .collect();
        drop(mapped);
        staging.unmap();
        Ok(order)
    }
}

/// 16 four-bit bins per radix pass.
const RADIX_BINS: u32 = 16;

/// Bitonic network over the 48-bit `(key, index)` composite.
struct BitonicSort {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl BitonicSort {
    fn new(device: &wgpu::Device) -> Self {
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
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("splat gpu sort pipeline layout"),
                    bind_group_layouts: &[&layout],
                    push_constant_ranges: &[],
                }),
            ),
            module: &module,
            entry_point: Some("main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    fn sort(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        keys: &[u16],
    ) -> Result<Vec<u32>, GpuSortError> {
        let binding_keys = device.limits().max_storage_buffer_binding_size as usize / 8;
        if keys.len() > u32::MAX as usize || keys.len() > binding_keys {
            return Err(GpuSortError::TooManyKeys);
        }
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let count = u32::try_from(keys.len()).map_err(|_| GpuSortError::TooManyKeys)?;
        let padded = count.next_power_of_two();
        let mut values: Vec<u8> = Vec::with_capacity(padded as usize * 8);
        for (index, key) in keys.iter().enumerate() {
            values.extend_from_slice(&u32::from(*key).to_le_bytes());
            values.extend_from_slice(&(index as u32).to_le_bytes());
        }
        values.resize(padded as usize * 8, 0xff);

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("splat bitonic values"),
            contents: &values,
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
                // Each step carries its own tiny uniform so a dispatch cannot
                // observe a later step's parameters.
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
            .map(|bytes| u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]))
            .take(count as usize)
            .collect();
        drop(mapped);
        staging.unmap();
        Ok(order)
    }
}

fn radix_params(count: u32, blocks: u32, shift: u32) -> [u8; 16] {
    let mut params = [0_u8; 16];
    params[0..4].copy_from_slice(&count.to_le_bytes());
    params[4..8].copy_from_slice(&blocks.to_le_bytes());
    params[8..12].copy_from_slice(&shift.to_le_bytes());
    params
}

fn sort_params(count: u32, size: u32, stride: u32) -> [u8; 16] {
    let mut params = [0_u8; 16];
    params[0..4].copy_from_slice(&count.to_le_bytes());
    params[4..8].copy_from_slice(&size.to_le_bytes());
    params[8..12].copy_from_slice(&stride.to_le_bytes());
    params
}
