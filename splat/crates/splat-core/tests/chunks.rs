//! Spatial chunk layout, conservative culling and render equivalence.

use splat_core::chunks::{ChunkLayout, MAX_CHUNK_AXIS};
use splat_core::fixture;
use splat_core::primitive::{Gaussian, MeshVertex, PrimitiveSet, SplatScene, TriangleMesh};
use splat_core::{
    Camera, LodOptions, LodTarget, RenderOptions, SplatError, Viewport, render_scene,
    render_scene_with_chunks, select_lod, select_lod_with_chunks,
};

fn camera() -> Camera {
    Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(55.0)
        .with_clip(0.1, 20.0)
}

fn gaussian(position: [f32; 3], scale: f32) -> Gaussian {
    Gaussian {
        position,
        scale: [scale; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        opacity: 1.0,
        color: [0.8, 0.35, 0.25],
        higher_sh: None,
    }
}

fn gaussian_scene(items: Vec<Gaussian>) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::Gaussians(items.into()))
}

fn mixed_scene() -> SplatScene {
    let mesh = TriangleMesh {
        vertices: vec![
            MeshVertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.2, 0.8, 0.4, 1.0],
            },
            MeshVertex {
                position: [0.5, -0.5, 0.0],
                color: [0.2, 0.4, 0.8, 1.0],
            },
            MeshVertex {
                position: [0.0, 0.5, 0.0],
                color: [0.8, 0.2, 0.4, 1.0],
            },
        ],
        faces: vec![[0, 1, 2]],
        face_colors: Vec::new(),
    };
    gaussian_scene(vec![
        gaussian([0.0, 0.0, 0.0], 0.25),
        gaussian([0.6, 0.0, -0.2], 0.2),
    ])
    .with_set(PrimitiveSet::Mesh(mesh))
}

#[test]
fn layout_is_deterministic_and_bounded() {
    let scene = fixture::gaussian_cloud(7, 128);
    let first = ChunkLayout::build(&scene, 0.5).expect("layout");
    let second = ChunkLayout::build(&scene, 0.5).expect("layout");
    assert_eq!(first, second);
    assert_eq!(first.set(0).expect("set").primitive_count(), 128);
    assert!(first.set(0).expect("set").chunks() > 1);

    assert!(matches!(
        ChunkLayout::build(&scene, 0.0),
        Err(SplatError::InvalidChunking { .. })
    ));
    assert!(matches!(
        ChunkLayout::build(&scene, f32::NAN),
        Err(SplatError::InvalidChunking { .. })
    ));
    let tiny = 1.0e-6;
    assert!(matches!(
        ChunkLayout::build(&scene, tiny),
        Err(SplatError::InvalidChunking { .. })
    ));
    const { assert!(MAX_CHUNK_AXIS >= 128) };
}

#[test]
fn layout_refuses_a_scene_with_different_primitive_counts() {
    let scene = fixture::gaussian_cloud(7, 64);
    let layout = ChunkLayout::build(&scene, 0.5).expect("layout");
    let other = fixture::gaussian_cloud(7, 65);
    assert!(matches!(
        select_lod_with_chunks(
            &other,
            &layout,
            &camera(),
            Viewport::new(64, 64),
            &LodOptions::for_target(LodTarget::Terminal),
        ),
        Err(SplatError::InvalidChunking { .. })
    ));
}

#[test]
fn chunks_behind_the_camera_are_skipped_without_visiting_primitives() {
    let mut items = vec![gaussian([0.0, 0.0, 0.0], 0.3)];
    items.extend((0..100).map(|index| {
        let offset = index as f32 * 0.01;
        gaussian([offset, 0.0, 5.0], 0.2)
    }));
    let scene = gaussian_scene(items);
    let layout = ChunkLayout::build(&scene, 0.5).expect("layout");
    let options = LodOptions::for_target(LodTarget::Terminal);
    let viewport = Viewport::new(64, 64);

    let chunked = select_lod_with_chunks(&scene, &layout, &camera(), viewport, &options)
        .expect("chunked selection");
    let full = select_lod(&scene, &camera(), viewport, &options).expect("full selection");
    let stats = chunked.chunk_stats().expect("chunk stats");
    assert!(stats.chunks_culled >= 1);
    assert_eq!(stats.primitives_skipped, 100);
    assert_eq!(chunked.stats(0).expect("stats").submitted, 1);
    assert_eq!(
        chunked.stats(0).expect("stats").candidates() + stats.primitives_skipped,
        full.stats(0).expect("stats").candidates(),
        "skipped chunks plus visited candidates cover the full scan"
    );
    assert_eq!(chunked.indices(0), full.indices(0));
}

#[test]
fn chunked_selection_and_render_match_the_full_scan_byte_for_byte() {
    let scene = fixture::gaussian_cloud(7, 512);
    let layout = ChunkLayout::build(&scene, 0.75).expect("layout");
    let viewport = Viewport::new(96, 64);
    let options = LodOptions::for_target(LodTarget::Terminal);
    let chunked = select_lod_with_chunks(&scene, &layout, &camera(), viewport, &options)
        .expect("chunked selection");
    let stats = chunked.chunk_stats().expect("chunk stats");
    assert!(
        stats.chunks_culled > 0,
        "camera should leave chunks off-screen"
    );
    assert_eq!(
        stats.chunks_tested + stats.chunks_culled,
        stats.chunks_total
    );
    let full = select_lod(&scene, &camera(), viewport, &options).expect("full selection");
    assert_eq!(chunked.indices(0), full.indices(0));
    assert_eq!(chunked.stats(0), full.stats(0));

    let render_options = RenderOptions {
        lod: Some(options),
        ..RenderOptions::default()
    };
    let chunked_image =
        render_scene_with_chunks(&scene, &camera(), viewport, &render_options, &layout)
            .expect("chunked render");
    let full_image = render_scene(&scene, &camera(), viewport, &render_options).expect("render");
    assert_eq!(chunked_image.as_raw(), full_image.as_raw());
}

#[test]
fn opaque_meshes_keep_submission_order_and_have_no_chunks() {
    let scene = mixed_scene();
    let layout = ChunkLayout::build(&scene, 0.5).expect("layout");
    assert_eq!(layout.set(1).expect("mesh set").chunks(), 0);
    let selection = select_lod_with_chunks(
        &scene,
        &layout,
        &camera(),
        Viewport::new(64, 64),
        &LodOptions::for_target(LodTarget::Terminal),
    )
    .expect("selection");
    assert_eq!(selection.order(1), Some(&splat_core::SortOrder::Submission));
    assert!(selection.chunk_stats().is_some());
}

#[test]
fn chunked_rendering_requires_lod_options() {
    let scene = fixture::tiny_gaussians();
    let layout = ChunkLayout::build(&scene, 0.5).expect("layout");
    let error = render_scene_with_chunks(
        &scene,
        &camera(),
        Viewport::new(32, 32),
        &RenderOptions::default(),
        &layout,
    )
    .expect_err("missing lod options must be refused");
    assert!(matches!(error, SplatError::InvalidChunking { .. }));
}
