//! Opaque indexed triangle mesh depth-buffer rasterizer.

use crate::camera::View;
use crate::math::{self, Vec3};
use crate::primitive::TriangleMesh;
use crate::sort::worker_thread_count;

use super::tile::{clamp_screen_bounds, edge};
use super::{Frame, Viewport};

/// Minimum opaque mesh faces before enabling parallel depth-buffer raster.
const PARALLEL_MESH_FACE_THRESHOLD: usize = 16_384;
/// Maximum viewport pixels for per-thread mesh depth-buffer copies (~6 MB/thread).
const PARALLEL_MESH_MAX_PIXELS: usize = 262_144;

/// Per-pixel `(depth, content_tie_break_hash)` slot.
pub(super) type DepthSlot = (f32, u64);

#[derive(Clone, Copy, Debug)]
struct ClipVertex {
    position: Vec3,
    color: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
struct ProjectedVertex {
    screen: [f32; 2],
    depth: f32,
    color: [f32; 4],
}

/// Thread-local depth and colour target for parallel opaque mesh rasterization.
struct MeshTarget<'a> {
    viewport: Viewport,
    width: usize,
    depth: &'a mut [DepthSlot],
    color: &'a mut [[f32; 3]],
}

impl Frame {
    pub(super) fn draw_mesh(&mut self, view: &View, mesh: &TriangleMesh, depth: &mut [DepthSlot]) {
        let face_count = mesh.faces.len();
        let pixel_count = self.color.len();
        debug_assert_eq!(depth.len(), pixel_count);
        if face_count == 0 {
            return;
        }
        let threads = worker_thread_count(face_count, PARALLEL_MESH_FACE_THRESHOLD / 2);
        if face_count < PARALLEL_MESH_FACE_THRESHOLD
            || threads <= 1
            || pixel_count > PARALLEL_MESH_MAX_PIXELS
        {
            for (face_index, face) in mesh.faces.iter().enumerate() {
                self.draw_mesh_face(view, mesh, face_index, *face, depth);
            }
            debug_assert!(self.opaque_pixels <= pixel_count);
            return;
        }

        let chunk_size = face_count.div_ceil(threads);
        let width = self.width;
        let viewport = self.viewport;
        let mut results: Vec<(Vec<DepthSlot>, Vec<[f32; 3]>)> = Vec::with_capacity(threads);
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(threads);
            let mut start = 0_usize;
            while start < face_count {
                let end = start.saturating_add(chunk_size).min(face_count);
                handles.push(scope.spawn(move || {
                    let mut local_depth = vec![(f32::INFINITY, u64::MAX); pixel_count];
                    let mut local_color = vec![[0.0_f32; 3]; pixel_count];
                    let mut target = MeshTarget {
                        viewport,
                        width,
                        depth: &mut local_depth,
                        color: &mut local_color,
                    };
                    for face_index in start..end {
                        raster_mesh_face_into(
                            view,
                            mesh,
                            face_index,
                            mesh.faces[face_index],
                            &mut target,
                        );
                    }
                    (local_depth, local_color)
                }));
                start = end;
            }
            for handle in handles {
                if let Ok(part) = handle.join() {
                    results.push(part);
                }
            }
        });

        for (local_depth, local_color) in results {
            for y in 0..self.height {
                let row = y.saturating_mul(width);
                for x in 0..width {
                    let index = row.saturating_add(x);
                    let candidate = local_depth[index];
                    if !candidate.0.is_finite() {
                        continue;
                    }
                    let slot = &mut depth[index];
                    if candidate.0 < slot.0 || (candidate.0 == slot.0 && candidate.1 < slot.1) {
                        *slot = candidate;
                        self.write_opaque(x, y, index, local_color[index]);
                    }
                }
            }
        }
        debug_assert!(self.opaque_pixels <= pixel_count);
    }

    fn draw_mesh_face(
        &mut self,
        view: &View,
        mesh: &TriangleMesh,
        face_index: usize,
        face: [u32; 3],
        depth: &mut [DepthSlot],
    ) {
        debug_assert_eq!(depth.len(), self.color.len());
        let Some(mut vertices) = mesh_vertices(mesh, face) else {
            return;
        };
        let face_color = mesh
            .face_colors
            .get(face_index)
            .copied()
            .filter(|color| color.iter().all(|value| value.is_finite()));
        for vertex in &mut vertices {
            vertex.position = view.view_position(vertex.position);
        }
        let (clipped, clipped_len) = clip_near(&vertices, view.near);
        if clipped_len < 3 {
            return;
        }
        debug_assert!(clipped_len <= 4);
        for fan in 1..clipped_len.saturating_sub(1) {
            let triangle = [clipped[0], clipped[fan], clipped[fan.saturating_add(1)]];
            self.raster_triangle(view, triangle, face_color, depth);
        }
    }

    fn raster_triangle(
        &mut self,
        view: &View,
        triangle: [ClipVertex; 3],
        face_color: Option<[f32; 4]>,
        depth: &mut [DepthSlot],
    ) {
        debug_assert!(self.width > 0 && self.height > 0);
        let mut projected = [
            project_clip_vertex(view, triangle[0]),
            project_clip_vertex(view, triangle[1]),
            project_clip_vertex(view, triangle[2]),
        ];
        let mut area = edge(
            projected[0].screen,
            projected[1].screen,
            projected[2].screen,
        );
        if !area.is_finite() || area.abs() < 1.0e-6 {
            return;
        }
        if area < 0.0 {
            projected.swap(1, 2);
            area = -area;
        }
        let min_x_f = projected[0].screen[0]
            .min(projected[1].screen[0])
            .min(projected[2].screen[0]);
        let max_x_f = projected[0].screen[0]
            .max(projected[1].screen[0])
            .max(projected[2].screen[0]);
        let min_y_f = projected[0].screen[1]
            .min(projected[1].screen[1])
            .min(projected[2].screen[1]);
        let max_y_f = projected[0].screen[1]
            .max(projected[1].screen[1])
            .max(projected[2].screen[1]);
        let Some(bounds) = clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, self.viewport)
        else {
            return;
        };
        let key = triangle_key(&projected);
        let inverse_depths = [
            1.0 / projected[0].depth,
            1.0 / projected[1].depth,
            1.0 / projected[2].depth,
        ];
        for y in bounds.y0..=bounds.y1 {
            let row = y.saturating_mul(self.width);
            let py = y as f32 + 0.5;
            for x in bounds.x0..=bounds.x1 {
                let point = [x as f32 + 0.5, py];
                let w0 = edge(projected[1].screen, projected[2].screen, point);
                let w1 = edge(projected[2].screen, projected[0].screen, point);
                let w2 = edge(projected[0].screen, projected[1].screen, point);
                if w0 < -1.0e-6 || w1 < -1.0e-6 || w2 < -1.0e-6 {
                    continue;
                }
                let b0 = w0 / area;
                let b1 = w1 / area;
                let b2 = w2 / area;
                let inverse_z =
                    b0 * inverse_depths[0] + b1 * inverse_depths[1] + b2 * inverse_depths[2];
                if !inverse_z.is_finite() || inverse_z <= 0.0 {
                    continue;
                }
                let z = 1.0 / inverse_z;
                let index = row.saturating_add(x);
                let slot = &mut depth[index];
                if z > slot.0 || (z == slot.0 && key >= slot.1) {
                    continue;
                }
                let color = triangle_pixel_color(
                    face_color,
                    &projected,
                    [b0, b1, b2],
                    inverse_depths,
                    inverse_z,
                );
                if !color.iter().all(|value| value.is_finite()) {
                    continue;
                }
                *slot = (z, key);
                self.write_opaque(x, y, index, color);
            }
        }
        debug_assert!(self.opaque_pixels <= self.transmittance.len());
    }
}

