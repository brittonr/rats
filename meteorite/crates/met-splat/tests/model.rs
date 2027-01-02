//! Host-side tests for the platform-neutral splat canvas model.

use met_splat::model::{
    Backend, DrawData, GAUSSIAN_STRIDE_FLOATS, MESH_STRIDE_FLOATS, SOFT_TRIANGLE_STRIDE_FLOATS, SplatLifecycle,
    WORKER_SORT_THRESHOLD, fallback_frame, fallback_frame_with_options, gaussian_sort_keys, gpu_projection_covers,
    project_draw_data, project_draw_data_with_order, select_backend, webgl_sh_degree_supported,
};
use met_splat::sort::{
    SORT_REQUEST_KIND, SORT_RESPONSE_KIND, SORT_SCENE_KIND, SORT_WORKER_SOURCE, stable_radix_order, worker_positions,
};
use splat_core::orbit::OrbitCamera;
use splat_core::{Camera, PrimitiveSet, RenderOptions, SplatError, fixture, sort_scene};

const FALLBACK_DIGEST: &str = "51e26c1d77fab6472c21d4eb04e5fff629daf464a4650016495875402556ec38";

fn camera() -> Camera {
    OrbitCamera::default().camera()
}

#[test]
fn backend_selection_prefers_webgl2_and_falls_back_on_loss() {
    assert_eq!(select_backend(true, false), Backend::WebGl2);
    assert_eq!(select_backend(true, true), Backend::Canvas2d);
    assert_eq!(select_backend(false, false), Backend::Canvas2d);
    assert_eq!(select_backend(false, true), Backend::Canvas2d);
}

#[test]
fn lifecycle_tracks_loss_restore_and_cleanup() {
    let mut lifecycle = SplatLifecycle::default();
    assert_eq!(lifecycle.state(), "normal");
    assert_eq!(lifecycle.scheduling(), "active");
    lifecycle.reduced_motion = true;
    assert_eq!(lifecycle.state(), "reduced-motion");
    assert_eq!(lifecycle.scheduling(), "quiescent");
    lifecycle.reduced_motion = false;
    lifecycle.context_lost();
    assert_eq!(lifecycle.state(), "context-lost");
    assert_eq!(lifecycle.context_generation, 1);
    lifecycle.context_restored();
    assert_eq!(lifecycle.context_generation, 2);
    assert_eq!(lifecycle.state(), "normal");
    lifecycle.context_restored();
    assert_eq!(lifecycle.context_generation, 2);
    lifecycle.capability_available = false;
    assert_eq!(lifecycle.state(), "capability-denied");
    lifecycle.capability_available = true;
    lifecycle.cleanup();
    assert_eq!(lifecycle.state(), "quiescent");
}

#[test]
fn worker_sort_matches_splat_core_radix_order() {
    let scene = fixture::gaussian_cloud(11, 193);
    let camera = camera();
    let keys = gaussian_sort_keys(&scene, &camera).expect("gaussian set");
    let expected = splat_core::sort_scene(&scene, &camera)
        .expect("sorts")
        .indices(0)
        .expect("gaussian set sorted")
        .to_vec();
    assert_eq!(stable_radix_order(&keys), expected);
}

#[test]
fn gpu_projection_covers_only_large_single_gaussian_sets() {
    assert!(!gpu_projection_covers(&fixture::gaussian_cloud(7, 96)));
    assert!(!gpu_projection_covers(&fixture::gaussian_cloud(7, WORKER_SORT_THRESHOLD - 1)));
    assert!(gpu_projection_covers(&fixture::gaussian_cloud(7, WORKER_SORT_THRESHOLD)));
    assert!(!gpu_projection_covers(&fixture::triangle_mesh(7, 12)));
}

#[test]
fn equal_worker_keys_keep_submission_order() {
    assert_eq!(stable_radix_order(&[7, 7, 7, 7]), vec![0, 1, 2, 3]);
    assert_eq!(stable_radix_order(&[2, 1, 2, 0, 1]), vec![3, 1, 4, 0, 2]);
}

#[test]
fn worker_source_declares_every_message_kind() {
    assert!(SORT_WORKER_SOURCE.contains(SORT_SCENE_KIND));
    assert!(SORT_WORKER_SOURCE.contains(SORT_REQUEST_KIND));
    assert!(SORT_WORKER_SOURCE.contains(SORT_RESPONSE_KIND));
    assert!(SORT_WORKER_SOURCE.contains("positions"));
    assert!(SORT_WORKER_SOURCE.contains("Math.fround"));
    assert!(SORT_WORKER_SOURCE.contains("worker_ms"));
    assert!(SORT_WORKER_SOURCE.contains("Uint32Array(65536)"));
    assert!(SORT_WORKER_SOURCE.contains("postMessage"));
    assert!(WORKER_SORT_THRESHOLD >= 1_024);
}

