//! Deterministic CPU rasterizers producing RGBA8.
//!
//! The blended path composites Gaussians (EWA footprint) and soft triangles
//! (Triangle Splatting window function) front to back. The opaque path is a
//! scanline edge-function rasterizer with a depth buffer, used for meshes
//! where tiny-skia-style 2D drawing has no depth test.

use crate::camera::{Camera, View};
use crate::chunks::ChunkLayout;
use crate::error::SplatError;
use crate::lod::{LodOptions, select_lod};
use crate::math::{self, Vec3};
use crate::primitive::{
    Gaussian, PrimitiveSet, SH_MAX_DEGREE, ShCoefficients, SoftTriangle, SplatScene, TriangleMesh,
};
use crate::sort::sort_scene;

/// Output image dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn pixel_count(self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

/// A straight-alpha RGBA8 image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    /// Builds an image from raw RGBA bytes, validating its length.
    #[must_use]
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let expected = usize::try_from(width as u64 * height as u64 * 4).ok()?;
        if pixels.len() != expected {
            return None;
        }
        Some(Self {
            width,
            height,
            pixels,
        })
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[must_use]
    pub fn as_raw(&self) -> &[u8] {
        &self.pixels
    }

    #[must_use]
    pub fn into_raw(self) -> Vec<u8> {
        self.pixels
    }

    /// Reads one pixel, or `None` outside the image.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = usize::try_from((y as u64 * self.width as u64 + x as u64) * 4).ok()?;
        Some([
            self.pixels[offset],
            self.pixels[offset + 1],
            self.pixels[offset + 2],
            self.pixels[offset + 3],
        ])
    }
}

/// Raster configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOptions {
    /// Background composited behind the scene, straight-alpha RGBA8.
    pub background: [u8; 4],
    /// Maximum output pixels; a bounded-input guard for callers.
    pub max_pixels: u64,
    /// Per-primitive alpha below this is skipped (default `1 / 255`).
    pub min_alpha: f32,
    /// Highest spherical-harmonics degree evaluated per primitive.
    ///
    /// Values above 3 are clamped to 3. Degree 0 skips the rest term entirely
    /// while keeping the stored coefficients for later frames.
    pub max_sh_degree: u8,
    /// Optional CPU level-of-detail selection.
    ///
    /// `None` keeps every primitive and sorts the whole scene. `Some` applies
    /// opacity, projected-size and viewport culling plus a global splat budget
    /// before rasterizing; see [`crate::lod`].
    pub lod: Option<LodOptions>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            background: [0, 0, 0, 0],
            max_pixels: 16 * 1024 * 1024,
            min_alpha: 1.0 / 255.0,
            max_sh_degree: SH_MAX_DEGREE,
            lod: None,
        }
    }
}

/// Renders `scene` with `camera` into a `viewport`-sized RGBA8 image.
///
/// Sets are composited in scene order. Opaque mesh sets share one depth buffer
/// and write opaque coverage; blended sets composite over whatever is already
/// present. Output is byte-stable for a fixed scene, camera, viewport and set
/// of options.
///
/// # Errors
///
/// Returns a typed error for degenerate cameras, empty or oversized viewports,
/// and invalid pixel budgets.
pub fn render_scene(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
) -> Result<RgbaImage, SplatError> {
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "splat.frame",
        component = "splat-core",
        width = u64::from(viewport.width),
        height = u64::from(viewport.height)
    )
    .entered();
    validate_render_target(viewport, options)?;
    let selection = match &options.lod {
        Some(lod) => Some(select_lod(scene, camera, viewport, lod)?),
        None => None,
    };
    render_with_selection(scene, camera, viewport, options, selection)
}

