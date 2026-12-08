//! Opt-in wgpu 27 splat pipelines for Iced's `shader` widget.
//!
//! Enabled with the `gpu` feature. The module provides:
//!
//! - [`SplatBuffers`]: packs a [`splat_core::SplatScene`] into GPU buffers from
//!   the shared camera projection (Gaussians via
//!   [`splat_core::Camera::gaussian_footprint`], soft triangles via the
//!   paper's window function, opaque meshes in view space with a depth buffer).
//! - [`SplatPipeline`]: the `iced::widget::shader::Pipeline`; re-uploads a
//!   buffer only when the revision it was built from changes, and recreates
//!   its depth texture when the viewport size changes.
//! - [`SplatPrimitive`] and [`SplatProgram`]: the `shader` widget primitive and
//!   program so a scene mounts with `iced::widget::shader`.
//! - [`SortWorker`] and [`SplatRenderer`]: the per-primitive sort runs on a
//!   worker thread, so the UI thread only takes a finished `Vec<u32>`.
//!
//! Sizes are bounded by the caller: the packing functions never allocate more
//! than one GPU record per primitive, and scenes above
//! [`MAX_GPU_SH_PRIMITIVES`](sh::MAX_GPU_SH_PRIMITIVES) keep the CPU SH path.

pub mod sh;
pub mod sort;
pub mod wgsl;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

use iced::wgpu;
use iced::wgpu::util::DeviceExt;
use iced::widget::shader::{Pipeline, Primitive, Program, Viewport};
use iced::{Rectangle, mouse};
use splat_core::{
    Camera, MeshVertex, PrimitiveSet, RenderOptions, SH_MAX_DEGREE, SortOrder, SplatError,
    SplatScene, TriangleMesh,
};

use crate::gpu::sort::GpuSort;
use crate::gpu::wgsl::{GAUSSIAN_WGSL, MESH_WGSL, SOFT_TRIANGLE_WGSL};

/// Floats per Gaussian instance: centre/radius/opacity, conic, colour.
pub const GAUSSIAN_STRIDE_FLOATS: usize = 12;
/// Floats per opaque-mesh vertex: view-space position, RGBA colour.
pub const MESH_VERTEX_STRIDE_FLOATS: usize = 7;
/// Floats per soft-triangle vertex: clip, three edge lines, phi, colour, sigma.
pub const SOFT_TRIANGLE_STRIDE_FLOATS: usize = 19;
/// Bytes per Gaussian instance.
pub const GAUSSIAN_STRIDE_BYTES: u64 = (GAUSSIAN_STRIDE_FLOATS * 4) as u64;

/// Counts and refusals produced while packing a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackStats {
    /// Gaussians uploaded.
    pub gaussians: u32,
    /// Gaussians skipped as degenerate or behind the near plane.
    pub gaussians_skipped: u32,
    /// Soft triangles uploaded.
    pub soft_triangles: u32,
    /// Soft triangles skipped because a vertex was behind the near plane.
    pub soft_triangles_skipped: u32,
    /// Opaque mesh vertices uploaded.
    pub mesh_vertices: u32,
    /// Opaque mesh indices uploaded.
    pub mesh_indices: u32,
}

/// GPU-ready buffers for one scene and camera.
#[derive(Clone, Debug, Default)]
pub struct SplatBuffers {
    /// Gaussian instance floats, back to front.
    pub gaussians: Vec<f32>,
    /// Soft-triangle vertex floats, back to front.
    pub soft_triangles: Vec<f32>,
    /// Opaque mesh vertex floats in view space.
    pub mesh_vertices: Vec<f32>,
    /// Opaque mesh triangle indices.
    pub mesh_indices: Vec<u32>,
    /// Packing statistics.
    pub stats: PackStats,
}

impl SplatBuffers {
    /// Packs `scene` for `camera` at `width`x`height`.
    ///
    /// `orders` supplies the per-set front-to-back order; pass
    /// `splat_core::sort_scene`'s result for camera-correct compositing, or
    /// `None` to use submission order. Opaque meshes never sort.
    ///
    /// # Errors
    ///
    /// Returns [`SplatError::InvalidViewport`] for a zero-sized viewport and
    /// [`SplatError::InvalidCamera`] for a degenerate camera.
    pub fn build(
        scene: &SplatScene,
        camera: &Camera,
        width: u32,
        height: u32,
        orders: Option<&[SortOrder]>,
    ) -> Result<Self, SplatError> {
        if width == 0 || height == 0 {
            return Err(SplatError::InvalidViewport { width, height });
        }
        let basis = camera
            .view_basis(width, height)
            .ok_or(SplatError::InvalidCamera {
                detail: "camera basis, field of view, or clip range is degenerate",
            })?;
        let view = [basis.position[0], basis.position[1], basis.position[2]];
        let mut buffers = Self::default();
        for (index, set) in scene.sets().iter().enumerate() {
            let order = orders.and_then(|orders| orders.get(index));
            match set {
                PrimitiveSet::Gaussians(items) => {
                    pack_gaussians(&mut buffers, items, camera, view, width, height, order);
                }
                PrimitiveSet::SoftTriangles(items) => {
                    pack_soft_triangles(&mut buffers, items, camera, view, width, height, order);
                }
                PrimitiveSet::Mesh(mesh) => pack_mesh(&mut buffers, mesh, &basis),
            }
        }
        Ok(buffers)
    }