#[test]
fn worker_positions_pack_xyz_in_submission_order() {
    let scene = fixture::gaussian_cloud(11, 3);
    let positions = worker_positions(&scene);
    let PrimitiveSet::Gaussians(items) = scene.sets().first().expect("gaussian set") else {
        panic!("gaussian set");
    };
    assert_eq!(positions.len(), items.len() * 3);
    for (index, gaussian) in items.iter().enumerate() {
        assert_eq!(&positions[index * 3..index * 3 + 3], &gaussian.position[..]);
    }
}

#[test]
fn gaussian_instances_are_back_to_front() {
    let scene = fixture::gaussian_cloud(7, 96);
    let camera = camera();
    let data = project_draw_data(&scene, &camera, 160, 90).expect("projects");
    let PrimitiveSet::Gaussians(items) = &scene.sets()[0] else {
        panic!("expected gaussians");
    };
    let sorted = splat_core::sort_scene(&scene, &camera).expect("sorts").indices(0).expect("sorted").to_vec();
    assert_eq!(data.gaussian_count(), items.len());
    let front = items.positions()[sorted[0] as usize];
    let back = items.positions()[sorted[sorted.len() - 1] as usize];
    let front_center = project_center(&camera, front);
    let back_center = project_center(&camera, back);
    assert!(
        (data.gaussians[0].center[0] - back_center[0]).abs() < 1.0e-4
            && (data.gaussians[0].center[1] - back_center[1]).abs() < 1.0e-4
    );
    let last = data.gaussians.len() - 1;
    assert!(
        (data.gaussians[last].center[0] - front_center[0]).abs() < 1.0e-4
            && (data.gaussians[last].center[1] - front_center[1]).abs() < 1.0e-4
    );
}

#[test]
fn explicit_worker_order_is_honoured() {
    let scene = fixture::gaussian_cloud(3, 24);
    let camera = camera();
    let default_data = project_draw_data(&scene, &camera, 64, 48).expect("projects");
    let reversed: Vec<u32> = (0..24).rev().collect();
    let explicit = project_draw_data_with_order(&scene, &camera, 64, 48, Some(&reversed)).expect("projects");
    assert_eq!(explicit.gaussian_count(), default_data.gaussian_count());
    assert_ne!(explicit.gaussians, default_data.gaussians);
    let wrong_length = project_draw_data_with_order(&scene, &camera, 64, 48, Some(&[0, 1])).expect("projects");
    assert_eq!(wrong_length.gaussians, default_data.gaussians);
}

#[test]
fn buffers_use_the_declared_strides() {
    let scene = fixture::tiny_gaussians();
    let data = project_draw_data(&scene, &camera(), 32, 24).expect("projects");
    assert_eq!(data.gaussian_buffer().len(), data.gaussian_count() * GAUSSIAN_STRIDE_FLOATS);
    let mesh = fixture::triangle_mesh(2, 5);
    let data = project_draw_data(&mesh, &camera(), 32, 24).expect("projects");
    assert_eq!(data.mesh_buffer().len(), data.mesh_vertices.len() * MESH_STRIDE_FLOATS);
    assert_eq!(data.mesh_indices.len() % 3, 0);
    assert!(data.mesh_face_count() > 0);
    assert!(data.mesh_indices.iter().all(|index| (*index as usize) < data.mesh_vertices.len()));
}

#[test]
fn opaque_mesh_has_no_gaussian_instances() {
    let scene = fixture::triangle_mesh(4, 7);
    let data = project_draw_data(&scene, &camera(), 80, 60).expect("projects");
    assert_eq!(data.gaussian_count(), 0);
    assert!(data.mesh_face_count() > 0);
    assert_eq!(DrawData::default().gaussian_count(), 0);
}

#[test]
fn opaque_mesh_keeps_vertex_colours_without_face_colours() {
    let scene = fixture::triangle_mesh(4, 5);
    let PrimitiveSet::Mesh(mesh) = &scene.sets()[0] else {
        panic!("mesh scene");
    };
    let data = project_draw_data(&scene, &camera(), 80, 60).expect("projects");
    assert_eq!(data.mesh_vertices.len(), mesh.vertices.len());
    for (projected, source) in data.mesh_vertices.iter().zip(&mesh.vertices) {
        assert_eq!(projected.color, source.color, "vertex colour must survive projection");
    }
    let distinct: std::collections::BTreeSet<[u8; 4]> = data
        .mesh_vertices
        .iter()
        .map(|vertex| vertex.color.map(|channel| (channel * 255.0).round() as u8))
        .collect();
    assert!(distinct.len() > 1, "the fixture carries more than one vertex colour");
}

