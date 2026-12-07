//! Triangle window, degenerate geometry, winding and near-plane edge cases.

use splat_core::primitive::{Gaussian, MeshVertex, PrimitiveSet, SoftTriangle, SplatScene, TriangleMesh};
use splat_core::{
    Camera, RenderOptions, RgbaImage, SoftTriangleWindow, Viewport, render_scene,
};

fn camera() -> Camera {
    Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0)
}

fn forward_camera() -> Camera {
    Camera::look_at([0.0, 0.0, 0.0], [0.0, 0.0, 1.0])
        .with_fov_y_degrees(60.0)
        .with_clip(1.0, 10.0)
}

fn vertex(position: [f32; 3], color: [f32; 4]) -> MeshVertex {
    MeshVertex { position, color }
}

fn mesh(vertices: Vec<MeshVertex>, faces: Vec<[u32; 3]>) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices,
        faces,
        face_colors: Vec::new(),
    }))
}

fn soft(vertices: [[f32; 3]; 3], sigma: f32) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::SoftTriangles(vec![SoftTriangle {
        vertices,
        sigma,
        opacity: 1.0,
        color: [0.9, 0.4, 0.2],
        higher_sh: None,
    }]))
}

fn render(scene: &SplatScene, camera: &Camera, width: u32, height: u32) -> RgbaImage {
    render_scene(
        scene,
        camera,
        Viewport::new(width, height),
        &RenderOptions {
            background: [0, 0, 0, 255],
            ..RenderOptions::default()
        },
    )
    .expect("renders")
}

fn covered(image: &RgbaImage, background: [u8; 4]) -> usize {
    image
        .as_raw()
        .chunks_exact(4)
        .filter(|pixel| pixel[..3] != background[..3] || pixel[3] != background[3])
        .count()
}

#[test]
fn window_is_one_at_the_incenter_and_zero_on_edges_and_outside() {
    // Right isosceles triangle with legs along +x and +y.
    let points = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
    let inradius = 10.0 - 5.0 * 2.0_f32.sqrt();
    let incenter = [inradius, inradius];
    let window = SoftTriangleWindow::new(points, 2.0).expect("window");
    assert!(
        (window.coverage_at(incenter) - 1.0).abs() <= 1.0e-5,
        "coverage at incenter: {}",
        window.coverage_at(incenter)
    );
    assert_eq!(window.coverage_at([5.0, 0.0]), 0.0, "base edge");
    assert_eq!(window.coverage_at([0.0, 5.0]), 0.0, "side edge");
    assert_eq!(window.coverage_at([0.0, 0.0]), 0.0, "vertex");
    assert_eq!(window.coverage_at([11.0, 5.0]), 0.0, "outside");
    assert_eq!(window.coverage_at([5.0, -1.0]), 0.0, "outside below");
    let midway = [
        (incenter[0] + 5.0) * 0.5,
        (incenter[1] + 0.0) * 0.5,
    ];
    let inner = window.coverage_at(midway);
    assert!(inner > 0.0 && inner < 1.0, "interior ramp: {inner}");

    let flat = SoftTriangleWindow::new(points, 0.0).expect("window");
    assert_eq!(flat.coverage_at(incenter), 1.0);
    assert_eq!(flat.coverage_at([5.0, 0.0]), 0.0);
}

#[test]
fn window_winding_and_scale_do_not_change_coverage() {
    let clockwise = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
    let counter = [[0.0, 10.0], [10.0, 0.0], [0.0, 0.0]];
    let left = SoftTriangleWindow::new(clockwise, 2.0).expect("window");
    let right = SoftTriangleWindow::new(counter, 2.0).expect("window");
    for point in [[2.0, 2.0], [5.0, 1.0], [1.0, 5.0], [12.0, 0.0]] {
        assert!(
            (left.coverage_at(point) - right.coverage_at(point)).abs() <= 1.0e-6,
            "winding changed coverage at {point:?}"
        );
    }
    let scaled = [[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]];
    let scaled = SoftTriangleWindow::new(scaled, 2.0).expect("window");
    assert!(
        (scaled.coverage_at([29.0, 29.0]) - left.coverage_at([2.9, 2.9])).abs() <= 1.0e-5,
        "uniform scaling keeps the window ratio"
    );
}