    /// Whether a mesh depth pass is needed.
    #[must_use]
    pub fn has_mesh(&self) -> bool {
        self.stats.mesh_indices > 0
    }
}

fn pack_gaussians(
    buffers: &mut SplatBuffers,
    items: &[splat_core::Gaussian],
    camera: &Camera,
    view: [f32; 3],
    width: u32,
    height: u32,
    order: Option<&SortOrder>,
) {
    let indices = order.and_then(SortOrder::indices);
    let visit = |buffers: &mut SplatBuffers, gaussian: &splat_core::Gaussian| {
        if !gaussian.opacity.is_finite() || gaussian.opacity <= 0.0 {
            buffers.stats.gaussians_skipped = buffers.stats.gaussians_skipped.saturating_add(1);
            return;
        }
        let Some(footprint) = camera.gaussian_footprint(
            gaussian.position,
            gaussian.scale,
            gaussian.rotation,
            width,
            height,
        ) else {
            buffers.stats.gaussians_skipped = buffers.stats.gaussians_skipped.saturating_add(1);
            return;
        };
        let mut colour = gaussian.color;
        if let Some(higher) = gaussian.higher_sh.as_ref() {
            let direction = [
                gaussian.position[0] - view[0],
                gaussian.position[1] - view[1],
                gaussian.position[2] - view[2],
            ];
            let rest = higher.shade_capped(direction, SH_MAX_DEGREE);
            for channel in 0..3 {
                colour[channel] += rest[channel];
            }
        }
        buffers.gaussians.extend_from_slice(&[
            footprint.center[0],
            footprint.center[1],
            footprint.radius.ceil(),
            gaussian.opacity.clamp(0.0, 1.0),
        ]);
        buffers.gaussians.extend_from_slice(&[
            footprint.conic[0],
            footprint.conic[1],
            footprint.conic[2],
            0.0,
        ]);
        buffers
            .gaussians
            .extend_from_slice(&[colour[0], colour[1], colour[2], 0.0]);
        buffers.stats.gaussians = buffers.stats.gaussians.saturating_add(1);
    };
    match indices {
        Some(indices) => {
            for index in indices {
                if let Some(gaussian) = items.get(*index as usize) {
                    visit(buffers, gaussian);
                }
            }
        }
        None => {
            for gaussian in items {
                visit(buffers, gaussian);
            }
        }
    }
}

fn pack_soft_triangles(
    buffers: &mut SplatBuffers,
    items: &[splat_core::SoftTriangle],
    camera: &Camera,
    view: [f32; 3],
    width: u32,
    height: u32,
    order: Option<&SortOrder>,
) {
    let indices = order.and_then(SortOrder::indices);
    let visit = |buffers: &mut SplatBuffers, triangle: &splat_core::SoftTriangle| {
        let mut projected = [[0.0_f32; 2]; 3];
        for (slot, vertex) in triangle.vertices.iter().enumerate() {
            let Some(point) = camera.project(*vertex, width, height) else {
                buffers.stats.soft_triangles_skipped =
                    buffers.stats.soft_triangles_skipped.saturating_add(1);
                return;
            };
            if point.depth <= camera.near {
                buffers.stats.soft_triangles_skipped =
                    buffers.stats.soft_triangles_skipped.saturating_add(1);
                return;
            }
            projected[slot] = [point.x, point.y];
        }
        let Some(edges) = edge_lines(projected) else {
            buffers.stats.soft_triangles_skipped =
                buffers.stats.soft_triangles_skipped.saturating_add(1);
            return;
        };
        let centroid = [
            (triangle.vertices[0][0] + triangle.vertices[1][0] + triangle.vertices[2][0]) / 3.0,
            (triangle.vertices[0][1] + triangle.vertices[1][1] + triangle.vertices[2][1]) / 3.0,
            (triangle.vertices[0][2] + triangle.vertices[1][2] + triangle.vertices[2][2]) / 3.0,
        ];
        let mut colour = triangle.color;
        if let Some(higher) = triangle.higher_sh.as_ref() {
            let direction = [
                centroid[0] - view[0],
                centroid[1] - view[1],
                centroid[2] - view[2],
            ];
            let rest = higher.shade_capped(direction, SH_MAX_DEGREE);
            for channel in 0..3 {
                colour[channel] += rest[channel];
            }
        }
        let phi_incenter = edges.phi_incenter;
        let record = SoftTriangleRecord {
            projected,
            edges,
            phi_incenter,
            colour: [
                colour[0],
                colour[1],
                colour[2],
                triangle.opacity.clamp(0.0, 1.0),
            ],
            sigma: triangle.sigma,
            width,
            height,
        };
        record.push(buffers);
        buffers.stats.soft_triangles = buffers.stats.soft_triangles.saturating_add(1);
    };
    match indices {
        Some(indices) => {
            for index in indices {
                if let Some(triangle) = items.get(*index as usize) {
                    visit(buffers, triangle);
                }
            }
        }
        None => {
            for triangle in items {
                visit(buffers, triangle);
            }
        }
    }
}

