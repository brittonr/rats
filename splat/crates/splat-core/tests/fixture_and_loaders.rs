//! Seeded fixtures and loader round trips.
//!
//! Run `SPLAT_BLESS=1 cargo test -p splat-core --test golden` to refresh the
//! checked-in golden PNGs. All other tests are deterministic and hermetic.

use splat_core::fixture;
use splat_core::format::{LoadLimits, SplatFormat, detect_format, load_scene};
use splat_core::primitive::{PrimitiveSet, SplatScene};
use splat_core::{Gaussian, MeshVertex};

fn gaussians(scene: &SplatScene) -> Vec<Gaussian> {
    match &scene.sets()[0] {
        PrimitiveSet::Gaussians(cloud) => cloud.to_vec(),
        other => panic!("expected Gaussians, got {other:?}"),
    }
}

fn mesh(scene: &SplatScene) -> &splat_core::TriangleMesh {
    match &scene.sets()[0] {
        PrimitiveSet::Mesh(mesh) => mesh,
        other => panic!("expected Mesh, got {other:?}"),
    }
}

fn assert_f32(actual: f32, expected: f32, tolerance: f32, label: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{label}: {actual} vs {expected} (tolerance {tolerance})"
    );
}

fn assert_colour(actual: [f32; 3], expected: [f32; 3], tolerance: f32) {
    for channel in 0..3 {
        assert_f32(actual[channel], expected[channel], tolerance, "colour");
    }
}

#[test]
fn seeded_fixtures_are_deterministic() {
    assert_eq!(fixture::tiny_gaussians(), fixture::tiny_gaussians());
    assert_eq!(fixture::tiny_triangles(), fixture::tiny_triangles());
    assert_eq!(fixture::pixel_art_grid(7), fixture::pixel_art_grid(7));
    assert_eq!(
        fixture::gaussian_cloud(3, 128),
        fixture::gaussian_cloud(3, 128)
    );
    assert_eq!(
        fixture::soft_triangle_cloud(4, 64),
        fixture::soft_triangle_cloud(4, 64)
    );
    assert_eq!(fixture::triangle_mesh(5, 5), fixture::triangle_mesh(5, 5));
    assert_ne!(
        fixture::gaussian_cloud(3, 128),
        fixture::gaussian_cloud(4, 128)
    );
    assert_eq!(fixture::pixel_art_grid(7).primitive_count(), 64);
    assert_eq!(fixture::gaussian_cloud(1, 0).primitive_count(), 0);
}

#[test]
fn extended_triangle_mesh_is_bounded_and_index_safe() {
    let scene = fixture::triangle_mesh(3, 1001);
    let mesh = mesh(&scene);
    assert_eq!(mesh.vertices.len(), 1_002_001);
    assert_eq!(mesh.faces.len(), 2_000_000);
    assert!(
        mesh.faces
            .iter()
            .flatten()
            .all(|&index| (index as usize) < mesh.vertices.len()),
        "every face index must stay inside the vertex array"
    );
    assert!(mesh.vertices.iter().all(|vertex| {
        vertex.position.iter().all(|value| value.is_finite())
            && vertex.color.iter().all(|value| (0.0..=1.0).contains(value))
    }));
    assert_eq!(fixture::TRIANGLE_MESH_MAX_GRID, 1024);
}

#[test]
fn fixture_exports_are_byte_identical_across_runs() {
    let gaussians = fixture::gaussian_cloud(9, 32);
    assert_eq!(
        fixture::export_ply(&gaussians).expect("ply"),
        fixture::export_ply(&gaussians).expect("ply")
    );
    assert_eq!(
        fixture::export_splat(&gaussians).expect("splat"),
        fixture::export_splat(&gaussians).expect("splat")
    );
    assert_eq!(
        fixture::export_spz(&gaussians).expect("spz"),
        fixture::export_spz(&gaussians).expect("spz")
    );
    let mesh = fixture::triangle_mesh(2, 4);
    assert_eq!(
        fixture::export_ply(&mesh).expect("ply"),
        fixture::export_ply(&mesh).expect("ply")
    );
    assert_eq!(
        fixture::export_off(&mesh).expect("off"),
        fixture::export_off(&mesh).expect("off")
    );
}

#[test]
fn gaussian_ply_round_trip_preserves_fields() {
    let scene = fixture::gaussian_cloud(11, 24);
    let bytes = fixture::export_ply(&scene).expect("exports");
    let loaded = load_scene(&bytes, SplatFormat::Ply, &LoadLimits::default()).expect("loads");
    let original = gaussians(&scene);
    let round_tripped = gaussians(&loaded);
    assert_eq!(original.len(), round_tripped.len());
    for (index, (left, right)) in original.iter().zip(round_tripped).enumerate() {
        for axis in 0..3 {
            assert_f32(
                right.position[axis],
                left.position[axis],
                1.0e-6,
                "position",
            );
            assert_f32(right.scale[axis], left.scale[axis], 1.0e-5, "scale");
        }
        assert_colour(right.color, left.color, 1.0e-6);
        assert_f32(right.opacity, left.opacity, 1.0e-6, "opacity");
        let dot: f32 = (0..4).map(|i| left.rotation[i] * right.rotation[i]).sum();
        assert_f32(dot.abs(), 1.0, 1.0e-5, &format!("rotation {index}"));
    }
}

