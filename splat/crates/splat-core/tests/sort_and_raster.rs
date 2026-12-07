//! Deterministic sorting and CPU raster behaviour.

use splat_core::fixture;
use splat_core::primitive::{MeshVertex, PrimitiveSet, SplatScene, TriangleMesh};
use splat_core::{
    Camera, LoadLimits, PrimitiveKind, RenderOptions, SplatError, SplatFormat, Viewport,
    load_scene, quantize_depth, radix_sort, render_scene, sort_scene,
};

fn camera() -> Camera {
    Camera::look_at([0.0, 0.0, 4.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0)
}

fn gaussian_scene() -> SplatScene {
    fixture::gaussian_cloud(41, 200)
}

#[test]
fn gaussian_sort_matches_naive_comparison_sort() {
    let scene = gaussian_scene();
    let camera = camera();
    let sorted = sort_scene(&scene, &camera).expect("sorts");
    let PrimitiveSet::Gaussians(items) = &scene.sets()[0] else {
        panic!("expected Gaussians");
    };
    let mut expected: Vec<u32> = (0..items.len() as u32).collect();
    expected.sort_by_key(|&index| {
        let depth = camera
            .view_depth(items[index as usize].position)
            .expect("valid camera");
        (quantize_depth(depth, camera.near, camera.far), index)
    });
    assert_eq!(sorted.indices(0).expect("sorted"), expected.as_slice());
    assert!(sorted.is_sorted(0));
}

#[test]
fn soft_triangle_sort_uses_centroid_depth_and_matches_naive_sort() {
    let scene = fixture::soft_triangle_cloud(43, 120);
    let camera = camera();
    let sorted = sort_scene(&scene, &camera).expect("sorts");
    let PrimitiveSet::SoftTriangles(items) = &scene.sets()[0] else {
        panic!("expected soft triangles");
    };
    let mut expected: Vec<u32> = (0..items.len() as u32).collect();
    expected.sort_by_key(|&index| {
        let triangle = items[index as usize];
        let centroid = [
            (triangle.vertices[0][0] + triangle.vertices[1][0] + triangle.vertices[2][0]) / 3.0,
            (triangle.vertices[0][1] + triangle.vertices[1][1] + triangle.vertices[2][1]) / 3.0,
            (triangle.vertices[0][2] + triangle.vertices[1][2] + triangle.vertices[2][2]) / 3.0,
        ];
        let depth = camera.view_depth(centroid).expect("valid camera");
        (quantize_depth(depth, camera.near, camera.far), index)
    });
    assert_eq!(sorted.indices(0).expect("sorted"), expected.as_slice());
}

#[test]
fn opaque_mesh_never_sorts() {
    let scene = fixture::triangle_mesh(47, 6);
    let sorted = sort_scene(&scene, &camera()).expect("sorts");
    assert_eq!(sorted.order(0), Some(&splat_core::SortOrder::Submission));
    assert!(!sorted.is_sorted(0));
    assert!(sorted.indices(0).is_none());
    assert_eq!(scene.capabilities().needs_sort, false);
    assert!(scene.capabilities().has_opaque_mesh);
}

#[test]
fn opaque_mesh_respects_the_camera_transform() {
    let scene = fixture::triangle_mesh(7, 12);
    let viewport = Viewport::new(48, 32);
    let options = RenderOptions::default();
    let front = Camera::look_at([0.0, 0.0, 4.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0);
    let orbited = Camera::look_at([2.6, 0.9, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0);
    let first = render_scene(&scene, &front, viewport, &options).expect("renders");
    let second = render_scene(&scene, &orbited, viewport, &options).expect("renders");
    assert_ne!(
        first.as_raw(),
        second.as_raw(),
        "mesh vertices are world space and must follow the camera"
    );
    let covered = |image: &splat_core::RgbaImage| {
        image
            .as_raw()
            .chunks_exact(4)
            .filter(|pixel| pixel[3] == 255)
            .count()
    };
    assert!(covered(&first) > 0, "front view covers the mesh");
    let close = Camera::look_at([0.0, 0.0, 2.2], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0);
    let near = render_scene(&scene, &close, viewport, &options).expect("renders");
    assert!(
        covered(&near) > covered(&first),
        "moving closer enlarges the projected mesh"
    );
}

#[test]
fn sorting_is_deterministic() {
    let scene = gaussian_scene();
    let first = sort_scene(&scene, &camera()).expect("sorts");
    let second = sort_scene(&scene, &camera()).expect("sorts");
    assert_eq!(first, second);
}

#[test]
fn radix_sort_is_stable_for_equal_keys() {
    let keys = [5_u16, 1, 5, 0, 65_535, 256, 255, 257, 5, 0, 1];
    let order = radix_sort(&keys);
    let mut expected: Vec<u32> = (0..keys.len() as u32).collect();
    expected.sort_by_key(|&index| (keys[index as usize], index));
    assert_eq!(order, expected);
    assert!(radix_sort(&[]).is_empty());
    assert_eq!(radix_sort(&[7]), vec![0]);
}

#[test]
fn blended_raster_is_byte_stable() {
    let scene = fixture::pixel_art_grid(7);
    let camera = camera();
    let viewport = Viewport::new(48, 48);
    let options = RenderOptions::default();
    let first = render_scene(&scene, &camera, viewport, &options).expect("renders");
    let second = render_scene(&scene, &camera, viewport, &options).expect("renders");
    assert_eq!(first, second);
    assert_eq!(first.as_raw().len(), 48 * 48 * 4);
    let opaque_pixels = first
        .as_raw()
        .chunks_exact(4)
        .filter(|pixel| pixel[3] > 0)
        .count();
    assert!(opaque_pixels > 48 * 48 / 4, "panel covers a useful area");
}

#[test]
fn gaussian_center_composites_its_colour() {
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let image = render_scene(
        &scene,
        &camera,
        Viewport::new(33, 33),
        &RenderOptions::default(),
    )
    .expect("renders");
    let center = image.pixel(16, 16).expect("inside");
    assert!(center[3] > 200, "center is nearly opaque: {center:?}");
    assert!(
        center[0] > center[1] + 40,
        "center is red-dominant: {center:?}"
    );
}

#[test]
fn soft_triangles_render_coverage() {
    let scene = fixture::tiny_triangles();
    let camera = Camera::look_at([0.0, 0.0, 2.6], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let image = render_scene(
        &scene,
        &camera,
        Viewport::new(32, 32),
        &RenderOptions::default(),
    )
    .expect("renders");
    // The viewport centre lies on the shared diagonal edge of the two
    // triangles, where the window function is zero by construction. Check a
    // pixel inside the top-left triangle instead.
    let inside = image.pixel(12, 12).expect("inside");
    assert!(
        inside[3] > 150,
        "incenter neighbourhood is covered: {inside:?}"
    );
    let coloured = image
        .as_raw()
        .chunks_exact(4)
        .filter(|pixel| pixel[3] > 0)
        .count();
    assert!(coloured > 100, "triangles cover a useful area");
    let max_alpha = image.as_raw().chunks_exact(4).map(|pixel| pixel[3]).max();
    assert!(max_alpha.unwrap_or(0) > 200, "coverage reaches near-opaque");
}

fn mesh_scene(vertices: Vec<MeshVertex>, faces: Vec<[u32; 3]>) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices,
        faces,
        face_colors: Vec::new(),
    }))
}

