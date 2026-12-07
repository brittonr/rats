//! Half-block buffer snapshots, palette fallback, PNG handoff and orbit input.

use std::fs;
use std::path::{Path, PathBuf};

use rat_splat::{HalfBlockStyle, OrbitCamera, SplatCameraInput, SplatFrame, SplatWidget};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use splat_core::primitive::{Gaussian, PrimitiveSet, SplatScene};
use splat_core::fixture;
use splat_core::LodTarget;

fn camera() -> splat_core::Camera {
    splat_core::Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0)
}

fn encode_colour(colour: Color) -> String {
    match colour {
        Color::Rgb(red, green, blue) => format!("rgb({red},{green},{blue})"),
        Color::Indexed(index) => format!("idx({index})"),
        other => format!("{other:?}"),
    }
}

fn buffer_snapshot(
    scene: &splat_core::SplatScene,
    width: u16,
    height: u16,
    style: HalfBlockStyle,
) -> String {
    let frame = SplatFrame::render(scene, &camera(), width, height).expect("renders");
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame_area| {
            frame_area.render_widget(
                SplatWidget::new(frame.image()).with_style(style),
                frame_area.area(),
            );
        })
        .expect("draws");
    let buffer = terminal.backend().buffer().clone();
    let mut text = String::new();
    for y in 0..height {
        for x in 0..width {
            let cell = &buffer[(x, y)];
            text.push_str(cell.symbol());
            text.push('|');
            text.push_str(&encode_colour(cell.fg));
            text.push('|');
            text.push_str(&encode_colour(cell.bg));
            text.push('\n');
        }
    }
    text
}

fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(name)
}

fn check_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("SPLAT_BLESS").is_some() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("golden directory");
        }
        fs::write(&path, actual).expect("write golden");
        return;
    }
    let expected = fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "missing golden {}: {error}; run SPLAT_BLESS=1 cargo test -p rat-splat",
            path.display()
        )
    });
    assert_eq!(actual, expected, "half-block buffer drifted for {name}");
}

#[test]
fn half_block_buffer_snapshot_is_stable() {
    let snapshot = buffer_snapshot(&fixture::tiny_gaussians(), 9, 5, HalfBlockStyle::TrueColor);
    check_golden("tiny-gaussians-9x5.truecolor.txt", &snapshot);
    assert!(snapshot.contains('▀'), "covered cells use half blocks");
    assert!(snapshot.contains("rgb("), "true colour path emits RGB");
}

#[test]
fn ansi256_fallback_quantizes_to_indexed_colours() {
    let snapshot = buffer_snapshot(&fixture::tiny_gaussians(), 9, 5, HalfBlockStyle::Ansi256);
    check_golden("tiny-gaussians-9x5.ansi256.txt", &snapshot);
    assert!(!snapshot.contains("rgb("));
    assert!(snapshot.contains("idx("));
}

#[test]
fn soft_triangle_buffer_snapshot_is_stable() {
    let snapshot = buffer_snapshot(&fixture::tiny_triangles(), 9, 5, HalfBlockStyle::TrueColor);
    check_golden("tiny-triangles-9x5.truecolor.txt", &snapshot);
    assert!(
        snapshot.contains('▀'),
        "blended triangles paint half blocks"
    );
    assert!(snapshot.contains("rgb("), "true colour path emits RGB");
}

#[test]
fn opaque_mesh_buffer_snapshot_is_stable() {
    let snapshot = buffer_snapshot(
        &fixture::triangle_mesh(7, 12),
        9,
        5,
        HalfBlockStyle::TrueColor,
    );
    check_golden("triangle-mesh-9x5.truecolor.txt", &snapshot);
    assert!(snapshot.contains('▀'), "opaque mesh paints half blocks");
    assert!(snapshot.contains("rgb("), "true colour path emits RGB");
}

#[test]
fn empty_frames_paint_spaces() {
    let frame = SplatFrame::render(&splat_core::SplatScene::new(), &camera(), 4, 3)
        .expect("empty scene renders");
    let mut terminal = Terminal::new(TestBackend::new(4, 3)).expect("terminal");
    terminal
        .draw(|area| {
            area.render_widget(SplatWidget::new(frame.image()), area.area());
        })
        .expect("draws");
    let buffer = terminal.backend().buffer();
    for y in 0..3 {
        for x in 0..4 {
            assert_eq!(buffer[(x, y)].symbol(), " ");
        }
    }
}