struct EdgeLines {
    lines: [[f32; 3]; 3],
    phi_incenter: f32,
}

fn edge_lines(points: [[f32; 2]; 3]) -> Option<EdgeLines> {
    let mut lines = [[0.0_f32; 3]; 3];
    for edge in 0..3 {
        let first = points[edge];
        let second = points[(edge + 1) % 3];
        let opposite = points[(edge + 2) % 3];
        let mut line = [
            first[1] - second[1],
            second[0] - first[0],
            first[0] * second[1] - second[0] * first[1],
        ];
        let normal = (line[0] * line[0] + line[1] * line[1]).sqrt();
        if !normal.is_finite() || normal <= 1.0e-6 {
            return None;
        }
        for value in &mut line {
            *value /= normal;
        }
        // Orient so the opposite vertex is on the negative side: inside is
        // negative, which is the window function's phi sign convention.
        if line[0] * opposite[0] + line[1] * opposite[1] + line[2] > 0.0 {
            for value in &mut line {
                *value = -*value;
            }
        }
        lines[edge] = line;
    }
    let length = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let opposite_a = length(points[1], points[2]);
    let opposite_b = length(points[0], points[2]);
    let opposite_c = length(points[0], points[1]);
    let perimeter = opposite_a + opposite_b + opposite_c;
    if !perimeter.is_finite() || perimeter <= 1.0e-6 {
        return None;
    }
    let incenter = [
        (opposite_a * points[0][0] + opposite_b * points[1][0] + opposite_c * points[2][0])
            / perimeter,
        (opposite_a * points[0][1] + opposite_b * points[1][1] + opposite_c * points[2][1])
            / perimeter,
    ];
    let mut phi_incenter = f32::NEG_INFINITY;
    for line in lines {
        let distance = line[0] * incenter[0] + line[1] * incenter[1] + line[2];
        phi_incenter = phi_incenter.max(distance);
    }
    // Each line is oriented so inside is negative, so phi_incenter must be
    // negative for a valid triangle.
    if !phi_incenter.is_finite() || phi_incenter >= -1.0e-4 {
        return None;
    }
    Some(EdgeLines {
        lines,
        phi_incenter,
    })
}

struct SoftTriangleRecord {
    projected: [[f32; 2]; 3],
    edges: EdgeLines,
    phi_incenter: f32,
    colour: [f32; 4],
    sigma: f32,
    width: u32,
    height: u32,
}

impl SoftTriangleRecord {
    fn push(&self, buffers: &mut SplatBuffers) {
        for point in self.projected {
            let ndc_x = point[0] / self.width as f32 * 2.0 - 1.0;
            let ndc_y = 1.0 - point[1] / self.height as f32 * 2.0;
            buffers
                .soft_triangles
                .extend_from_slice(&[ndc_x, ndc_y, 0.0]);
            for line in self.edges.lines {
                buffers.soft_triangles.extend_from_slice(&line);
            }
            buffers.soft_triangles.push(self.phi_incenter);
            buffers.soft_triangles.extend_from_slice(&self.colour);
            buffers
                .soft_triangles
                .extend_from_slice(&[self.sigma.max(1.0e-3), 1.0]);
        }
    }
}