fn crossing_scene(reverse: bool) -> SplatScene {
    let vertices = vec![
        MeshVertex {
            position: [-1.2, -1.2, -0.6],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [1.2, -1.2, 0.6],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [0.0, 1.2, -0.6],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [-1.2, -1.2, 0.6],
            color: [0.0, 0.0, 1.0, 1.0],
        },
        MeshVertex {
            position: [1.2, -1.2, -0.6],
            color: [0.0, 0.0, 1.0, 1.0],
        },
        MeshVertex {
            position: [0.0, 1.2, 0.6],
            color: [0.0, 0.0, 1.0, 1.0],
        },
    ];
    let mut faces = vec![[0, 1, 2], [3, 4, 5]];
    if reverse {
        faces.reverse();
    }
    mesh_scene(vertices, faces)
}

#[test]
fn opaque_z_buffer_is_submission_order_independent() {
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(60.0)
        .with_clip(0.1, 20.0);
    let viewport = Viewport::new(37, 31);
    let options = RenderOptions {
        background: [0, 0, 0, 255],
        ..RenderOptions::default()
    };
    let forward =
        render_scene(&crossing_scene(false), &camera, viewport, &options).expect("renders");
    let reversed =
        render_scene(&crossing_scene(true), &camera, viewport, &options).expect("renders");
    assert_eq!(
        forward.as_raw(),
        reversed.as_raw(),
        "interpenetrating triangles resolve identically in either submission order"
    );
    let centre = forward.pixel(18, 15).expect("inside");
    assert!(
        centre[0] != centre[2] || centre[0] > 0,
        "centre is covered by one of the crossing triangles: {centre:?}"
    );
}