#[test]
fn soft_triangles_use_the_window_vertex_buffer_back_to_front() {
    let scene = fixture::soft_triangle_cloud(3, 12);
    let camera = camera();
    let width = 64;
    let height = 48;
    let data = project_draw_data(&scene, &camera, width, height).expect("projects");
    assert_eq!(data.soft_triangle_count(), 12);
    assert_eq!(data.soft_triangles.len(), 36);
    assert_eq!(data.gaussian_count(), 0, "soft triangles must not take the Gaussian proxy path");
    assert_eq!(data.soft_triangle_buffer().len(), 36 * SOFT_TRIANGLE_STRIDE_FLOATS);
    for triangle in data.soft_triangles.chunks_exact(3) {
        for vertex in [triangle[1], triangle[2]] {
            assert_eq!(triangle[0].edge0, vertex.edge0, "window parameters are flat");
            assert_eq!(triangle[0].edge1, vertex.edge1, "window parameters are flat");
            assert_eq!(triangle[0].edge2, vertex.edge2, "window parameters are flat");
            assert_eq!(triangle[0].phi_incenter, vertex.phi_incenter);
            assert_eq!(triangle[0].color, vertex.color);
            assert_eq!(triangle[0].sigma_opacity, vertex.sigma_opacity);
        }
        assert!(triangle[0].phi_incenter < 0.0, "phi is negative inside");
        assert!(triangle[0].sigma_opacity[0] > 0.0);
        let [a, b, c] = [triangle[0].clip, triangle[1].clip, triangle[2].clip];
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(area.abs() > 1.0e-6, "packed triangle is degenerate");
    }
    // The model reverses the front-to-back sort for source-alpha blending, so
    // the first packed triangle is the last sorted (farthest) one.
    let sorted = sort_scene(&scene, &camera).expect("sorts");
    let indices = sorted.order(0).and_then(|order| order.indices()).expect("order");
    let PrimitiveSet::SoftTriangles(items) = &scene.sets()[0] else {
        panic!("soft-triangle scene");
    };
    let farthest = &items[*indices.last().expect("indices") as usize];
    let mut centre = [0.0_f32; 2];
    for vertex in farthest.vertices {
        let projected = camera.project(vertex, width, height).expect("projects");
        centre[0] += projected.x / 3.0;
        centre[1] += (height as f32 - projected.y) / 3.0;
    }
    let expected = [
        centre[0] / width as f32 * 2.0 - 1.0,
        centre[1] / height as f32 * 2.0 - 1.0,
    ];
    let packed = [
        data.soft_triangles[0..3].iter().map(|vertex| vertex.clip[0]).sum::<f32>() / 3.0,
        data.soft_triangles[0..3].iter().map(|vertex| vertex.clip[1]).sum::<f32>() / 3.0,
    ];
    assert!(
        (packed[0] - expected[0]).abs() < 1.0e-5 && (packed[1] - expected[1]).abs() < 1.0e-5,
        "first packed triangle is not the farthest sorted primitive: {packed:?} vs {expected:?}"
    );
}

#[test]
fn fallback_frame_is_byte_stable() {
    let scene = fixture::tiny_gaussians();
    let orbit = OrbitCamera::default();
    let first = fallback_frame(&scene, &orbit, 48, 32).expect("renders");
    let second = fallback_frame(&scene, &orbit, 48, 32).expect("renders");
    assert_eq!(first.as_raw(), second.as_raw());
    assert!(first.as_raw().chunks_exact(4).any(|pixel| pixel[3] > 0));
    assert_eq!(
        ratcore::hash::blake3_hex(first.as_raw()),
        FALLBACK_DIGEST,
        "Canvas 2D fallback changed; refresh only for an intentional raster change"
    );
}

#[test]
fn webgl_receipt_refuses_higher_sh_and_the_canvas_renders_it() {
    assert_eq!(webgl_sh_degree_supported(), 0);
    let scene = fixture::shaded_gaussians();
    match project_draw_data(&scene, &camera(), 64, 48) {
        Err(SplatError::Unsupported { format, detail }) => {
            assert_eq!(format, "met-splat-webgl2");
            assert!(detail.contains("spherical harmonics"), "{detail}");
        }
        other => panic!("WebGL2 must refuse higher SH, got {other:?}"),
    }

    let orbit = OrbitCamera::default();
    let full = fallback_frame(&scene, &orbit, 32, 32).expect("canvas fallback renders");
    let capped = fallback_frame_with_options(
        &scene,
        &orbit,
        32,
        32,
        &RenderOptions {
            max_sh_degree: 0,
            ..RenderOptions::default()
        },
    )
    .expect("canvas fallback renders");
    assert_ne!(full.as_raw(), capped.as_raw(), "the Canvas 2D fallback evaluates the rest SH term");
}

fn project_center(camera: &Camera, position: [f32; 3]) -> [f32; 2] {
    let projected = camera.project(position, 160, 90).expect("projects");
    [2.0 * projected.x / 160.0 - 1.0, 1.0 - 2.0 * projected.y / 90.0]
}