fn pack_mesh(buffers: &mut SplatBuffers, mesh: &TriangleMesh, basis: &splat_core::ViewBasis) {
    let view = |vertex: &MeshVertex| basis.view_position(vertex.position);
    if mesh.face_colors.is_empty() {
        for vertex in &mesh.vertices {
            let position = view(vertex);
            buffers.mesh_vertices.extend_from_slice(&position);
            buffers.mesh_vertices.extend_from_slice(&vertex.color);
        }
        for face in &mesh.faces {
            if face
                .iter()
                .all(|index| (*index as usize) < mesh.vertices.len())
            {
                buffers.mesh_indices.extend_from_slice(face);
            }
        }
    } else {
        // Per-face colour overrides vertex colour, so faces are expanded.
        for (face_index, face) in mesh.faces.iter().enumerate() {
            let colour = mesh
                .face_colors
                .get(face_index)
                .copied()
                .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            let base = u32::try_from(buffers.mesh_vertices.len() / MESH_VERTEX_STRIDE_FLOATS)
                .unwrap_or(u32::MAX);
            let mut valid = true;
            for index in face {
                match mesh.vertices.get(*index as usize) {
                    Some(vertex) => {
                        let position = view(vertex);
                        buffers.mesh_vertices.extend_from_slice(&position);
                        buffers.mesh_vertices.extend_from_slice(&colour);
                    }
                    None => valid = false,
                }
            }
            if valid {
                buffers
                    .mesh_indices
                    .extend_from_slice(&[base, base + 1, base + 2]);
            }
        }
    }
    buffers.stats.mesh_vertices =
        u32::try_from(buffers.mesh_vertices.len() / MESH_VERTEX_STRIDE_FLOATS).unwrap_or(u32::MAX);
    buffers.stats.mesh_indices = u32::try_from(buffers.mesh_indices.len()).unwrap_or(u32::MAX);
}

/// Global uniform the pipelines share: viewport, projection scale, depth map.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Globals {
    /// Floats laid out as the WGSL `Globals` struct expects (16 floats).
    pub values: [f32; 16],
}

impl Globals {
    /// Builds the uniform for a camera and physical viewport size.
    #[must_use]
    pub fn new(camera: &Camera, width: u32, height: u32) -> Option<Self> {
        let basis = camera.view_basis(width, height)?;
        let mut values = [0.0_f32; 16];
        values[0] = width as f32;
        values[1] = height as f32;
        values[4] = 2.0 * basis.focal / width as f32;
        values[5] = 2.0 * basis.focal / height as f32;
        let span = basis.far - basis.near;
        if !(span > 0.0) {
            return None;
        }
        values[8] = basis.far / span;
        values[9] = -(basis.far * basis.near) / span;
        values[10] = basis.near;
        Some(Self { values })
    }
}

/// The `iced::widget::shader::Pipeline` holding both splat pipelines.
pub struct SplatPipeline {
    gaussian_pipeline: wgpu::RenderPipeline,
    soft_pipeline: wgpu::RenderPipeline,
    mesh_pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    gaussian_buffer: Option<wgpu::Buffer>,
    soft_buffer: Option<wgpu::Buffer>,
    mesh_vertex_buffer: Option<wgpu::Buffer>,
    mesh_index_buffer: Option<wgpu::Buffer>,
    uploaded_revision: u64,
    uploaded_globals: Globals,
    depth_view: Option<wgpu::TextureView>,
    depth_size: (u32, u32),
    viewport: (u32, u32),
}

impl std::fmt::Debug for SplatPipeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplatPipeline")
            .field("uploaded_revision", &self.uploaded_revision)
            .field("depth_size", &self.depth_size)
            .field("viewport", &self.viewport)
            .finish_non_exhaustive()
    }
}

