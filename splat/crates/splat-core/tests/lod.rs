//! CPU level-of-detail selection: culling counts, target budgets and render
//! equivalence with the unbudgeted path.

use splat_core::fixture;
use splat_core::primitive::{
    Gaussian, MeshVertex, PrimitiveSet, SoftTriangle, SplatScene, TriangleMesh,
};
use splat_core::{
    Camera, LodOptions, LodTarget, RenderOptions, SplatError, Viewport, render_scene, select_lod,
};

fn camera() -> Camera {
    Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0)
}

fn gaussian(position: [f32; 3], scale: f32, opacity: f32, color: [f32; 3]) -> Gaussian {
    Gaussian {
        position,
        scale: [scale; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        opacity,
        color,
        higher_sh: None,
    }
}

fn gaussian_scene(items: Vec<Gaussian>) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::Gaussians(items))
}

fn triangle_scene(items: Vec<SoftTriangle>) -> SplatScene {
    SplatScene::new().with_set(PrimitiveSet::SoftTriangles(items))
}

fn triangle(offset: [f32; 3], extent: f32) -> SoftTriangle {
    SoftTriangle {
        vertices: [
            [offset[0] - extent, offset[1] - extent, offset[2]],
            [offset[0] + extent, offset[1] - extent, offset[2]],
            [offset[0], offset[1] + extent, offset[2]],
        ],
        sigma: 2.0,
        opacity: 0.9,
        color: [0.8, 0.4, 0.3],
        higher_sh: None,
    }
}

#[test]
fn target_budgets_are_ordered_and_exact() {
    assert_eq!(LodTarget::Terminal.max_primitives(), 16_384);
    assert_eq!(LodTarget::Web.max_primitives(), 1_048_576);
    assert_eq!(LodTarget::Desktop.max_primitives(), 5_000_000);
    assert!(
        LodTarget::Terminal.max_primitives() < LodTarget::Web.max_primitives()
            && LodTarget::Web.max_primitives() < LodTarget::Desktop.max_primitives()
    );

    let terminal = LodOptions::for_target(LodTarget::Terminal);
    assert_eq!(terminal.max_primitives, 16_384);
    assert_eq!(terminal.min_radius_pixels, 2.0);
    assert!(terminal.cull_outside_viewport);
    assert!(LodOptions::default().max_primitives == usize::MAX);
    assert_eq!(LodOptions::default(), LodOptions::uncapped());
}

#[test]
fn opacity_size_frustum_and_invalid_culls_are_counted() {
    let scene = gaussian_scene(vec![
        gaussian([0.0, 0.0, 0.0], 0.3, 1.0, [0.9, 0.2, 0.2]),
        gaussian([0.4, 0.0, 0.0], 0.3, 0.0, [0.2, 0.9, 0.2]),
        gaussian([-0.4, 0.0, 0.0], 1.0e-6, 1.0, [0.2, 0.2, 0.9]),
        gaussian([100.0, 0.0, 0.0], 0.3, 1.0, [0.9, 0.9, 0.2]),
        gaussian([0.0, 0.0, -30.0], 0.3, 1.0, [0.2, 0.9, 0.9]),
        gaussian([0.0, f32::NAN, 0.0], 0.3, 1.0, [0.9, 0.2, 0.9]),
    ]);
    let selection = select_lod(
        &scene,
        &camera(),
        Viewport::new(64, 64),
        &LodOptions::for_target(LodTarget::Terminal),
    )
    .expect("selects");
    let stats = selection.stats(0).expect("stats");
    assert_eq!(stats.submitted, 1);
    assert_eq!(stats.opacity_culled, 1);
    assert_eq!(stats.size_culled, 1);
    assert_eq!(stats.frustum_culled, 2);
    assert_eq!(stats.invalid_culled, 1);
    assert_eq!(stats.budget_dropped, 0);
    assert_eq!(stats.candidates(), 6);
    assert_eq!(selection.indices(0), Some([0].as_slice()));
    assert_eq!(selection.total_submitted(), 1);
}