fn raster_mesh_face_into(
    view: &View,
    mesh: &TriangleMesh,
    face_index: usize,
    face: [u32; 3],
    target: &mut MeshTarget<'_>,
) {
    debug_assert!(target.width > 0);
    let Some(mut vertices) = mesh_vertices(mesh, face) else {
        return;
    };
    let face_color = mesh
        .face_colors
        .get(face_index)
        .copied()
        .filter(|color| color.iter().all(|value| value.is_finite()));
    for vertex in &mut vertices {
        vertex.position = view.view_position(vertex.position);
    }
    let (clipped, clipped_len) = clip_near(&vertices, view.near);
    if clipped_len < 3 {
        return;
    }
    for fan in 1..clipped_len.saturating_sub(1) {
        let triangle = [clipped[0], clipped[fan], clipped[fan.saturating_add(1)]];
        let mut projected = [
            project_clip_vertex(view, triangle[0]),
            project_clip_vertex(view, triangle[1]),
            project_clip_vertex(view, triangle[2]),
        ];
        let mut area = edge(
            projected[0].screen,
            projected[1].screen,
            projected[2].screen,
        );
        if !area.is_finite() || area.abs() < 1.0e-6 {
            continue;
        }
        if area < 0.0 {
            projected.swap(1, 2);
            area = -area;
        }
        let min_x_f = projected[0].screen[0]
            .min(projected[1].screen[0])
            .min(projected[2].screen[0]);
        let max_x_f = projected[0].screen[0]
            .max(projected[1].screen[0])
            .max(projected[2].screen[0]);
        let min_y_f = projected[0].screen[1]
            .min(projected[1].screen[1])
            .min(projected[2].screen[1]);
        let max_y_f = projected[0].screen[1]
            .max(projected[1].screen[1])
            .max(projected[2].screen[1]);
        let Some(bounds) = clamp_screen_bounds(min_x_f, max_x_f, min_y_f, max_y_f, target.viewport)
        else {
            continue;
        };
        let key = triangle_key(&projected);
        let inverse_depths = [
            1.0 / projected[0].depth,
            1.0 / projected[1].depth,
            1.0 / projected[2].depth,
        ];
        for y in bounds.y0..=bounds.y1 {
            let row = y.saturating_mul(target.width);
            let py = y as f32 + 0.5;
            for x in bounds.x0..=bounds.x1 {
                let point = [x as f32 + 0.5, py];
                let w0 = edge(projected[1].screen, projected[2].screen, point);
                let w1 = edge(projected[2].screen, projected[0].screen, point);
                let w2 = edge(projected[0].screen, projected[1].screen, point);
                if w0 < -1.0e-6 || w1 < -1.0e-6 || w2 < -1.0e-6 {
                    continue;
                }
                let b0 = w0 / area;
                let b1 = w1 / area;
                let b2 = w2 / area;
                let inverse_z =
                    b0 * inverse_depths[0] + b1 * inverse_depths[1] + b2 * inverse_depths[2];
                if !inverse_z.is_finite() || inverse_z <= 0.0 {
                    continue;
                }
                let z = 1.0 / inverse_z;
                let index = row.saturating_add(x);
                let slot = &mut target.depth[index];
                if z > slot.0 || (z == slot.0 && key >= slot.1) {
                    continue;
                }
                let color = triangle_pixel_color(
                    face_color,
                    &projected,
                    [b0, b1, b2],
                    inverse_depths,
                    inverse_z,
                );
                if !color.iter().all(|value| value.is_finite()) {
                    continue;
                }
                *slot = (z, key);
                target.color[index] = color;
            }
        }
    }
    debug_assert_eq!(target.depth.len(), target.color.len());
}