impl SplatPipeline {
    fn build_pipelines(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("splat globals"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("splat globals layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("splat globals bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("splat pipeline layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let gaussian_pipeline = opaque_pipeline(
            device,
            &pipeline_layout,
            GAUSSIAN_WGSL,
            format,
            Some(wgpu::BlendState::ALPHA_BLENDING),
            None,
            &[instance_layout()],
        );
        let soft_pipeline = opaque_pipeline(
            device,
            &pipeline_layout,
            SOFT_TRIANGLE_WGSL,
            format,
            Some(wgpu::BlendState::ALPHA_BLENDING),
            None,
            &[soft_triangle_layout()],
        );
        let mesh_pipeline = opaque_pipeline(
            device,
            &pipeline_layout,
            MESH_WGSL,
            format,
            None,
            Some(depth_state()),
            &[mesh_layout()],
        );
        Self {
            gaussian_pipeline,
            soft_pipeline,
            mesh_pipeline,
            globals_buffer,
            bind_group,
            gaussian_buffer: None,
            soft_buffer: None,
            mesh_vertex_buffer: None,
            mesh_index_buffer: None,
            uploaded_revision: u64::MAX,
            uploaded_globals: Globals::default(),
            depth_view: None,
            depth_size: (0, 0),
            viewport: (0, 0),
        }
    }

    fn sync(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        primitive: &SplatPrimitive,
        size: (u32, u32),
    ) {
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        self.viewport = size;
        if self.uploaded_globals != primitive.globals {
            queue.write_buffer(
                &self.globals_buffer,
                0,
                &float_bytes(&primitive.globals.values),
            );
            self.uploaded_globals = primitive.globals;
        }
        if self.depth_size != size {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("splat depth"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.depth_view = Some(texture.create_view(&wgpu::TextureViewDescriptor::default()));
            self.depth_size = size;
        }
        if self.uploaded_revision == primitive.revision {
            return;
        }
        self.uploaded_revision = primitive.revision;
        let buffers = &primitive.buffers;
        self.gaussian_buffer = upload(device, "splat gaussians", &float_bytes(&buffers.gaussians));
        self.soft_buffer = upload(
            device,
            "splat soft triangles",
            &float_bytes(&buffers.soft_triangles),
        );
        self.mesh_vertex_buffer = upload(
            device,
            "splat mesh vertices",
            &float_bytes(&buffers.mesh_vertices),
        );
        self.mesh_index_buffer = upload_index(device, &buffers.mesh_indices);
    }

    /// Renders the prepared buffers into `target`.
    ///
    /// Public so headless harnesses can exercise the same record path the
    /// `shader` widget drives. `clip_bounds` becomes the scissor rectangle.
    pub fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: Rectangle<u32>,
        stats: &PackStats,
    ) {
        if self.viewport.0 == 0 || self.viewport.1 == 0 {
            return;
        }
        if stats.mesh_indices > 0 {
            if let (Some(vertices), Some(indices), Some(depth)) = (
                &self.mesh_vertex_buffer,
                &self.mesh_index_buffer,
                &self.depth_view,
            ) {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("splat mesh pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: target,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_viewport(
                    0.0,
                    0.0,
                    self.viewport.0 as f32,
                    self.viewport.1 as f32,
                    0.0,
                    1.0,
                );
                pass.set_scissor_rect(
                    clip_bounds.x,
                    clip_bounds.y,
                    clip_bounds.width.max(1),
                    clip_bounds.height.max(1),
                );
                pass.set_pipeline(&self.mesh_pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..stats.mesh_indices, 0, 0..1);
            }
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("splat blended pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_viewport(
            0.0,
            0.0,
            self.viewport.0 as f32,
            self.viewport.1 as f32,
            0.0,
            1.0,
        );
        pass.set_scissor_rect(
            clip_bounds.x,
            clip_bounds.y,
            clip_bounds.width.max(1),
            clip_bounds.height.max(1),
        );
        pass.set_bind_group(0, &self.bind_group, &[]);
        if stats.soft_triangles > 0 {
            if let Some(buffer) = &self.soft_buffer {
                pass.set_pipeline(&self.soft_pipeline);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..stats.soft_triangles * 3, 0..1);
            }
        }
        if stats.gaussians > 0 {
            if let Some(buffer) = &self.gaussian_buffer {
                pass.set_pipeline(&self.gaussian_pipeline);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..6, 0..stats.gaussians);
            }
        }
    }
}

impl Pipeline for SplatPipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::build_pipelines(device, format)
    }
}

impl SplatPipeline {
    /// Uploads `primitive` for a `width`x`height` physical viewport.
    ///
    /// This is the inherent form of the widget's `prepare` call so a headless
    /// harness can drive the pipeline without an Iced window.
    pub fn prepare(
        &mut self,
        primitive: &SplatPrimitive,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
    ) {
        self.sync(device, queue, primitive, (width, height));
    }
}

fn upload(device: &wgpu::Device, label: &str, bytes: &[u8]) -> Option<wgpu::Buffer> {
    if bytes.is_empty() {
        return None;
    }
    Some(
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytes,
            usage: wgpu::BufferUsages::VERTEX,
        }),
    )
}

fn upload_index(device: &wgpu::Device, indices: &[u32]) -> Option<wgpu::Buffer> {
    if indices.is_empty() {
        return None;
    }
    Some(
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("splat mesh indices"),
            contents: &u32_bytes(indices),
            usage: wgpu::BufferUsages::INDEX,
        }),
    )
}

fn opaque_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    source: &'static str,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    depth: Option<wgpu::DepthStencilState>,
    vertex_buffers: &[wgpu::VertexBufferLayout<'_>],
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("splat shader"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("splat pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: vertex_buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: depth,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

fn instance_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: GAUSSIAN_STRIDE_BYTES,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 16,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 32,
                shader_location: 2,
            },
        ],
    }
}

fn soft_triangle_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: (SOFT_TRIANGLE_STRIDE_FLOATS * 4) as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 24,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 36,
                shader_location: 3,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: 48,
                shader_location: 4,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 52,
                shader_location: 5,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 68,
                shader_location: 6,
            },
        ],
    }
}

fn mesh_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: (MESH_VERTEX_STRIDE_FLOATS * 4) as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 12,
                shader_location: 1,
            },
        ],
    }
}

fn depth_state() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth32Float,
        depth_write_enabled: true,
        depth_compare: wgpu::CompareFunction::Less,
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}