#[test]
fn budget_keeps_the_largest_footprints_not_the_nearest() {
    let scene = gaussian_scene(vec![
        // Nearest, but the smallest footprint.
        gaussian([0.0, 0.0, 0.8], 0.05, 1.0, [0.9, 0.2, 0.2]),
        gaussian([0.0, 0.0, 0.0], 0.2, 1.0, [0.2, 0.9, 0.2]),
        gaussian([0.0, 0.0, -0.5], 0.4, 1.0, [0.2, 0.2, 0.9]),
    ]);
    let options = LodOptions {
        max_primitives: 2,
        ..LodOptions::for_target(LodTarget::Terminal)
    };
    let selection =
        select_lod(&scene, &camera(), Viewport::new(64, 64), &options).expect("selects");
    let stats = selection.stats(0).expect("stats");
    assert_eq!(stats.submitted, 2);
    assert_eq!(stats.budget_dropped, 1);
    assert_eq!(
        selection.indices(0),
        Some([1, 2].as_slice()),
        "the two largest footprints survive and stay front to back"
    );
}

#[test]
fn selection_is_deterministic_and_reports_every_candidate() {
    let scene = fixture::gaussian_cloud(21, 257);
    let options = LodOptions {
        max_primitives: 40,
        ..LodOptions::for_target(LodTarget::Web)
    };
    let first = select_lod(&scene, &camera(), Viewport::new(96, 64), &options).expect("selects");
    let second = select_lod(&scene, &camera(), Viewport::new(96, 64), &options).expect("selects");
    assert_eq!(first, second);
    let stats = first.stats(0).expect("stats");
    assert!(stats.submitted <= 40);
    assert_eq!(stats.candidates(), 257);
    assert_eq!(
        stats.submitted + stats.budget_dropped,
        257 - stats.opacity_culled
            - stats.size_culled
            - stats.frustum_culled
            - stats.invalid_culled
    );
}

#[test]
fn soft_triangle_culling_uses_the_projected_bounds() {
    let scene = triangle_scene(vec![
        triangle([0.0, 0.0, 0.0], 0.5),
        triangle([0.0, 0.0, 0.0], 1.0e-6),
        triangle([100.0, 0.0, 0.0], 0.5),
    ]);
    let selection = select_lod(
        &scene,
        &camera(),
        Viewport::new(64, 64),
        &LodOptions::for_target(LodTarget::Terminal),
    )
    .expect("selects");
    let stats = selection.stats(0).expect("stats");
    assert_eq!(stats.submitted, 1);
    assert_eq!(stats.size_culled, 1);
    assert_eq!(stats.frustum_culled, 1);
    assert_eq!(selection.indices(0), Some([0].as_slice()));
}

#[test]
fn opaque_meshes_keep_submission_order_and_ignore_the_budget() {
    let scene = fixture::triangle_mesh(5, 6);
    let options = LodOptions {
        max_primitives: 0,
        ..LodOptions::for_target(LodTarget::Terminal)
    };
    let selection =
        select_lod(&scene, &camera(), Viewport::new(48, 32), &options).expect("selects");
    assert_eq!(selection.order(0), Some(&splat_core::SortOrder::Submission));
    assert!(selection.indices(0).is_none());
    assert_eq!(selection.total_submitted(), 0);

    let unbudgeted = RenderOptions::default();
    let budgeted = RenderOptions {
        lod: Some(options),
        ..RenderOptions::default()
    };
    let viewport = Viewport::new(48, 32);
    assert_eq!(
        render_scene(&scene, &camera(), viewport, &unbudgeted)
            .expect("renders")
            .as_raw(),
        render_scene(&scene, &camera(), viewport, &budgeted)
            .expect("renders")
            .as_raw(),
        "opaque meshes do not consume the blended splat budget"
    );
}