#[test]
fn png_export_round_trips_the_frame() {
    let scene = fixture::tiny_triangles();
    let frame = SplatFrame::render(&scene, &camera(), 8, 4).expect("renders");
    let bytes = frame.encode_png().expect("encodes");
    assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    let mut decoder = png::Decoder::new(std::io::Cursor::new(&bytes))
        .read_info()
        .expect("png");
    let mut pixels = vec![0; decoder.output_buffer_size().expect("bounded")];
    let info = decoder.next_frame(&mut pixels).expect("frame");
    assert_eq!((info.width, info.height), (8, 8));
    assert_eq!(&pixels[..info.buffer_size()], frame.image().as_raw());
}

#[test]
fn orbit_input_changes_and_clamps_the_camera() {
    let mut orbit = OrbitCamera::default();
    let rest = orbit.camera();
    assert!(orbit.apply(SplatCameraInput::Orbit {
        yaw_delta: 0.5,
        pitch_delta: 0.2,
    }));
    let orbited = orbit.camera();
    assert_ne!(rest.position, orbited.position);

    assert!(orbit.apply(SplatCameraInput::Zoom { factor: 2.0 }));
    assert!((orbit.distance - 8.0).abs() < 1.0e-5);
    for _ in 0..20 {
        orbit.apply(SplatCameraInput::Zoom { factor: 10.0 });
    }
    assert!(orbit.distance <= 40.0);
    for _ in 0..20 {
        orbit.apply(SplatCameraInput::Zoom { factor: 0.01 });
    }
    assert!(orbit.distance >= 0.5);

    for _ in 0..20 {
        orbit.apply(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: 1.0,
        });
    }
    assert!((orbit.pitch - 1.45).abs() < 1.0e-6);

    assert!(orbit.apply(SplatCameraInput::Reset));
    assert_eq!(orbit, OrbitCamera::default());
    assert!(!orbit.apply(SplatCameraInput::Reset));
    assert!(!orbit.apply(SplatCameraInput::Zoom { factor: f32::NAN }));
    assert!(!orbit.apply(SplatCameraInput::Zoom { factor: 0.0 }));
}

#[test]
fn orbit_frame_renders_through_the_typed_camera() {
    let scene = fixture::pixel_art_grid(3);
    let mut orbit = OrbitCamera::default();
    let first = SplatFrame::render_orbit(&scene, &orbit, 12, 6).expect("renders");
    orbit.apply(SplatCameraInput::Orbit {
        yaw_delta: 0.4,
        pitch_delta: 0.1,
    });
    let second = SplatFrame::render_orbit(&scene, &orbit, 12, 6).expect("renders");
    assert_ne!(first, second);
}

#[test]
fn shaded_gaussian_buffer_snapshot_is_stable() {
    let snapshot = buffer_snapshot(
        &fixture::shaded_gaussians(),
        9,
        5,
        HalfBlockStyle::TrueColor,
    );
    check_golden("shaded-gaussians-9x5.truecolor.txt", &snapshot);
    assert!(snapshot.contains('▀'), "SH gaussians paint half blocks");
    assert!(snapshot.contains("rgb("), "true colour path emits RGB");
}

#[test]
fn terminal_target_culls_subpixel_splats() {
    let big = Gaussian {
        position: [0.0, 0.0, 0.0],
        scale: [0.35; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        opacity: 1.0,
        color: [0.9, 0.3, 0.2],
        higher_sh: None,
    };
    let mut items = vec![big];
    for index in 0..5_000 {
        let offset = index as f32 * 1.0e-4;
        items.push(Gaussian {
            position: [offset - 0.25, 0.1, 0.0],
            scale: [1.0e-6; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 1.0,
            color: [0.2, 0.8, 0.9],
            higher_sh: None,
        });
    }
    let scene = SplatScene::new().with_set(PrimitiveSet::Gaussians(items));
    let only_big = SplatScene::new().with_set(PrimitiveSet::Gaussians(vec![big]));
    let orbit = OrbitCamera::default();
    let target = SplatFrame::render_orbit_for_target(
        &scene,
        &orbit,
        9,
        5,
        LodTarget::Terminal,
    )
    .expect("target renders");
    let reference = SplatFrame::render_orbit(&only_big, &orbit, 9, 5).expect("reference");
    let uncapped = SplatFrame::render_orbit(&scene, &orbit, 9, 5).expect("uncapped");
    assert_eq!(
        target, reference,
        "the terminal target drops every subpixel Gaussian"
    );
    assert_ne!(target, uncapped, "the uncapped path still paints them");
}