fn float_bytes(values: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn u32_bytes(values: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// The `shader` widget primitive: one prepared scene revision.
#[derive(Clone, Debug)]
pub struct SplatPrimitive {
    /// Packed buffers.
    pub buffers: Arc<SplatBuffers>,
    /// Camera uniform.
    pub globals: Globals,
    /// Revision of `buffers`; the pipeline re-uploads only when it changes.
    pub revision: u64,
    /// GPU draws the widget backend has executed for this scene.
    draws: Arc<AtomicU64>,
}

impl SplatPrimitive {
    /// Builds a primitive, sharing one draw counter across the revisions of a renderer.
    #[must_use]
    pub fn new(buffers: Arc<SplatBuffers>, globals: Globals, revision: u64) -> Self {
        Self {
            buffers,
            globals,
            revision,
            draws: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Number of times the `shader` widget has drawn this primitive on the GPU.
    #[must_use]
    pub fn draws(&self) -> u64 {
        self.draws.load(Ordering::Relaxed)
    }

    /// An empty primitive, used before the first frame is packed.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            buffers: Arc::new(SplatBuffers::default()),
            globals: Globals::default(),
            revision: 0,
            draws: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Counts for the prepared scene.
    #[must_use]
    pub fn stats(&self) -> PackStats {
        self.buffers.stats
    }
}

impl Primitive for SplatPrimitive {
    type Pipeline = SplatPipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let size = viewport.physical_size();
        pipeline.sync(device, queue, self, (size.width, size.height));
    }

    fn render(
        &self,
        pipeline: &Self::Pipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: &Rectangle<u32>,
    ) {
        let _ = self.draws.fetch_add(1, Ordering::Relaxed);
        pipeline.draw(encoder, target, *clip_bounds, &self.buffers.stats);
    }
}

/// A background worker that sorts one camera revision at a time.
///
/// Jobs and results cross thread boundaries; the UI thread only pays the send
/// and the receive. Dropping the worker terminates and joins it.
pub struct SortWorker {
    sender: mpsc::Sender<Vec<u16>>,
    receiver: mpsc::Receiver<(u64, Vec<u32>, u64)>,
    handle: Option<std::thread::JoinHandle<()>>,
    next_epoch: u64,
}

impl std::fmt::Debug for SortWorker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SortWorker")
            .field("next_epoch", &self.next_epoch)
            .finish_non_exhaustive()
    }
}

impl SortWorker {
    /// Starts the worker thread.
    #[must_use]
    pub fn new() -> Self {
        let (job_sender, job_receiver) = mpsc::channel::<Vec<u16>>();
        let (result_sender, result_receiver) = mpsc::channel::<(u64, Vec<u32>, u64)>();
        let handle = std::thread::Builder::new()
            .name("iced-splat-sort".to_string())
            .spawn(move || {
                let mut epoch = 0_u64;
                while let Ok(keys) = job_receiver.recv() {
                    epoch = epoch.wrapping_add(1);
                    let start = std::time::Instant::now();
                    let order = splat_core::radix_sort(&keys);
                    let micros = u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX);
                    if result_sender.send((epoch, order, micros)).is_err() {
                        break;
                    }
                }
            })
            .ok();
        Self {
            sender: job_sender,
            receiver: result_receiver,
            handle,
            next_epoch: 0,
        }
    }

    /// Posts quantized depth keys; returns the epoch assigned to the job.
    ///
    /// Never blocks on the sort itself.
    pub fn submit(&mut self, keys: Vec<u16>) -> u64 {
        self.next_epoch = self.next_epoch.wrapping_add(1);
        let epoch = self.next_epoch;
        let _ = self.sender.send(keys);
        epoch
    }

    /// Takes a finished order without blocking.
    #[must_use]
    pub fn try_recv(&mut self) -> Option<(u64, Vec<u32>, u64)> {
        self.receiver.try_recv().ok()
    }
}

impl Default for SortWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SortWorker {
    fn drop(&mut self) {
        // Replacing the sender drops the old one; the worker's `recv` then
        // returns an error and the thread ends.
        let (sender, receiver) = mpsc::channel::<Vec<u16>>();
        drop(receiver);
        self.sender = sender;
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Quantized depth keys for the first Gaussian set, or `None` without one.
#[must_use]
pub fn gaussian_sort_keys(scene: &SplatScene, camera: &Camera) -> Option<Vec<u16>> {
    let gaussians = scene.sets().iter().find_map(|set| match set {
        PrimitiveSet::Gaussians(items) => Some(items),
        _ => None,
    })?;
    Some(
        gaussians
            .iter()
            .map(|gaussian| {
                let depth = camera.view_depth(gaussian.position).unwrap_or(f32::NAN);
                splat_core::quantize_depth(depth, camera.near, camera.far)
            })
            .collect(),
    )
}

/// Counts and timings for one renderer, suitable for a receipt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RendererStats {
    /// Primitive packs performed on the calling thread.
    pub packs: u64,
    /// Worker sorts completed.
    pub worker_sorts: u64,
    /// Microseconds the last worker sort took.
    pub last_worker_sort_micros: u64,
    /// Whether the last sort request is still pending.
    pub sort_pending: bool,
}

/// Application-side splat renderer: owns the camera, the worker sort and the
/// current packed primitive.
pub struct SplatRenderer {
    scene: SplatScene,
    orbit: splat_core::OrbitCamera,
    options: RenderOptions,
    width: u32,
    height: u32,
    orders: Vec<SortOrder>,
    primitive: Arc<SplatPrimitive>,
    draws: Arc<AtomicU64>,
    worker: SortWorker,
    pending: Option<u64>,
    revision: u64,
    stats: RendererStats,
    gpu_sort: Option<GpuSort>,
    backend: sort::SortBackend,
}

impl std::fmt::Debug for SplatRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplatRenderer")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("stats", &self.stats)
            .finish_non_exhaustive()
    }
}