/// Renders with a prebuilt spatial chunk layout.
///
/// `options.lod` must be set; the layout replaces the full per-primitive scan
/// with only the chunks that can touch the viewport. Requires
/// [`crate::chunks::ChunkLayout::build`] from the same scene. Without LOD
/// options the chunk layout cannot change the submission, so the call is
/// refused instead of silently ignoring it.
///
/// # Errors
///
/// Returns [`SplatError::InvalidChunking`] for a missing LOD option or a
/// layout built for a different scene, plus every error from [`render_scene`].
pub fn render_scene_with_chunks(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
    chunks: &ChunkLayout,
) -> Result<RgbaImage, SplatError> {
    validate_render_target(viewport, options)?;
    let Some(lod) = &options.lod else {
        return Err(SplatError::InvalidChunking {
            detail: "chunked rendering requires lod options",
        });
    };
    let selection = Some(crate::lod::select_lod_with_chunks(
        scene, chunks, camera, viewport, lod,
    )?);
    render_with_selection(scene, camera, viewport, options, selection)
}

fn validate_render_target(viewport: Viewport, options: &RenderOptions) -> Result<(), SplatError> {
    if viewport.width == 0
        || viewport.height == 0
        || viewport.width > u32::from(u16::MAX)
        || viewport.height > u32::from(u16::MAX)
    {
        return Err(SplatError::InvalidViewport {
            width: viewport.width,
            height: viewport.height,
        });
    }
    let pixel_count = viewport.pixel_count();
    if pixel_count > options.max_pixels {
        return Err(SplatError::PixelBudgetExceeded {
            pixels: pixel_count,
            limit: options.max_pixels,
        });
    }
    Ok(())
}

fn render_with_selection(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &RenderOptions,
    selection: Option<crate::lod::LodSelection>,
) -> Result<RgbaImage, SplatError> {
    let view = camera.require_view(viewport.width, viewport.height)?;
    let sorted = if selection.is_none() {
        Some(sort_scene(scene, camera)?)
    } else {
        None
    };
    let pixel_count = viewport.pixel_count();
    let count = usize::try_from(pixel_count).map_err(|_| SplatError::PixelBudgetExceeded {
        pixels: pixel_count,
        limit: options.max_pixels,
    })?;
    let mut frame = Frame::new(count);
    let mut depth: Option<Vec<DepthSlot>> = None;
    {
        #[cfg(feature = "tracing")]
        let _raster_span = tracing::info_span!(
            "splat.raster",
            component = "splat-core",
            sets = scene.sets().len() as u64
        )
        .entered();
        for (set_index, set) in scene.sets().iter().enumerate() {
            match set {
                PrimitiveSet::Gaussians(items) => {
                    let order: Vec<u32> = selection
                        .as_ref()
                        .and_then(|selection| selection.indices(set_index))
                        .or_else(|| sorted.as_ref().and_then(|sorted| sorted.indices(set_index)))
                        .map_or_else(|| (0..items.len() as u32).collect(), <[u32]>::to_vec);
                    for index in order {
                        if let Some(gaussian) = items.get(index as usize) {
                            frame.draw_gaussian(
                                &view,
                                viewport,
                                gaussian,
                                options.min_alpha,
                                options.max_sh_degree,
                            );
                        }
                    }
                }
                PrimitiveSet::SoftTriangles(items) => {
                    let order: Vec<u32> = selection
                        .as_ref()
                        .and_then(|selection| selection.indices(set_index))
                        .or_else(|| sorted.as_ref().and_then(|sorted| sorted.indices(set_index)))
                        .map_or_else(|| (0..items.len() as u32).collect(), <[u32]>::to_vec);
                    for index in order {
                        if let Some(triangle) = items.get(index as usize) {
                            frame.draw_soft_triangle(
                                &view,
                                viewport,
                                triangle,
                                options.min_alpha,
                                options.max_sh_degree,
                            );
                        }
                    }
                }
                PrimitiveSet::Mesh(mesh) => {
                    let buffer = depth.get_or_insert_with(|| vec![(f32::INFINITY, u64::MAX); count]);
                    frame.draw_mesh(&view, viewport, mesh, buffer);
                }
            }
            if frame.is_fully_opaque() {
                break;
            }
        }
    }
    #[cfg(feature = "tracing")]
    let _resolve_span = tracing::info_span!("splat.resolve", component = "splat-core").entered();
    Ok(frame.resolve(viewport, options.background))
}