#[inline]
fn triangle_pixel_color(
    face_color: Option<[f32; 4]>,
    projected: &[ProjectedVertex; 3],
    bary: [f32; 3],
    inverse_depths: [f32; 3],
    inverse_z: f32,
) -> [f32; 3] {
    match face_color {
        Some(color) => [color[0], color[1], color[2]],
        None => {
            let w0 = bary[0] * inverse_depths[0] / inverse_z;
            let w1 = bary[1] * inverse_depths[1] / inverse_z;
            let w2 = bary[2] * inverse_depths[2] / inverse_z;
            [
                w0 * projected[0].color[0]
                    + w1 * projected[1].color[0]
                    + w2 * projected[2].color[0],
                w0 * projected[0].color[1]
                    + w1 * projected[1].color[1]
                    + w2 * projected[2].color[1],
                w0 * projected[0].color[2]
                    + w1 * projected[1].color[2]
                    + w2 * projected[2].color[2],
            ]
        }
    }
}

#[inline]
fn project_clip_vertex(view: &View, vertex: ClipVertex) -> ProjectedVertex {
    let projected = view.project_view_position(vertex.position);
    ProjectedVertex {
        screen: [projected.x, projected.y],
        depth: projected.depth,
        color: vertex.color,
    }
}

#[inline]
fn mesh_vertices(mesh: &TriangleMesh, face: [u32; 3]) -> Option<[ClipVertex; 3]> {
    let mut vertices = [ClipVertex {
        position: [0.0; 3],
        color: [1.0; 4],
    }; 3];
    for (index, &vertex_index) in face.iter().enumerate() {
        let idx = usize::try_from(vertex_index).ok()?;
        let vertex = mesh.vertices.get(idx)?;
        if !math::is_finite3(vertex.position) {
            return None;
        }
        vertices[index] = ClipVertex {
            position: vertex.position,
            color: vertex.color,
        };
    }
    Some(vertices)
}