impl SplatRenderer {
    /// Packs the first frame and starts the worker.
    ///
    /// # Errors
    ///
    /// Propagates camera and viewport errors from `splat-core`.
    pub fn new(
        scene: SplatScene,
        orbit: splat_core::OrbitCamera,
        width: u32,
        height: u32,
    ) -> Result<Self, SplatError> {
        let sorted = splat_core::sort_scene(&scene, &orbit.camera())?;
        let orders = sorted.orders().to_vec();
        let buffers = SplatBuffers::build(
            &scene,
            &orbit.camera(),
            width,
            height,
            Some(sorted.orders()),
        )?;
        let globals =
            Globals::new(&orbit.camera(), width, height).ok_or(SplatError::InvalidCamera {
                detail: "camera basis, field of view, or clip range is degenerate",
            })?;
        let draws = Arc::new(AtomicU64::new(0));
        let primitive = Arc::new(SplatPrimitive {
            buffers: Arc::new(buffers),
            globals,
            revision: 1,
            draws: Arc::clone(&draws),
        });
        Ok(Self {
            scene,
            orbit,
            options: RenderOptions::default(),
            width,
            height,
            orders,
            primitive,
            draws,
            worker: SortWorker::new(),
            pending: None,
            revision: 1,
            stats: RendererStats {
                packs: 1,
                ..RendererStats::default()
            },
            gpu_sort: None,
            backend: sort::SortBackend::Cpu,
        })
    }

    /// Builds the GPU sort pipelines and selects the stable radix backend for
    /// explicit GPU order queries.
    ///
    /// Camera changes keep using [`SortWorker`], so the UI thread never waits
    /// on a GPU readback.
    pub fn enable_gpu_sort(&mut self, device: &wgpu::Device) {
        self.gpu_sort = Some(GpuSort::new(device));
        self.backend = sort::SortBackend::GpuRadix;
    }