struct Frame {
    color: Vec<[f32; 3]>,
    transmittance: Vec<f32>,
}

impl Frame {
    fn new(count: usize) -> Self {
        Self {
            color: vec![[0.0; 3]; count],
            transmittance: vec![1.0; count],
        }
    }

    fn is_fully_opaque(&self) -> bool {
        self.transmittance.iter().all(|value| *value <= 1.0e-6)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn pixel_index(&self, x: i64, y: i64, viewport: Viewport) -> Option<usize> {
        if x < 0 || y < 0 || x >= i64::from(viewport.width) || y >= i64::from(viewport.height) {
            return None;
        }
        usize::try_from(y as u64 * u64::from(viewport.width) + x as u64).ok()
    }

    fn blend(&mut self, index: usize, color: [f32; 3], alpha: f32) {
        let transmittance = self.transmittance[index];
        if alpha <= 0.0 || transmittance <= 0.0 {
            return;
        }
        let weight = transmittance * alpha;
        for channel in 0..3 {
            self.color[index][channel] += weight * color[channel];
        }
        self.transmittance[index] = transmittance * (1.0 - alpha);
    }

    fn write_opaque(&mut self, index: usize, color: [f32; 3]) {
        self.color[index] = color;
        self.transmittance[index] = 0.0;
    }

    fn resolve(&self, viewport: Viewport, background: [u8; 4]) -> RgbaImage {
        let background_rgb = [
            f32::from(background[0]) / 255.0,
            f32::from(background[1]) / 255.0,
            f32::from(background[2]) / 255.0,
        ];
        let background_alpha = f32::from(background[3]) / 255.0;
        let mut pixels = Vec::with_capacity(self.color.len() * 4);
        for (index, premultiplied) in self.color.iter().enumerate() {
            let transmittance = self.transmittance[index].clamp(0.0, 1.0);
            let alpha = 1.0 - transmittance;
            let red = premultiplied[0] + background_rgb[0] * transmittance;
            let green = premultiplied[1] + background_rgb[1] * transmittance;
            let blue = premultiplied[2] + background_rgb[2] * transmittance;
            let output_alpha = alpha + background_alpha * transmittance;
            pixels.extend_from_slice(&[to_u8(red), to_u8(green), to_u8(blue), to_u8(output_alpha)]);
        }
        RgbaImage {
            width: viewport.width,
            height: viewport.height,
            pixels,
        }
    }

    fn draw_gaussian(
        &mut self,
        view: &View,
        viewport: Viewport,
        gaussian: &Gaussian,
        min_alpha: f32,
        max_sh_degree: u8,
    ) {
        if !math::is_finite3(gaussian.position) || !math::is_finite3(gaussian.scale) {
            return;
        }
        if !gaussian.opacity.is_finite() || !math::is_finite3(gaussian.color) {
            return;
        }
        let opacity = gaussian.opacity.clamp(0.0, 1.0);
        if opacity < min_alpha {
            return;
        }
        let colour = shaded_colour(
            gaussian.color,
            gaussian.higher_sh,
            gaussian.position,
            view.position,
            max_sh_degree,
        );
        let Some(footprint) =
            view.gaussian_footprint(gaussian.position, gaussian.scale, gaussian.rotation)
        else {
            return;
        };
        let projected = footprint.center;
        let inverse = footprint.conic;
        let radius = footprint.radius.ceil();
        let min_x = (projected[0] - radius).floor() as i64;
        let max_x = (projected[0] + radius).ceil() as i64;
        let min_y = (projected[1] - radius).floor() as i64;
        let max_y = (projected[1] + radius).ceil() as i64;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let Some(index) = self.pixel_index(x, y, viewport) else {
                    continue;
                };
                if self.transmittance[index] <= 1.0e-6 {
                    continue;
                }
                let dx = (x as f32 + 0.5) - projected[0];
                let dy = (y as f32 + 0.5) - projected[1];
                let power = -0.5
                    * (inverse[0] * dx * dx + 2.0 * inverse[1] * dx * dy + inverse[2] * dy * dy);
                if power < -4.5 {
                    continue;
                }
                let alpha = opacity * power.exp();
                if alpha < min_alpha {
                    continue;
                }
                self.blend(index, colour, alpha);
            }
        }
    }

    fn draw_soft_triangle(
        &mut self,
        view: &View,
        viewport: Viewport,
        triangle: &SoftTriangle,
        min_alpha: f32,
        max_sh_degree: u8,
    ) {
        if !triangle.opacity.is_finite()
            || !triangle.sigma.is_finite()
            || !math::is_finite3(triangle.color)
        {
            return;
        }
        let opacity = triangle.opacity.clamp(0.0, 1.0);
        if opacity < min_alpha {
            return;
        }
        let centroid = [
            (triangle.vertices[0][0] + triangle.vertices[1][0] + triangle.vertices[2][0]) / 3.0,
            (triangle.vertices[0][1] + triangle.vertices[1][1] + triangle.vertices[2][1]) / 3.0,
            (triangle.vertices[0][2] + triangle.vertices[1][2] + triangle.vertices[2][2]) / 3.0,
        ];
        let colour = shaded_colour(
            triangle.color,
            triangle.higher_sh,
            centroid,
            view.position,
            max_sh_degree,
        );
        let mut points = [[0.0_f32; 2]; 3];
        for (index, vertex) in triangle.vertices.iter().enumerate() {
            if !math::is_finite3(*vertex) {
                return;
            }
            let view_position = view.view_position(*vertex);
            if !(view_position[2] > view.near) {
                return;
            }
            let projected = view.project_view_position(view_position);
            if !projected.x.is_finite() || !projected.y.is_finite() {
                return;
            }
            points[index] = [projected.x, projected.y];
        }
        let Some(window) = SoftTriangleWindow::new(points, triangle.sigma) else {
            return;
        };
        let min_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min)
            .floor() as i64;
        let max_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i64;
        let min_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min)
            .floor() as i64;
        let max_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i64;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let Some(index) = self.pixel_index(x, y, viewport) else {
                    continue;
                };
                if self.transmittance[index] <= 1.0e-6 {
                    continue;
                }
                let point = [x as f32 + 0.5, y as f32 + 0.5];
                let coverage = window.coverage_at(point);
                if coverage <= 0.0 {
                    continue;
                }
                let alpha = opacity * coverage;
                if alpha < min_alpha {
                    continue;
                }
                self.blend(index, colour, alpha);
            }
        }
    }

    fn draw_mesh(
        &mut self,
        view: &View,
        viewport: Viewport,
        mesh: &TriangleMesh,
        depth: &mut [DepthSlot],
    ) {
        for (face_index, face) in mesh.faces.iter().enumerate() {
            let Some(mut vertices) = mesh_vertices(mesh, *face) else {
                continue;
            };
            let face_color = mesh
                .face_colors
                .get(face_index)
                .copied()
                .filter(|color| color.iter().all(|value| value.is_finite()));
            for vertex in &mut vertices {
                vertex.position = view.view_position(vertex.position);
            }
            let clipped = clip_near(&vertices, view.near);
            if clipped.len() < 3 {
                continue;
            }
            for fan in 1..clipped.len() - 1 {
                let triangle = [clipped[0], clipped[fan], clipped[fan + 1]];
                self.raster_triangle(view, viewport, triangle, face_color, depth);
            }
        }
    }

    fn raster_triangle(
        &mut self,
        view: &View,
        viewport: Viewport,
        triangle: [ClipVertex; 3],
        face_color: Option<[f32; 4]>,
        depth: &mut [DepthSlot],
    ) {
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
        let min_x = projected
            .iter()
            .map(|vertex| vertex.screen[0])
            .fold(f32::INFINITY, f32::min)
            .floor() as i64;
        let max_x = projected
            .iter()
            .map(|vertex| vertex.screen[0])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i64;
        let min_y = projected
            .iter()
            .map(|vertex| vertex.screen[1])
            .fold(f32::INFINITY, f32::min)
            .floor() as i64;
        let max_y = projected
            .iter()
            .map(|vertex| vertex.screen[1])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i64;
        let key = triangle_key(&projected);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let point = [x as f32 + 0.5, y as f32 + 0.5];
                let w0 = edge(projected[1].screen, projected[2].screen, point);
                let w1 = edge(projected[2].screen, projected[0].screen, point);
                let w2 = edge(projected[0].screen, projected[1].screen, point);
                if w0 < -1.0e-6 || w1 < -1.0e-6 || w2 < -1.0e-6 {
                    continue;
                }
                let b0 = w0 / area;
                let b1 = w1 / area;
                let b2 = w2 / area;
                let inverse_depths = [
                    1.0 / projected[0].depth,
                    1.0 / projected[1].depth,
                    1.0 / projected[2].depth,
                ];
                let inverse_z =
                    b0 * inverse_depths[0] + b1 * inverse_depths[1] + b2 * inverse_depths[2];
                if !(inverse_z > 0.0) || !inverse_z.is_finite() {
                    continue;
                }
                let z = 1.0 / inverse_z;
                let Some(index) = self.pixel_index(x, y, viewport) else {
                    continue;
                };
                let slot = &mut depth[index];
                if z > slot.0 || (z == slot.0 && key >= slot.1) {
                    continue;
                }
                let color = match face_color {
                    Some(color) => [color[0], color[1], color[2]],
                    None => {
                        let weights = [
                            b0 * inverse_depths[0] / inverse_z,
                            b1 * inverse_depths[1] / inverse_z,
                            b2 * inverse_depths[2] / inverse_z,
                        ];
                        let mut color = [0.0_f32; 3];
                        for channel in 0..3 {
                            color[channel] = weights[0] * projected[0].color[channel]
                                + weights[1] * projected[1].color[channel]
                                + weights[2] * projected[2].color[channel];
                        }
                        color
                    }
                };
                if !color.iter().all(|value| value.is_finite()) {
                    continue;
                }
                *slot = (z, key);
                self.write_opaque(index, color);
            }
        }
    }
}

