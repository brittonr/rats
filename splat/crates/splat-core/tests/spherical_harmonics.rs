//! Spherical-harmonics basis, degree caps and PLY `f_rest_*` round trips.

use splat_core::fixture;
use splat_core::format::{LoadLimits, SplatFormat, load_scene};
use splat_core::primitive::PrimitiveSet;
use splat_core::{
    Camera, RenderOptions, SH_MAX_DEGREE, SH_REST_COEFFICIENTS, ShCoefficients, SplatError,
    Viewport, basis_count, render_scene,
};

const SH_C1: f32 = 0.488_602_5;

fn coefficients(basis: usize, value: f32) -> ShCoefficients {
    let mut channel_major = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
    channel_major[0][basis] = value;
    ShCoefficients::from_channel_major(3, channel_major).expect("degree 3")
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.0e-6,
        "{actual} vs {expected}"
    );
}

#[test]
fn degree_one_basis_matches_the_3dgs_signs() {
    // The 3DGS rest basis is (-C1*y, +C1*z, -C1*x) for degrees 1.
    let y = coefficients(0, 1.0);
    assert_close(y.shade([0.0, 1.0, 0.0])[0], -SH_C1);
    assert_close(y.shade([0.0, -1.0, 0.0])[0], SH_C1);

    let z = coefficients(1, 1.0);
    assert_close(z.shade([0.0, 0.0, 1.0])[0], SH_C1);
    assert_close(z.shade([0.0, 0.0, -1.0])[0], -SH_C1);

    let x = coefficients(2, 1.0);
    assert_close(x.shade([1.0, 0.0, 0.0])[0], -SH_C1);
    assert_close(x.shade([-1.0, 0.0, 0.0])[0], SH_C1);

    // An axis direction leaves every other rest basis at zero.
    assert_close(y.shade([0.0, 1.0, 0.0])[1], 0.0);
    assert_close(y.shade([0.0, 1.0, 0.0])[2], 0.0);
}

#[test]
fn channel_major_input_keeps_channels_separate() {
    let mut channel_major = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
    channel_major[0][0] = 1.0;
    channel_major[1][1] = 2.0;
    channel_major[2][2] = 3.0;
    let sh = ShCoefficients::from_channel_major(1, channel_major).expect("degree 1");
    let shaded = sh.shade([1.0, 1.0, 1.0]);
    let normalizer = 3.0_f32.sqrt();
    assert_close(shaded[0], -SH_C1 / normalizer);
    assert_close(shaded[1], 2.0 * SH_C1 / normalizer);
    assert_close(shaded[2], -3.0 * SH_C1 / normalizer);
}

#[test]
fn entries_above_the_stored_degree_are_zeroed() {
    let mut channel_major = [[1.0_f32; SH_REST_COEFFICIENTS]; 3];
    let one = ShCoefficients::from_channel_major(1, channel_major).expect("degree 1");
    assert_eq!(one.degree(), 1);
    assert_eq!(basis_count(1), 3);
    assert!(one.rest()[3..].iter().all(|entry| *entry == [0.0; 3]));

    let two = ShCoefficients::from_channel_major(2, channel_major).expect("degree 2");
    assert_eq!(basis_count(2), 8);
    assert!(two.rest()[8..].iter().all(|entry| *entry == [0.0; 3]));

    channel_major[0][14] = 2.0;
    let three = ShCoefficients::from_channel_major(3, channel_major).expect("degree 3");
    assert_eq!(three.degree(), SH_MAX_DEGREE);
    assert_eq!(three.rest()[14], [2.0, 1.0, 1.0]);
}