    /// Selects the sort backend. GPU backends require
    /// [`enable_gpu_sort`](Self::enable_gpu_sort) first.
    ///
    /// Returns whether the backend is now active; a GPU request without a
    /// pipeline is refused and the previous selection stays.
    pub fn set_sort_backend(&mut self, backend: sort::SortBackend) -> bool {
        match backend {
            sort::SortBackend::Cpu => {
                self.backend = backend;
                true
            }
            sort::SortBackend::GpuRadix | sort::SortBackend::GpuBitonic => {
                if self.gpu_sort.is_some() {
                    self.backend = backend;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Applies typed camera input.
    ///
    /// When the orbit moved, the new depth keys go to the worker. The frame is
    /// rebuilt by [`poll`](Self::poll) when the order arrives, so the UI thread
    /// never runs the sort.
    ///
    /// # Errors
    ///
    /// Propagates camera errors; the previous primitive is retained.
    pub fn apply(&mut self, input: splat_core::SplatCameraInput) -> Result<bool, SplatError> {
        if !self.orbit.apply(input) {
            return Ok(false);
        }
        if let Some(keys) = gaussian_sort_keys(&self.scene, &self.orbit.camera()) {
            self.pending = Some(self.worker.submit(keys));
            self.stats.sort_pending = true;
        } else {
            self.stats.sort_pending = false;
        }
        Ok(true)
    }

    /// Takes a finished worker order and rebuilds the primitive.
    ///
    /// Returns `true` when a new primitive is available.
    ///
    /// # Errors
    ///
    /// Propagates packing errors; the previous primitive is retained.
    pub fn poll(&mut self) -> Result<bool, SplatError> {
        let Some((epoch, order, micros)) = self.worker.try_recv() else {
            return Ok(false);
        };
        if self.pending != Some(epoch) {
            return Ok(false);
        }
        self.pending = None;
        self.stats.sort_pending = false;
        self.stats.worker_sorts = self.stats.worker_sorts.saturating_add(1);
        self.stats.last_worker_sort_micros = micros;
        if let Some(slot) = self
            .scene
            .sets()
            .iter()
            .position(|set| matches!(set, PrimitiveSet::Gaussians(_)))
        {
            if let Some(order_slot) = self.orders.get_mut(slot) {
                *order_slot = SortOrder::Radix(order);
            }
        }
        self.pack()
    }

    /// Replaces the viewport size and repacks.
    ///
    /// # Errors
    ///
    /// Propagates packing errors; the previous primitive is retained.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<bool, SplatError> {
        if width == self.width && height == self.height {
            return Ok(false);
        }
        self.width = width;
        self.height = height;
        self.pack()?;
        Ok(true)
    }

    fn pack(&mut self) -> Result<bool, SplatError> {
        let camera = self.orbit.camera();
        let buffers = SplatBuffers::build(
            &self.scene,
            &camera,
            self.width,
            self.height,
            Some(&self.orders),
        )?;
        let globals =
            Globals::new(&camera, self.width, self.height).ok_or(SplatError::InvalidCamera {
                detail: "camera basis, field of view, or clip range is degenerate",
            })?;
        self.revision = self.revision.wrapping_add(1);
        self.primitive = Arc::new(SplatPrimitive {
            buffers: Arc::new(buffers),
            globals,
            revision: self.revision,
            draws: Arc::clone(&self.draws),
        });
        self.stats.packs = self.stats.packs.saturating_add(1);
        Ok(true)
    }

    /// The current primitive.
    #[must_use]
    pub fn primitive(&self) -> Arc<SplatPrimitive> {
        Arc::clone(&self.primitive)
    }

    /// GPU draws executed for this renderer's primitives across every revision.
    #[must_use]
    pub fn draws(&self) -> u64 {
        self.draws.load(Ordering::Relaxed)
    }

    /// Renderer counters for a receipt.
    #[must_use]
    pub fn stats(&self) -> RendererStats {
        self.stats
    }

    /// The current orbit state.
    #[must_use]
    pub fn orbit(&self) -> &splat_core::OrbitCamera {
        &self.orbit
    }

    /// Render options applied by the CPU fallback.
    #[must_use]
    pub fn options(&self) -> &RenderOptions {
        &self.options
    }

    /// Which backend [`gpu_order`](Self::gpu_order) uses.
    ///
    /// The frame path keeps the CPU worker sort; this selection covers the
    /// explicit GPU order path and parity comparisons.
    #[must_use]
    pub fn sort_backend(&self) -> sort::SortBackend {
        self.backend
    }

    /// Sorts the current keys on the GPU, for an order-parity comparison.
    ///
    /// # Errors
    ///
    /// Returns a typed error when GPU sorting is not enabled or the scene has
    /// no Gaussian set.
    pub fn gpu_order(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u32>, sort::GpuSortError> {
        self.gpu_order_with(device, queue, self.backend)
    }

    /// Sorts the current keys with an explicit backend, for an order-parity
    /// comparison between the radix, bitonic and CPU sorts.
    ///
    /// # Errors
    ///
    /// Returns a typed error when the readback fails. A GPU backend requested
    /// without [`enable_gpu_sort`](Self::enable_gpu_sort) yields an empty
    /// order, matching the previous no-pipeline behavior.
    pub fn gpu_order_with(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        backend: sort::SortBackend,
    ) -> Result<Vec<u32>, sort::GpuSortError> {
        let keys = gaussian_sort_keys(&self.scene, &self.orbit.camera()).unwrap_or_default();
        match &self.gpu_sort {
            Some(gpu) => gpu.sort_with(device, queue, backend, &keys),
            None => match backend {
                sort::SortBackend::Cpu => Ok(splat_core::radix_sort(&keys)),
                sort::SortBackend::GpuRadix | sort::SortBackend::GpuBitonic => Ok(Vec::new()),
            },
        }
    }
}

/// The `iced::widget::shader::Program` mounting a prepared primitive.
#[derive(Debug)]
pub struct SplatProgram<Message> {
    primitive: Arc<SplatPrimitive>,
    _message: std::marker::PhantomData<Message>,
}

impl<Message> SplatProgram<Message> {
    /// Wraps a prepared primitive so it can mount as a `shader` widget.
    #[must_use]
    pub fn new(primitive: Arc<SplatPrimitive>) -> Self {
        Self {
            primitive,
            _message: std::marker::PhantomData,
        }
    }
}

impl<Message: 'static> Program<Message> for SplatProgram<Message> {
    type State = ();
    type Primitive = SplatPrimitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        (*self.primitive).clone()
    }
}

/// The GPU path compiled into this build.
#[must_use]
pub const fn gpu_path() -> &'static str {
    "wgpu-27"
}