type DepthSlot = (f32, u64);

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

fn project_clip_vertex(view: &View, vertex: ClipVertex) -> ProjectedVertex {
    let projected = view.project_view_position(vertex.position);
    ProjectedVertex {
        screen: [projected.x, projected.y],
        depth: projected.depth,
        color: vertex.color,
    }
}

fn mesh_vertices(mesh: &TriangleMesh, face: [u32; 3]) -> Option<[ClipVertex; 3]> {
    let mut vertices = [ClipVertex {
        position: [0.0; 3],
        color: [1.0; 4],
    }; 3];
    for (index, vertex_index) in face.iter().enumerate() {
        let vertex = mesh.vertices.get(*vertex_index as usize)?;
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

fn clip_near(vertices: &[ClipVertex; 3], near: f32) -> Vec<ClipVertex> {
    let mut output = Vec::with_capacity(4);
    for index in 0..3 {
        let current = vertices[index];
        let next = vertices[(index + 1) % 3];
        let current_inside = current.position[2] >= near;
        let next_inside = next.position[2] >= near;
        if current_inside {
            output.push(current);
        }
        if current_inside != next_inside {
            let denominator = next.position[2] - current.position[2];
            if denominator.abs() > f32::EPSILON {
                let t = ((near - current.position[2]) / denominator).clamp(0.0, 1.0);
                output.push(ClipVertex {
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
                });
            }
        }
    }
    output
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

fn edge(a: [f32; 2], b: [f32; 2], point: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt()
}

/// The Triangle Splatting coverage window for one projected triangle.
///
/// `coverage_at` is 1 at the incenter, 0 on the edges and outside, and follows
/// `(phi / phi_incenter)^sigma` inside. The ratio is scale invariant, so one
/// sigma works at every depth once the vertices are projected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftTriangleWindow {
    points: [[f32; 2]; 3],
    phi_incenter: f32,
    sigma: f32,
}

impl SoftTriangleWindow {
    /// Builds the window for projected counter-clockwise or clockwise points.
    ///
    /// Returns `None` for a non-finite sigma, a zero-area triangle, or a
    /// triangle whose incenter cannot be resolved.
    #[must_use]
    pub fn new(mut points: [[f32; 2]; 3], sigma: f32) -> Option<Self> {
        if !sigma.is_finite() {
            return None;
        }
        let area = edge(points[0], points[1], points[2]);
        if !area.is_finite() || area.abs() < 1.0e-6 {
            return None;
        }
        if area < 0.0 {
            points.swap(1, 2);
        }
        let lengths = [
            distance(points[1], points[2]),
            distance(points[2], points[0]),
            distance(points[0], points[1]),
        ];
        let perimeter = lengths[0] + lengths[1] + lengths[2];
        if !perimeter.is_finite() || perimeter <= 1.0e-6 {
            return None;
        }
        let incenter = [
            (points[0][0] * lengths[0] + points[1][0] * lengths[1] + points[2][0] * lengths[2])
                / perimeter,
            (points[0][1] * lengths[0] + points[1][1] * lengths[1] + points[2][1] * lengths[2])
                / perimeter,
        ];
        let phi_incenter = phi(points, incenter);
        if !phi_incenter.is_finite() || phi_incenter >= -1.0e-6 {
            return None;
        }
        Some(Self {
            points,
            phi_incenter,
            sigma: sigma.clamp(0.0, 64.0),
        })
    }

    /// The projected points in the window's canonical winding.
    #[must_use]
    pub const fn points(&self) -> [[f32; 2]; 3] {
        self.points
    }

    /// The 2D incenter, where coverage is exactly one.
    #[must_use]
    pub fn incenter(&self) -> [f32; 2] {
        let lengths = [
            distance(self.points[1], self.points[2]),
            distance(self.points[2], self.points[0]),
            distance(self.points[0], self.points[1]),
        ];
        let perimeter = lengths[0] + lengths[1] + lengths[2];
        [
            (self.points[0][0] * lengths[0]
                + self.points[1][0] * lengths[1]
                + self.points[2][0] * lengths[2])
                / perimeter,
            (self.points[0][1] * lengths[0]
                + self.points[1][1] * lengths[1]
                + self.points[2][1] * lengths[2])
                / perimeter,
        ]
    }

    /// Coverage in `[0, 1]`; zero on the edges and outside the triangle.
    #[must_use]
    pub fn coverage_at(&self, point: [f32; 2]) -> f32 {
        let signed_distance = phi(self.points, point);
        if signed_distance.is_nan() || signed_distance >= 0.0 {
            return 0.0;
        }
        if self.sigma <= 0.0 {
            return 1.0;
        }
        (signed_distance / self.phi_incenter)
            .clamp(0.0, 1.0)
            .powf(self.sigma)
    }
}

/// Triangle Splatting signed distance: negative inside, maximum over the
/// three edge-line distances.
fn phi(points: [[f32; 2]; 3], point: [f32; 2]) -> f32 {
    let mut maximum = f32::NEG_INFINITY;
    for index in 0..3 {
        let a = points[index];
        let b = points[(index + 1) % 3];
        let length = distance(a, b);
        if length <= f32::EPSILON {
            return f32::NAN;
        }
        let signed = -edge(a, b, point) / length;
        maximum = maximum.max(signed);
    }
    maximum
}

/// Adds the higher-order SH term for a camera-to-primitive direction.
fn shaded_colour(
    base: [f32; 3],
    higher_sh: Option<ShCoefficients>,
    world: Vec3,
    camera: Vec3,
    max_degree: u8,
) -> [f32; 3] {
    let Some(sh) = higher_sh else {
        return base;
    };
    let additive = sh.shade_capped(math::sub(world, camera), max_degree);
    [
        (base[0] + additive[0]).clamp(0.0, 1.0),
        (base[1] + additive[1]).clamp(0.0, 1.0),
        (base[2] + additive[2]).clamp(0.0, 1.0),
    ]
}

fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}