#[test]
fn splat_round_trip_preserves_fields_within_quantization() {
    let scene = fixture::gaussian_cloud(13, 24);
    let bytes = fixture::export_splat(&scene).expect("exports");
    let loaded = load_scene(&bytes, SplatFormat::Splat, &LoadLimits::default()).expect("loads");
    let original = gaussians(&scene);
    let round_tripped = gaussians(&loaded);
    assert_eq!(original.len(), round_tripped.len());
    for (left, right) in original.iter().zip(round_tripped) {
        for axis in 0..3 {
            assert_f32(
                right.position[axis],
                left.position[axis],
                1.0e-6,
                "position",
            );
            assert_f32(
                right.scale[axis] / left.scale[axis],
                1.0,
                1.0e-4,
                "log scale",
            );
        }
        assert_colour(right.color, left.color, 1.0 / 255.0);
        assert_f32(right.opacity, left.opacity, 1.0 / 255.0, "opacity");
        let dot: f32 = (0..4).map(|i| left.rotation[i] * right.rotation[i]).sum();
        assert!(dot.abs() > 0.999, "rotation dot {dot}");
    }
}

#[test]
fn spz_round_trip_preserves_fields_within_quantization() {
    let scene = fixture::gaussian_cloud(17, 16);
    let bytes = fixture::export_spz(&scene).expect("exports");
    assert!(
        bytes.starts_with(&[0x1f, 0x8b]),
        "SPZ export is gzip wrapped"
    );
    let loaded = load_scene(&bytes, SplatFormat::Spz, &LoadLimits::default()).expect("loads");
    let original = gaussians(&scene);
    let round_tripped = gaussians(&loaded);
    assert_eq!(original.len(), round_tripped.len());
    for (left, right) in original.iter().zip(round_tripped) {
        for axis in 0..3 {
            assert_f32(
                right.position[axis],
                left.position[axis],
                1.0 / 4096.0 + 1.0e-6,
                "fixed point position",
            );
            assert_f32(
                right.scale[axis] / left.scale[axis],
                1.0,
                0.04,
                "quantized log scale",
            );
        }
        assert_colour(right.color, left.color, 0.03);
        assert_f32(right.opacity, left.opacity, 1.0 / 255.0, "opacity");
        let dot: f32 = (0..4).map(|i| left.rotation[i] * right.rotation[i]).sum();
        assert!(dot.abs() > 0.98, "rotation dot {dot}");
    }
}

#[test]
fn mesh_ply_round_trip_preserves_geometry_and_colours() {
    let scene = fixture::triangle_mesh(19, 4);
    let bytes = fixture::export_ply(&scene).expect("exports");
    let loaded = load_scene(&bytes, SplatFormat::Ply, &LoadLimits::default()).expect("loads");
    let original = mesh(&scene);
    let round_tripped = mesh(&loaded);
    assert_eq!(original.vertices.len(), round_tripped.vertices.len());
    assert_eq!(original.faces, round_tripped.faces);
    for (left, right) in original.vertices.iter().zip(&round_tripped.vertices) {
        for axis in 0..3 {
            assert_f32(
                right.position[axis],
                left.position[axis],
                1.0e-6,
                "position",
            );
        }
        for channel in 0..4 {
            assert_f32(
                right.color[channel],
                left.color[channel],
                1.0 / 255.0,
                "colour",
            );
        }
    }
}

#[test]
fn off_round_trip_preserves_geometry_and_vertex_colours() {
    let scene = fixture::triangle_mesh(23, 3);
    let bytes = fixture::export_off(&scene).expect("exports");
    let loaded = load_scene(&bytes, SplatFormat::Off, &LoadLimits::default()).expect("loads");
    let original = mesh(&scene);
    let round_tripped = mesh(&loaded);
    assert_eq!(original.faces, round_tripped.faces);
    for (left, right) in original.vertices.iter().zip(&round_tripped.vertices) {
        for axis in 0..3 {
            assert_f32(
                right.position[axis],
                left.position[axis],
                1.0e-6,
                "position",
            );
        }
        for channel in 0..3 {
            assert_f32(right.color[channel], left.color[channel], 1.0e-6, "colour");
        }
    }
}