#[test]
fn uncapped_lod_matches_the_unbudgeted_raster() {
    for scene in [
        fixture::pixel_art_grid(7),
        fixture::soft_triangle_cloud(9, 64),
    ] {
        let viewport = Viewport::new(37, 29);
        let plain =
            render_scene(&scene, &camera(), viewport, &RenderOptions::default()).expect("renders");
        let lod = RenderOptions {
            lod: Some(LodOptions::uncapped()),
            ..RenderOptions::default()
        };
        let selected = render_scene(&scene, &camera(), viewport, &lod).expect("renders");
        assert_eq!(
            plain.as_raw(),
            selected.as_raw(),
            "selection ordering must match the full radix sort"
        );
    }
}

#[test]
fn budgeted_render_is_deterministic_and_drops_contributions() {
    let scene = gaussian_scene(vec![
        gaussian([-0.5, 0.0, 0.0], 0.5, 1.0, [0.9, 0.1, 0.1]),
        gaussian([0.0, 0.0, 0.0], 0.5, 1.0, [0.1, 0.9, 0.1]),
        gaussian([0.5, 0.0, 0.0], 0.5, 1.0, [0.1, 0.1, 0.9]),
    ]);
    let viewport = Viewport::new(48, 48);
    let full =
        render_scene(&scene, &camera(), viewport, &RenderOptions::default()).expect("renders");
    let budgeted_options = RenderOptions {
        lod: Some(LodOptions {
            max_primitives: 1,
            ..LodOptions::for_target(LodTarget::Terminal)
        }),
        ..RenderOptions::default()
    };
    let first = render_scene(&scene, &camera(), viewport, &budgeted_options).expect("renders");
    let second = render_scene(&scene, &camera(), viewport, &budgeted_options).expect("renders");
    assert_eq!(first, second);
    assert_ne!(full.as_raw(), first.as_raw());
}

#[test]
fn zero_budget_submits_nothing_and_keeps_meshes() {
    let scene = SplatScene::new()
        .with_set(PrimitiveSet::Gaussians(vec![gaussian(
            [0.0, 0.0, 0.0],
            0.3,
            1.0,
            [1.0, 1.0, 1.0],
        )]))
        .with_set(PrimitiveSet::Mesh(TriangleMesh {
            vertices: vec![
                MeshVertex {
                    position: [-0.5, -0.5, 0.0],
                    color: [1.0, 0.0, 0.0, 1.0],
                },
                MeshVertex {
                    position: [0.5, -0.5, 0.0],
                    color: [0.0, 1.0, 0.0, 1.0],
                },
                MeshVertex {
                    position: [0.0, 0.5, 0.0],
                    color: [0.0, 0.0, 1.0, 1.0],
                },
            ],
            faces: vec![[0, 1, 2]],
            face_colors: Vec::new(),
        }));
    let options = LodOptions {
        max_primitives: 0,
        ..LodOptions::for_target(LodTarget::Terminal)
    };
    let selection =
        select_lod(&scene, &camera(), Viewport::new(32, 32), &options).expect("selects");
    assert_eq!(selection.stats(0).expect("gaussians").submitted, 0);
    assert!(selection.stats(1).expect("mesh stats").candidates() == 0);
    assert_eq!(selection.order(1), Some(&splat_core::SortOrder::Submission));
    let image = render_scene(
        &scene,
        &camera(),
        Viewport::new(32, 32),
        &RenderOptions {
            lod: Some(options),
            ..RenderOptions::default()
        },
    )
    .expect("renders");
    assert!(
        image.as_raw().chunks_exact(4).any(|pixel| pixel[3] == 255),
        "the opaque mesh still paints"
    );
}

#[test]
fn lod_errors_are_typed() {
    let scene = fixture::tiny_gaussians();
    assert!(matches!(
        select_lod(
            &scene,
            &camera(),
            Viewport::new(0, 8),
            &LodOptions::default()
        ),
        Err(SplatError::InvalidViewport { .. })
    ));
    let degenerate = Camera::look_at([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    assert!(matches!(
        select_lod(
            &scene,
            &degenerate,
            Viewport::new(8, 8),
            &LodOptions::default()
        ),
        Err(SplatError::InvalidCamera { .. })
    ));
}