/// Stack-allocated Sutherland-Hodgman near-plane clip (max 4 output vertices).
#[inline]
fn clip_near(vertices: &[ClipVertex; 3], near: f32) -> ([ClipVertex; 4], usize) {
    debug_assert!(near > 0.0);
    let mut output = [ClipVertex {
        position: [0.0; 3],
        color: [0.0; 4],
    }; 4];
    let mut count = 0_usize;
    for index in 0..3 {
        let current = vertices[index];
        let next = vertices[index.wrapping_add(1) % 3];
        let is_current_inside = current.position[2] >= near;
        let is_next_inside = next.position[2] >= near;
        if is_current_inside && count < 4 {
            output[count] = current;
            count = count.wrapping_add(1);
        }
        if is_current_inside != is_next_inside {
            let denominator = next.position[2] - current.position[2];
            if denominator.abs() > f32::EPSILON && count < 4 {
                let t = ((near - current.position[2]) / denominator).clamp(0.0, 1.0);
                output[count] = ClipVertex {
                    position: [
                        current.position[0] + (next.position[0] - current.position[0]) * t,
                        current.position[1] + (next.position[1] - current.position[1]) * t,
                        current.position[2] + (next.position[2] - current.position[2]) * t,
                    ],
                    color: [
                        current.color[0] + (next.color[0] - current.color[0]) * t,
                        current.color[1] + (next.color[1] - current.color[1]) * t,
                        current.color[2] + (next.color[2] - current.color[2]) * t,
                        current.color[3] + (next.color[3] - current.color[3]) * t,
                    ],
                };
                count = count.wrapping_add(1);
            }
        }
    }
    debug_assert!(count <= 4);
    (output, count)
}

/// Content hash used to resolve exact depth ties independently of submission
/// order. Two triangles at exactly equal depth pick the lower hash.
fn triangle_key(projected: &[ProjectedVertex; 3]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for vertex in projected {
        for value in vertex
            .screen
            .iter()
            .chain(std::iter::once(&vertex.depth))
            .chain(vertex.color.iter())
        {
            hash ^= u64::from(value.to_bits());
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}