#[test]
fn coff_round_trip_preserves_face_colours() {
    let mut scene = fixture::triangle_mesh(29, 2);
    let PrimitiveSet::Mesh(mesh_ref) = &mut scene.sets_mut()[0] else {
        panic!("expected mesh");
    };
    mesh_ref.face_colors = vec![[0.9, 0.1, 0.2, 1.0], [0.1, 0.9, 0.2, 1.0]];
    let bytes = fixture::export_off(&scene).expect("exports");
    assert!(bytes.starts_with(b"COFF"));
    let loaded = load_scene(&bytes, SplatFormat::Off, &LoadLimits::default()).expect("loads");
    assert_eq!(mesh(&loaded).face_colors.len(), 2);
    assert_colour(
        [
            mesh(&loaded).face_colors[0][0],
            mesh(&loaded).face_colors[0][1],
            mesh(&loaded).face_colors[0][2],
        ],
        [0.9, 0.1, 0.2],
        1.0e-6,
    );
}

#[test]
fn ascii_ply_mesh_loads() {
    let text = "ply\nformat ascii 1.0\nelement vertex 3\n\
                property float x\nproperty float y\nproperty float z\n\
                property uchar red\nproperty uchar green\nproperty uchar blue\n\
                element face 1\nproperty list uchar int vertex_indices\nend_header\n\
                0 0 0 255 0 0\n1 0 0 0 255 0\n0 1 0 0 0 255\n3 0 1 2\n";
    let loaded = load_scene(text.as_bytes(), SplatFormat::Ply, &LoadLimits::default())
        .expect("ascii ply loads");
    assert_eq!(loaded.primitive_count(), 1);
    assert_eq!(mesh(&loaded).faces[0], [0, 1, 2]);
}

#[test]
fn malformed_inputs_return_typed_errors() {
    let limits = LoadLimits::default();
    let ply = fixture::export_ply(&fixture::tiny_gaussians()).expect("exports");
    assert!(matches!(
        load_scene(&ply[..64], SplatFormat::Ply, &limits),
        Err(splat_core::SplatError::Malformed { .. })
    ));
    assert!(matches!(
        load_scene(&ply[..ply.len() - 4], SplatFormat::Ply, &limits),
        Err(splat_core::SplatError::Truncated { .. })
    ));
    assert!(matches!(
        load_scene(&[0_u8; 16], SplatFormat::Spz, &limits),
        Err(splat_core::SplatError::Malformed { .. })
    ));
    assert!(matches!(
        load_scene(&[0_u8; 31], SplatFormat::Splat, &limits),
        Err(splat_core::SplatError::Malformed { .. })
    ));
    let off = "OFF\n3 1 0\n0 0 0\n1 0 0\n0 1 0\n3 0 1 9\n";
    assert!(matches!(
        load_scene(off.as_bytes(), SplatFormat::Off, &limits),
        Err(splat_core::SplatError::IndexOutOfRange { .. })
    ));
    let quad = "ply\nformat ascii 1.0\nelement vertex 4\n\
                property float x\nproperty float y\nproperty float z\n\
                property uchar red\nproperty uchar green\nproperty uchar blue\n\
                element face 1\nproperty list uchar int vertex_indices\nend_header\n\
                0 0 0 255 0 0\n1 0 0 0 255 0\n1 1 0 0 0 255\n0 1 0 255 255 0\n4 0 1 2 3\n";
    assert!(matches!(
        load_scene(quad.as_bytes(), SplatFormat::Ply, &limits),
        Err(splat_core::SplatError::Unsupported { .. })
    ));
    let tiny = LoadLimits {
        max_input_bytes: 4,
        ..limits
    };
    assert!(matches!(
        load_scene(&ply, SplatFormat::Ply, &tiny),
        Err(splat_core::SplatError::InputTooLarge { .. })
    ));
    let no_primitive_budget = LoadLimits {
        max_primitives: 1,
        max_vertices: 1,
        ..limits
    };
    assert!(matches!(
        load_scene(&ply, SplatFormat::Ply, &no_primitive_budget),
        Err(splat_core::SplatError::VertexBudgetExceeded { .. })
    ));
}

#[test]
fn format_detection_uses_signatures() {
    let ply = fixture::export_ply(&fixture::tiny_gaussians()).expect("exports");
    assert_eq!(detect_format(&ply), Some(SplatFormat::Ply));
    let spz = fixture::export_spz(&fixture::tiny_gaussians()).expect("exports");
    assert_eq!(detect_format(&spz), Some(SplatFormat::Spz));
    let off = fixture::export_off(&fixture::triangle_mesh(1, 2)).expect("exports");
    assert_eq!(detect_format(&off), Some(SplatFormat::Off));
    assert_eq!(detect_format(&[0_u8; 32]), None);
}

#[test]
fn mesh_vertices_are_finite_after_fixture_generation() {
    let scene = fixture::triangle_mesh(31, 16);
    for MeshVertex { position, color } in &mesh(&scene).vertices {
        assert!(position.iter().all(|value| value.is_finite()));
        assert!(color.iter().all(|value| (0.0..=1.0).contains(value)));
    }
}
