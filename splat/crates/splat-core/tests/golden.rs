//! Checked-in golden PNGs for the CPU rasterizers.
//!
//! Refresh with `SPLAT_BLESS=1 cargo test -p splat-core --test golden`.
//! The PNG bytes themselves are compared, so a format or raster drift is
//! visible as a changed file rather than a silently accepted tolerance.

use std::fs;
use std::path::{Path, PathBuf};

use splat_core::fixture;
use splat_core::{Camera, RenderOptions, RgbaImage, Viewport, render_scene};

fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(name)
}

fn encode_png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(image.as_raw()).expect("png data");
    writer.finish().expect("png finish");
    bytes
}

fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("valid golden PNG");
    let mut pixels = vec![0; decoder.output_buffer_size().expect("bounded golden")];
    let info = decoder.next_frame(&mut pixels).expect("one frame");
    pixels.truncate(info.buffer_size());
    (info.width, info.height, pixels)
}

fn check_golden(name: &str, image: &RgbaImage) {
    let path = golden_path(name);
    let encoded = encode_png(image);
    if std::env::var_os("SPLAT_BLESS").is_some() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("golden directory");
        }
        fs::write(&path, &encoded).expect("write golden");
        return;
    }
    let expected = fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "missing golden {}: {error}; run SPLAT_BLESS=1 cargo test -p splat-core --test golden",
            path.display()
        )
    });
    assert_eq!(
        encoded, expected,
        "PNG bytes drifted for {name}; inspect the image and bless intentionally"
    );
    let (width, height, pixels) = decode_png(&expected);
    assert_eq!((width, height), (image.width(), image.height()));
    assert_eq!(pixels, image.as_raw(), "decoded golden pixels");
}

#[test]
fn blended_pixel_art_golden() {
    let scene = fixture::pixel_art_grid(7);
    let camera = Camera::look_at([0.0, 0.0, 4.5], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let options = RenderOptions {
        background: [8, 9, 14, 255],
        ..RenderOptions::default()
    };
    let image = render_scene(&scene, &camera, Viewport::new(48, 48), &options).expect("renders");
    check_golden("pixel-art-gaussians-48x48.png", &image);
}

#[test]
fn soft_triangle_golden() {
    let scene = fixture::tiny_triangles();
    let camera = Camera::look_at([0.0, 0.0, 2.6], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let options = RenderOptions {
        background: [10, 10, 16, 255],
        ..RenderOptions::default()
    };
    let image = render_scene(&scene, &camera, Viewport::new(32, 32), &options).expect("renders");
    check_golden("soft-triangles-32x32.png", &image);
}

#[test]
fn shaded_gaussian_golden() {
    let scene = fixture::shaded_gaussians();
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    let options = RenderOptions {
        background: [9, 11, 16, 255],
        ..RenderOptions::default()
    };
    let image = render_scene(&scene, &camera, Viewport::new(32, 32), &options).expect("renders");
    check_golden("shaded-gaussians-32x32.png", &image);
}

#[test]
fn opaque_mesh_golden() {
    let scene = fixture::triangle_mesh(3, 4);
    let camera = Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(60.0)
        .with_clip(0.1, 20.0);
    let options = RenderOptions {
        background: [7, 10, 18, 255],
        ..RenderOptions::default()
    };
    let image = render_scene(&scene, &camera, Viewport::new(48, 48), &options).expect("renders");
    check_golden("mesh-grid-48x48.png", &image);
}

#[test]
fn png_encoding_is_byte_stable() {
    let scene = fixture::tiny_gaussians();
    let image = render_scene(
        &scene,
        &Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0]),
        Viewport::new(24, 24),
        &RenderOptions::default(),
    )
    .expect("renders");
    assert_eq!(encode_png(&image), encode_png(&image));
}