#[test]
fn exact_depth_ties_are_resolved_by_content_not_submission_order() {
    let vertices = vec![
        MeshVertex {
            position: [-1.0, -1.0, 0.0],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [1.0, -1.0, 0.0],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [0.0, 1.0, 0.0],
            color: [1.0, 0.0, 0.0, 1.0],
        },
        MeshVertex {
            position: [-1.0, -1.0, 0.0],
            color: [0.0, 0.0, 1.0, 1.0],
        },
        MeshVertex {
            position: [1.0, -1.0, 0.0],
            color: [0.0, 0.0, 1.0, 1.0],
        },
        MeshVertex {
            position: [0.0, 1.0, 0.0],
            color: [0.0, 0.0, 1.0, 1.0],
        },
    ];
    let forward = mesh_scene(vertices.clone(), vec![[0, 1, 2], [3, 4, 5]]);
    let reversed = mesh_scene(vertices, vec![[3, 4, 5], [0, 1, 2]]);
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let viewport = Viewport::new(23, 23);
    let options = RenderOptions::default();
    assert_eq!(
        render_scene(&forward, &camera, viewport, &options)
            .expect("renders")
            .as_raw(),
        render_scene(&reversed, &camera, viewport, &options)
            .expect("renders")
            .as_raw(),
        "coplanar triangles at equal depth pick a stable winner"
    );
}

#[test]
fn viewport_errors_are_typed() {
    let scene = fixture::tiny_gaussians();
    assert!(matches!(
        render_scene(
            &scene,
            &camera(),
            Viewport::new(0, 10),
            &RenderOptions::default()
        ),
        Err(SplatError::InvalidViewport { .. })
    ));
    let budget = RenderOptions {
        max_pixels: 16,
        ..RenderOptions::default()
    };
    assert!(matches!(
        render_scene(&scene, &camera(), Viewport::new(8, 8), &budget),
        Err(SplatError::PixelBudgetExceeded { .. })
    ));
}

#[test]
fn scene_capabilities_track_primitive_kinds() {
    let gaussians = fixture::tiny_gaussians().capabilities();
    assert!(gaussians.needs_sort);
    assert!(gaussians.needs_blending);
    let mesh = fixture::triangle_mesh(3, 3).capabilities();
    assert!(!mesh.needs_sort);
    assert!(!mesh.needs_blending);
    assert_eq!(
        fixture::tiny_triangles().sets()[0].kind(),
        PrimitiveKind::SoftTriangle
    );
    assert_eq!(
        load_scene(
            &fixture::export_ply(&fixture::triangle_mesh(3, 3)).expect("exports"),
            SplatFormat::Ply,
            &LoadLimits::default()
        )
        .expect("loads")
        .sets()[0]
            .kind(),
        PrimitiveKind::OpaqueMesh
    );
}
