//! CPU fallback and headless tiny-skia frame behaviour.

use iced::Theme;
use iced::widget::image::Handle;
use iced_splat::{
    OrbitCamera, SplatCameraInput, SplatView, render_handle, render_handle_with_options,
    render_orbit_handle,
};
use iced_widgets::headless::HeadlessSurface;
use splat_core::{Camera, RenderOptions, fixture};

const MESH_DIGEST: &str = "0a3da58cd99481f95c435193bf1a5b5a1f2e04f16d82ba9f5a68356b250ecb38";
const HEADLESS_DIGEST: &str = "d1103dc168ef6d59106a440027bf2ed45867b497a7d0540f7a4970a5b947cfcf";

fn handle_rgba(handle: &Handle) -> (u32, u32, &[u8]) {
    match handle {
        Handle::Rgba {
            width,
            height,
            pixels,
            ..
        } => (*width, *height, pixels),
        _ => panic!("expected an RGBA handle"),
    }
}

#[test]
fn handle_carries_rgba_pixels() {
    let scene = fixture::tiny_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let handle = render_handle(&scene, &camera, 12, 8).expect("renders");
    let (width, height, pixels) = handle_rgba(&handle);
    assert_eq!((width, height), (12, 8));
    assert_eq!(pixels.len(), 12 * 8 * 4);
    assert!(pixels.chunks_exact(4).any(|pixel| pixel[3] > 0));
}

#[test]
fn orbit_handle_matches_projected_camera_handle() {
    let scene = fixture::tiny_triangles();
    let orbit = OrbitCamera::default();
    let via_orbit = render_orbit_handle(&scene, &orbit, 22, 14).expect("renders");
    let direct = render_handle(&scene, &orbit.camera(), 22, 14).expect("renders");
    assert_eq!(handle_rgba(&via_orbit), handle_rgba(&direct));
}

#[test]
fn view_rerenders_only_on_camera_change() {
    let mut view = SplatView::new(fixture::pixel_art_grid(7), OrbitCamera::default(), 16, 12)
        .expect("renders");
    assert_eq!(view.renders(), 1);
    assert!(
        !view
            .apply(SplatCameraInput::Zoom { factor: 1.0 })
            .expect("applies")
    );
    assert_eq!(view.renders(), 1);
    assert!(
        view.apply(SplatCameraInput::Orbit {
            yaw_delta: 0.3,
            pitch_delta: 0.0,
        })
        .expect("applies")
    );
    assert_eq!(view.renders(), 2);
    view.resize(20, 10).expect("resizes");
    assert_eq!(view.renders(), 3);
    view.resize(20, 10).expect("same size is a no-op");
    assert_eq!(view.renders(), 3);
    assert_eq!(view.scene().primitive_count(), 64);
    let _widget = view.image();
}

#[test]
fn invalid_viewport_is_a_typed_error() {
    let scene = fixture::tiny_triangles();
    let camera = Camera::look_at([0.0, 0.0, 2.6], [0.0, 0.0, 0.0]);
    assert!(matches!(
        render_handle(&scene, &camera, 0, 8),
        Err(splat_core::SplatError::InvalidViewport { .. })
    ));
}

#[test]
fn receipt_reports_the_cpu_fallback_only() {
    #[cfg(not(feature = "gpu"))]
    assert_eq!(
        iced_splat::gpu_path(),
        None,
        "no GPU shader widget is compiled into this build"
    );
    #[cfg(feature = "gpu")]
    assert_eq!(
        iced_splat::gpu_path(),
        Some("wgpu-27"),
        "the opt-in GPU feature must report the wgpu 27 shader widget"
    );
    assert_eq!(iced_splat::sh_degree_supported(), 3);
}

#[test]
fn cpu_fallback_evaluates_higher_sh_and_honours_the_cap() {
    let scene = fixture::shaded_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]);
    let full = render_handle(&scene, &camera, 32, 32).expect("renders");
    let repeated = render_handle(&scene, &camera, 32, 32).expect("renders");
    assert_eq!(handle_rgba(&full), handle_rgba(&repeated));
    let capped = render_handle_with_options(
        &scene,
        &camera,
        32,
        32,
        &RenderOptions {
            max_sh_degree: 0,
            ..RenderOptions::default()
        },
    )
    .expect("renders");
    assert_ne!(
        handle_rgba(&full).2,
        handle_rgba(&capped).2,
        "the rest SH term reaches the Iced handle"
    );

    let view = SplatView::new_with_options(
        scene,
        OrbitCamera::default(),
        16,
        16,
        RenderOptions {
            max_sh_degree: 1,
            ..RenderOptions::default()
        },
    )
    .expect("renders");
    assert_eq!(view.options().max_sh_degree, 1);
}

#[test]
fn opaque_mesh_frame_is_byte_stable() {
    let scene = fixture::triangle_mesh(5, 6);
    let camera = Camera::look_at([0.0, 0.0, 3.2], [0.0, 0.0, 0.0]);
    let first = render_handle(&scene, &camera, 48, 32).expect("renders");
    let second = render_handle(&scene, &camera, 48, 32).expect("renders");
    let (_, _, pixels) = handle_rgba(&first);
    assert_eq!(handle_rgba(&first), handle_rgba(&second));
    assert!(pixels.chunks_exact(4).any(|pixel| pixel[3] == 255));
    assert_eq!(
        ratcore::hash::blake3_hex(pixels),
        MESH_DIGEST,
        "opaque mesh frame changed; refresh only for an intentional raster change"
    );
}

#[test]
fn tiny_skia_headless_golden() {
    let view =
        SplatView::new(fixture::tiny_gaussians(), OrbitCamera::default(), 96, 64).expect("renders");
    let mut surface = HeadlessSurface::new(96, 64, iced::Color::from_rgba(0.0, 0.0, 0.0, 0.0))
        .expect("headless surface");
    let capture = surface.render::<()>(view.image(), &Theme::Dark);
    assert_eq!((capture.width(), capture.height()), (96, 64));
    assert!(
        capture
            .rgba()
            .chunks_exact(4)
            .any(|pixel| pixel[3] > 0 && pixel[..3] != [0, 0, 0]),
        "the splat image must paint pixels through tiny-skia"
    );
    assert_eq!(
        capture.blake3(),
        HEADLESS_DIGEST,
        "tiny-skia capture changed; refresh only for an intentional raster change"
    );
}