#[test]
fn invalid_degrees_and_non_finite_values_are_rejected() {
    let zeros = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
    assert!(ShCoefficients::from_channel_major(0, zeros).is_none());
    assert!(ShCoefficients::from_channel_major(4, zeros).is_none());

    let mut non_finite = zeros;
    non_finite[1][0] = f32::NAN;
    assert!(ShCoefficients::from_channel_major(1, non_finite).is_none());
    non_finite[1][0] = f32::INFINITY;
    assert!(ShCoefficients::from_channel_major(3, non_finite).is_none());

    // Values beyond the declared degree are ignored, not validated.
    non_finite[1][0] = 0.0;
    non_finite[2][14] = f32::NAN;
    assert!(ShCoefficients::from_channel_major(1, non_finite).is_some());
}

#[test]
fn degree_cap_skips_higher_coefficients() {
    // Basis entry 8 is the first degree-3 term.
    let sh = coefficients(8, 1.0);
    let direction = [0.3_f32, 0.9, 0.2];
    assert_close(sh.shade_capped(direction, 0)[0], 0.0);
    assert_close(sh.shade_capped(direction, 1)[0], 0.0);
    assert_close(sh.shade_capped(direction, 2)[0], 0.0);
    assert_ne!(sh.shade_capped(direction, 3)[0], 0.0);
    assert_eq!(
        sh.shade_capped(direction, 3),
        sh.shade_capped(direction, 200)
    );

    // Degree 1 coefficients survive the full and capped evaluations.
    let first = coefficients(0, 1.0);
    assert_eq!(first.shade(direction), first.shade_capped(direction, 3));
    assert_eq!(first.shade(direction), first.shade_capped(direction, 1));
}

#[test]
fn degenerate_direction_contributes_nothing() {
    let sh = ShCoefficients::from_channel_major(3, [[1.0_f32; SH_REST_COEFFICIENTS]; 3])
        .expect("degree 3");
    assert_eq!(sh.shade([0.0, 0.0, 0.0]), [0.0; 3]);
    assert_eq!(sh.shade([f32::NAN, 0.0, 1.0]), [0.0; 3]);
}

#[test]
fn scene_capabilities_report_the_highest_rest_degree() {
    assert_eq!(fixture::tiny_gaussians().capabilities().max_sh_degree, 0);
    let shaded = fixture::shaded_gaussians().capabilities();
    assert_eq!(shaded.max_sh_degree, 3);
    assert!(shaded.needs_sort);
    assert!(shaded.needs_blending);
}

#[test]
fn raster_degree_cap_changes_pixels_deterministically() {
    let scene = fixture::shaded_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let viewport = Viewport::new(32, 32);
    let full = RenderOptions::default();
    let degree_zero = RenderOptions {
        max_sh_degree: 0,
        ..RenderOptions::default()
    };
    let first = render_scene(&scene, &camera, viewport, &full).expect("renders");
    let second = render_scene(&scene, &camera, viewport, &full).expect("renders");
    let capped = render_scene(&scene, &camera, viewport, &degree_zero).expect("renders");
    assert_eq!(first, second, "SH evaluation is byte-stable");
    assert_ne!(
        first.as_raw(),
        capped.as_raw(),
        "the rest SH term changes the composited frame"
    );

    let degree_two = RenderOptions {
        max_sh_degree: 2,
        ..RenderOptions::default()
    };
    let two = render_scene(&scene, &camera, viewport, &degree_two).expect("renders");
    assert_ne!(first.as_raw(), two.as_raw(), "degree 3 differs from 2");
}

