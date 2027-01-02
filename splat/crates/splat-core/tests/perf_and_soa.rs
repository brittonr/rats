//! Regression and parity tests for SoA `GaussianCloud`, parallel radix sort,
//! O(N) budgeted LOD selection, and 5M LOD frame timing.

use splat_core::orbit::OrbitCamera;
use splat_core::{
    Camera, Gaussian, GaussianCloud, LodOptions, LodTarget, PrimitiveSet, RenderOptions, Viewport,
    fixture, radix_sort, render_scene, select_lod, sort_scene,
};

#[test]
fn gaussian_cloud_soa_round_trips_and_reduces_memory_over_4x() {
    let degree0 = fixture::gaussian_cloud(7, 4_096);
    let PrimitiveSet::Gaussians(items) = &degree0.sets()[0] else {
        panic!("expected gaussian set");
    };
    let cloud = GaussianCloud::from_gaussians(items);
    assert_eq!(cloud.len(), items.len());
    assert!(!cloud.has_higher_sh());
    assert_eq!(cloud.to_gaussians(), *items);
    let aos_bytes = items.len() * std::mem::size_of::<Gaussian>();
    let soa_bytes = cloud.memory_bytes();
    assert!(
        aos_bytes >= soa_bytes * 4,
        "expected >= 4x memory reduction: AoS={aos_bytes} B, SoA={soa_bytes} B"
    );

    // Sparse higher-order SH round-trip preserves exact coefficients.
    let shaded = fixture::shaded_gaussians();
    let PrimitiveSet::Gaussians(shaded_items) = &shaded.sets()[0] else {
        panic!("expected shaded gaussian set");
    };
    let shaded_cloud = GaussianCloud::from_gaussians(shaded_items);
    assert!(shaded_cloud.has_higher_sh());
    assert_eq!(shaded_cloud.to_gaussians(), *shaded_items);
    for (index, item) in shaded_items.iter().enumerate() {
        assert_eq!(
            shaded_cloud.higher_sh_for(index as u32).copied(),
            item.higher_sh
        );
    }
}

#[test]
fn splat_scene_soa_cache_invalidates_on_mutation() {
    let mut scene = fixture::tiny_gaussians();
    assert_eq!(scene.gaussian_cloud(0).expect("cached cloud").len(), 4);
    if let Some(PrimitiveSet::Gaussians(items)) = scene.sets_mut().first_mut() {
        items.truncate(2);
    }
    assert_eq!(
        scene.gaussian_cloud(0).expect("rebuilt cloud").len(),
        2,
        "mutating sets_mut must invalidate cached SoA cloud"
    );
}

#[test]
fn parallel_radix_sort_matches_naive_stable_sort_on_large_and_tied_inputs() {
    let n = 150_000_usize;
    let mixed: Vec<u16> = (0..n as u32)
        .map(|i| ((i.wrapping_mul(2_654_435_761)) >> 16) as u16)
        .collect();
    let tied: Vec<u16> = (0..n as u32).map(|i| (i % 19) as u16).collect();
    let uniform = vec![42_u16; n];
    for keys in [&mixed, &tied, &uniform] {
        let actual = radix_sort(keys);
        let mut expected: Vec<(u16, u32)> = keys
            .iter()
            .enumerate()
            .map(|(i, &k)| (k, i as u32))
            .collect();
        expected.sort_unstable();
        let expected_indices: Vec<u32> = expected.into_iter().map(|(_, i)| i).collect();
        assert_eq!(actual, expected_indices);
    }
}

#[test]
fn budgeted_lod_select_nth_keeps_exact_top_importance_in_depth_order() {
    let scene = fixture::gaussian_cloud(13, 10_000);
    let camera = Camera::look_at([0.0, 0.0, 4.0], [0.0, 0.0, 0.0]);
    let viewport = Viewport::new(160, 96);
    let uncapped =
        select_lod(&scene, &camera, viewport, &LodOptions::uncapped()).expect("uncapped");
    let capped_opts = LodOptions {
        max_primitives: 500,
        min_opacity: 1.0 / 255.0,
        min_radius_pixels: 2.0,
        cull_outside_viewport: true,
    };
    let capped_a = select_lod(&scene, &camera, viewport, &capped_opts).expect("capped a");
    let capped_b = select_lod(&scene, &camera, viewport, &capped_opts).expect("capped b");
    assert_eq!(capped_a, capped_b, "budgeted LOD must be deterministic");
    assert_eq!(capped_a.total_submitted(), 500);
    let stats = capped_a.stats(0).expect("stats");
    assert!(stats.budget_dropped > 0);
    assert_eq!(stats.candidates(), 10_000);

    // Selected indices must remain strictly front-to-back in quantized depth order.
    let sorted = sort_scene(&scene, &camera).expect("sort");
    let rank: Vec<usize> = {
        let full = sorted.indices(0).expect("indices");
        let mut table = vec![0_usize; full.len()];
        for (pos, &idx) in full.iter().enumerate() {
            table[idx as usize] = pos;
        }
        table
    };
    let kept = capped_a.indices(0).expect("kept");
    assert!(uncapped.total_submitted() >= kept.len());
    for pair in kept.windows(2) {
        assert!(
            rank[pair[0] as usize] < rank[pair[1] as usize],
            "budgeted LOD violated front-to-back depth order"
        );
    }
}

#[test]
#[ignore = "release-profile 5M LOD frame timing verification"]
fn bench_5m_lod_frames() {
    let scene = fixture::gaussian_cloud(7, 5_000_000);
    let camera = OrbitCamera::default().camera();
    let options = RenderOptions {
        lod: Some(LodOptions::for_target(LodTarget::Desktop)),
        ..RenderOptions::default()
    };
    for (label, viewport) in [
        ("lod-5m-frame-80x48", Viewport::new(80, 48)),
        ("lod-5m-frame-400x120", Viewport::new(400, 120)),
    ] {
        // 2 warmups
        for _ in 0..2 {
            let _ = render_scene(&scene, &camera, viewport, &options).expect("warmup");
        }
        let mut times_us = Vec::with_capacity(9);
        let mut last_covered = 0_usize;
        for _ in 0..9 {
            let start = std::time::Instant::now();
            let image = render_scene(&scene, &camera, viewport, &options).expect("render");
            times_us.push(start.elapsed().as_micros() as u64);
            last_covered = image
                .as_raw()
                .chunks_exact(4)
                .filter(|px| px[3] > 0)
                .count();
        }
        times_us.sort_unstable();
        let median = times_us[times_us.len() / 2];
        let p95 = times_us[(times_us.len() * 95).div_ceil(100).saturating_sub(1)];
        eprintln!(
            "{label}: min={} us median={} us p95={} us max={} us covered={last_covered}",
            times_us[0],
            median,
            p95,
            times_us[times_us.len() - 1]
        );
        assert!(
            median < 250_000,
            "{label} median {median} us exceeded 250 ms target"
        );
    }
}