#[test]
fn window_refuses_degenerate_and_non_finite_inputs() {
    assert!(SoftTriangleWindow::new([[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 2.0).is_none());
    assert!(SoftTriangleWindow::new([[1.0, 1.0], [1.0, 1.0], [1.0, 1.0]], 2.0).is_none());
    assert!(SoftTriangleWindow::new([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], f32::NAN).is_none());
    assert!(
        SoftTriangleWindow::new([[0.0, 0.0], [f32::NAN, 0.0], [0.0, 1.0]], 2.0).is_none()
    );
}

#[test]
fn degenerate_soft_triangles_are_skipped_and_valid_neighbours_render() {
    let invalid = SplatScene::new().with_set(PrimitiveSet::SoftTriangles(vec![
        SoftTriangle {
            vertices: [[0.0, 0.0, 0.0]; 3],
            sigma: 2.0,
            opacity: 1.0,
            color: [1.0, 0.0, 0.0],
            higher_sh: None,
        },
        SoftTriangle {
            vertices: [[-0.6, -0.6, 0.0], [0.6, -0.6, 0.0], [0.0, 0.6, 0.0]],
            sigma: 2.0,
            opacity: 1.0,
            color: [0.2, 0.9, 0.3],
            higher_sh: None,
        },
    ]));
    let valid = SplatScene::new().with_set(PrimitiveSet::SoftTriangles(vec![SoftTriangle {
        vertices: [[-0.6, -0.6, 0.0], [0.6, -0.6, 0.0], [0.0, 0.6, 0.0]],
        sigma: 2.0,
        opacity: 1.0,
        color: [0.2, 0.9, 0.3],
        higher_sh: None,
    }]));
    assert_eq!(
        render(&invalid, &camera(), 32, 32).as_raw(),
        render(&valid, &camera(), 32, 32).as_raw(),
        "the zero-area triangle contributes nothing"
    );
}

#[test]
fn reversed_soft_triangle_winding_renders_identically() {
    let forward = soft([[-0.7, -0.5, 0.0], [0.7, -0.5, 0.0], [0.0, 0.7, 0.0]], 2.0);
    let reversed = soft([[0.0, 0.7, 0.0], [0.7, -0.5, 0.0], [-0.7, -0.5, 0.0]], 2.0);
    assert_eq!(
        render(&forward, &camera(), 31, 27).as_raw(),
        render(&reversed, &camera(), 31, 27).as_raw()
    );
}

#[test]
fn soft_triangles_crossing_the_near_plane_are_skipped_whole() {
    let crossing = soft(
        [[-1.0, -1.0, 0.5], [1.0, -1.0, 2.0], [0.0, 1.0, 2.0]],
        2.0,
    );
    let image = render(&crossing, &forward_camera(), 32, 32);
    assert_eq!(covered(&image, [0, 0, 0, 255]), 0, "no partial clip");
    let visible = soft([[-1.0, -1.0, 2.0], [1.0, -1.0, 2.0], [0.0, 1.0, 2.0]], 2.0);
    assert!(covered(&render(&visible, &forward_camera(), 32, 32), [0, 0, 0, 255]) > 0);
}

#[test]
fn opaque_meshes_clip_at_the_near_plane() {
    let clipped = mesh(
        vec![
            vertex([-2.0, -2.0, 0.5], [1.0, 0.0, 0.0, 1.0]),
            vertex([2.0, -2.0, 2.0], [0.0, 1.0, 0.0, 1.0]),
            vertex([0.0, 2.0, 2.0], [0.0, 0.0, 1.0, 1.0]),
        ],
        vec![[0, 1, 2]],
    );
    let front = mesh(
        vec![
            vertex([-2.0, -2.0, 2.0], [1.0, 0.0, 0.0, 1.0]),
            vertex([2.0, -2.0, 2.0], [0.0, 1.0, 0.0, 1.0]),
            vertex([0.0, 2.0, 2.0], [0.0, 0.0, 1.0, 1.0]),
        ],
        vec![[0, 1, 2]],
    );
    let clipped_pixels = covered(&render(&clipped, &forward_camera(), 48, 48), [0, 0, 0, 255]);
    let front_pixels = covered(&render(&front, &forward_camera(), 48, 48), [0, 0, 0, 255]);
    assert!(clipped_pixels > 0, "the visible part still paints");
    assert!(
        clipped_pixels < front_pixels,
        "clipping removes the part behind the near plane: {clipped_pixels} vs {front_pixels}"
    );
}

#[test]
fn reversed_opaque_winding_renders_identically() {
    let vertices = vec![
        vertex([-0.8, -0.7, 0.0], [0.9, 0.2, 0.2, 1.0]),
        vertex([0.8, -0.7, 0.0], [0.2, 0.9, 0.2, 1.0]),
        vertex([0.0, 0.8, 0.0], [0.2, 0.2, 0.9, 1.0]),
    ];
    let forward = mesh(vertices.clone(), vec![[0, 1, 2]]);
    let reversed = mesh(vertices, vec![[2, 1, 0]]);
    assert_eq!(
        render(&forward, &camera(), 40, 40).as_raw(),
        render(&reversed, &camera(), 40, 40).as_raw()
    );
}

#[test]
fn out_of_range_faces_are_skipped_not_fatal() {
    let vertices = vec![
        vertex([-0.7, -0.7, 0.0], [0.8, 0.2, 0.2, 1.0]),
        vertex([0.7, -0.7, 0.0], [0.2, 0.8, 0.2, 1.0]),
        vertex([0.0, 0.7, 0.0], [0.2, 0.2, 0.8, 1.0]),
    ];
    let with_bad = mesh(vertices.clone(), vec![[0, 1, 2], [0, 1, 99]]);
    let only_good = mesh(vertices, vec![[0, 1, 2]]);
    assert_eq!(
        render(&with_bad, &camera(), 24, 24).as_raw(),
        render(&only_good, &camera(), 24, 24).as_raw()
    );
}

#[test]
fn non_finite_mesh_geometry_skips_only_its_face() {
    let vertices = vec![
        vertex([f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0, 1.0]),
        vertex([0.7, -0.7, 0.0], [0.2, 0.8, 0.2, 1.0]),
        vertex([0.0, 0.7, 0.0], [0.2, 0.2, 0.8, 1.0]),
        vertex([-0.7, -0.7, 0.0], [0.8, 0.2, 0.2, 1.0]),
        vertex([0.7, -0.7, 0.0], [0.2, 0.8, 0.2, 1.0]),
        vertex([0.0, 0.7, 0.0], [0.2, 0.2, 0.8, 1.0]),
    ];
    let with_bad = mesh(vertices.clone(), vec![[0, 1, 2], [3, 4, 5]]);
    let only_good = mesh(vertices[3..].to_vec(), vec![[0, 1, 2]]);
    assert_eq!(
        render(&with_bad, &camera(), 24, 24).as_raw(),
        render(&only_good, &camera(), 24, 24).as_raw()
    );
}

#[test]
fn non_finite_blended_attributes_are_skipped() {
    let valid = Gaussian {
        position: [0.0, 0.0, 0.0],
        scale: [0.3; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        opacity: 1.0,
        color: [0.2, 0.9, 0.4],
        higher_sh: None,
    };
    let mut invalid = valid;
    invalid.opacity = f32::NAN;
    let mut invalid_colour = valid;
    invalid_colour.color = [f32::NAN, 0.2, 0.2];
    let scene = SplatScene::new().with_set(PrimitiveSet::Gaussians(vec![
        invalid,
        invalid_colour,
        valid,
    ]));
    let reference = SplatScene::new().with_set(PrimitiveSet::Gaussians(vec![valid]));
    assert_eq!(
        render(&scene, &camera(), 32, 32).as_raw(),
        render(&reference, &camera(), 32, 32).as_raw()
    );

    let bad_sigma = SplatScene::new().with_set(PrimitiveSet::SoftTriangles(vec![SoftTriangle {
        vertices: [[-0.6, -0.6, 0.0], [0.6, -0.6, 0.0], [0.0, 0.6, 0.0]],
        sigma: f32::NAN,
        opacity: 1.0,
        color: [1.0, 0.0, 0.0],
        higher_sh: None,
    }]));
    let image = render(&bad_sigma, &camera(), 16, 16);
    assert_eq!(covered(&image, [0, 0, 0, 255]), 0);
}

#[test]
fn empty_mesh_renders_the_background() {
    let scene = mesh(
        vec![vertex([0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 1.0])],
        Vec::new(),
    );
    let image = render(&scene, &camera(), 8, 8);
    assert!(image
        .as_raw()
        .chunks_exact(4)
        .all(|pixel| pixel == [0, 0, 0, 255]));
}

#[test]
fn mesh_face_colour_overrides_vertex_colours() {
    let scene = SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices: vec![
            vertex([-0.9, -0.9, 0.0], [1.0, 0.0, 0.0, 1.0]),
            vertex([0.9, -0.9, 0.0], [0.0, 1.0, 0.0, 1.0]),
            vertex([0.0, 0.9, 0.0], [0.0, 0.0, 1.0, 1.0]),
        ],
        faces: vec![[0, 1, 2]],
        face_colors: vec![[0.1, 0.8, 0.2, 1.0]],
    }));
    let image = render(&scene, &camera(), 32, 32);
    let center = image.pixel(16, 18).expect("inside");
    assert_eq!(center[3], 255);
    assert!(
        center[1] > center[0] + 100 && center[1] > center[2] + 100,
        "face colour is green-dominant: {center:?}"
    );
}