#[test]
fn shaded_ply_round_trip_preserves_the_rest_term() {
    let scene = fixture::shaded_gaussians();
    let bytes = fixture::export_ply(&scene).expect("exports");
    assert_eq!(
        bytes,
        fixture::export_ply(&scene).expect("exports"),
        "SH PLY export is byte-stable"
    );
    let header = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    for index in 0..45 {
        assert!(
            header.contains(&format!("property float f_rest_{index}")),
            "header carries f_rest_{index}"
        );
    }
    assert!(!header.contains("property float f_rest_45"));

    let loaded = load_scene(&bytes, SplatFormat::Ply, &LoadLimits::default()).expect("loads");
    let PrimitiveSet::Gaussians(original) = &scene.sets()[0] else {
        panic!("expected Gaussians");
    };
    let PrimitiveSet::Gaussians(round_tripped) = &loaded.sets()[0] else {
        panic!("expected Gaussians");
    };
    assert_eq!(original.len(), round_tripped.len());
    let direction = [0.4_f32, 0.7, 0.2];
    for (left, right) in original.iter().zip(round_tripped) {
        assert_eq!(right.higher_sh.expect("rest coefficients").degree(), 3);
        let expected = left.higher_sh.expect("fixture rest").shade(direction);
        let actual = right.higher_sh.expect("loaded rest").shade(direction);
        for channel in 0..3 {
            assert!(
                (actual[channel] - expected[channel]).abs() <= 1.0e-6,
                "channel {channel}: {actual:?} vs {expected:?}"
            );
        }
    }
}

#[test]
fn higher_sh_is_rejected_by_formats_without_rest_storage() {
    let scene = fixture::shaded_gaussians();
    for (format, name) in [(SplatFormat::Splat, "splat"), (SplatFormat::Spz, "spz")] {
        let error = splat_core::export::export(&scene, format).expect_err("must refuse");
        match error {
            SplatError::Unsupported {
                format: got,
                detail,
            } => {
                assert_eq!(got, name);
                assert!(detail.contains("spherical harmonics"), "{detail}");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}

#[test]
fn ply_rejects_out_of_order_and_unknown_rest_counts() {
    let scene = fixture::shaded_gaussians();
    let bytes = fixture::export_ply(&scene).expect("exports");
    let header_end = bytes
        .windows(10)
        .position(|window| window == b"end_header")
        .expect("header");
    let header = String::from_utf8_lossy(&bytes[..header_end]).to_string();
    assert!(header.contains("property float f_rest_0\n"));
    let swapped = header
        .replace("property float f_rest_0\n", "property float f_rest_TMP\n")
        .replace("property float f_rest_1\n", "property float f_rest_0\n")
        .replace("property float f_rest_TMP\n", "property float f_rest_1\n");
    let mut broken = swapped.into_bytes();
    broken.extend_from_slice(&bytes[header_end..]);
    assert!(matches!(
        load_scene(&broken, SplatFormat::Ply, &LoadLimits::default()),
        Err(SplatError::Malformed { .. })
    ));

    let ascii = |rest: usize| {
        let mut header = String::from(
            "ply\nformat ascii 1.0\nelement vertex 1\n\
             property float x\nproperty float y\nproperty float z\n\
             property float scale_0\nproperty float scale_1\nproperty float scale_2\n\
             property float f_dc_0\nproperty float f_dc_1\nproperty float f_dc_2\n\
             property float opacity\n\
             property float rot_0\nproperty float rot_1\nproperty float rot_2\nproperty float rot_3\n",
        );
        for index in 0..rest {
            use std::fmt::Write as _;
            writeln!(header, "property float f_rest_{index}").expect("header");
        }
        header.push_str("end_header\n0 0 0 0 0 0 0 0 0 0 1 0 0 0");
        for _ in 0..rest {
            header.push_str(" 0");
        }
        header.push('\n');
        header
    };
    assert!(matches!(
        load_scene(
            ascii(1).as_bytes(),
            SplatFormat::Ply,
            &LoadLimits::default()
        ),
        Err(SplatError::Unsupported { .. })
    ));
    let loaded = load_scene(
        ascii(9).as_bytes(),
        SplatFormat::Ply,
        &LoadLimits::default(),
    )
    .expect("nine rest values are degree 1");
    let PrimitiveSet::Gaussians(items) = &loaded.sets()[0] else {
        panic!("expected Gaussians");
    };
    assert_eq!(
        items
            .get(0)
            .expect("first gaussian")
            .higher_sh
            .expect("degree 1")
            .degree(),
        1
    );
}
