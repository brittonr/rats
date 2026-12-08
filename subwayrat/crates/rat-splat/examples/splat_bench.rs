//! Measures the CPU splat sort, raster and half-block paths.
//!
//! Writes a `rats.splat-bench.v1` receipt to stdout. Fixtures are generated in
//! memory from fixed seeds. Each measurement has two warm-ups and nine direct
//! release-profile samples by default; every timed call is followed by a
//! semantic output hash, which must stay equal for all samples.
//!
//! This is one local observation, not a performance budget. GPU sort/raster,
//! WebP export and SOG loading are recorded as blocked because no available
//! backend or decoder exists in this workspace.
//!
//! Usage: `cargo run --release --offline -p rat-splat --example splat_bench
//! [samples]`.

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use rat_splat::SplatFrame;
use splat_core::orbit::OrbitCamera;
use splat_core::{
    LodOptions, LodSelection, LodTarget, PrimitiveSet, RenderOptions, RgbaImage, SortOrder,
    SortedScene, SplatScene, Viewport, fixture, render_scene, select_lod, sort_scene,
};

const SCHEMA: &str = "rats.splat-bench.v1";
const DEFAULT_SAMPLES: usize = 9;
const WARMUPS: usize = 2;
const SAMPLE_TIMEOUT: Duration = Duration::from_secs(5);
const GAUSSIAN_SEED: u64 = 7;
const GAUSSIAN_100K: usize = 100_000;
const GAUSSIAN_1M: usize = 1_000_000;
const GAUSSIAN_5M: usize = 5_000_000;
const SOFT_TRIANGLE_SEED: u64 = 11;
const SOFT_TRIANGLES: usize = 65_536;
const MESH_SEED: u64 = 3;
const MESH_GRID: u32 = 1001;
const CORE_SMALL: (u32, u32) = (80, 48);
const CORE_LARGE: (u32, u32) = (400, 120);
const CELL_SMALL: (u16, u16) = (80, 24);
const CELL_LARGE: (u16, u16) = (200, 60);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "splat_bench: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Err("run with --release; debug timings are not measured evidence".into());
    }
    let samples = match env::args().nth(1) {
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|value| *value > 0)
            .ok_or_else(|| "samples must be a positive integer".to_string())?,
        None => DEFAULT_SAMPLES,
    };
    if env::args().nth(2).is_some() {
        return Err("unexpected extra argument".into());
    }

    let gaussians_100k = fixture::gaussian_cloud(GAUSSIAN_SEED, GAUSSIAN_100K);
    let gaussians_1m = fixture::gaussian_cloud(GAUSSIAN_SEED, GAUSSIAN_1M);
    let gaussians_5m = fixture::gaussian_cloud(GAUSSIAN_SEED, GAUSSIAN_5M);
    let soft_triangles = fixture::soft_triangle_cloud(SOFT_TRIANGLE_SEED, SOFT_TRIANGLES);
    let mesh = fixture::triangle_mesh(MESH_SEED, MESH_GRID);
    let gaussian_100k_count = gaussian_count(&gaussians_100k)?;
    let gaussian_1m_count = gaussian_count(&gaussians_1m)?;
    let gaussian_5m_count = gaussian_count(&gaussians_5m)?;
    let soft_triangle_count = soft_triangle_count(&soft_triangles)?;
    let (mesh_vertices, mesh_triangles) = mesh_counts(&mesh)?;
    if gaussian_100k_count != GAUSSIAN_100K
        || gaussian_1m_count != GAUSSIAN_1M
        || gaussian_5m_count != GAUSSIAN_5M
    {
        return Err("gaussian fixture count mismatch".into());
    }
    if soft_triangle_count != SOFT_TRIANGLES {
        return Err(format!(
            "soft-triangle fixture has {soft_triangle_count} triangles, expected {SOFT_TRIANGLES}"
        ));
    }
    if mesh_triangles != 2_000_000 {
        return Err(format!(
            "mesh fixture has {mesh_triangles} triangles, expected 2,000,000"
        ));
    }

    let orbit = OrbitCamera::default();
    let camera = orbit.camera();
    let options = RenderOptions::default();
    let small = Viewport::new(CORE_SMALL.0, CORE_SMALL.1);
    let large = Viewport::new(CORE_LARGE.0, CORE_LARGE.1);
    let mut measurements = Vec::new();

    for (count, scene, label, primitives) in [
        (
            GAUSSIAN_100K,
            &gaussians_100k,
            "gaussian-cloud-100k",
            gaussian_100k_count,
        ),
        (
            GAUSSIAN_1M,
            &gaussians_1m,
            "gaussian-cloud-1m",
            gaussian_1m_count,
        ),
    ] {
        measurements.push(measure(
            spec(
                if count == GAUSSIAN_100K {
                    "sort-gaussians-100k"
                } else {
                    "sort-gaussians-1m"
                },
                "sort-only",
                "sort_scene",
                label,
                primitives,
                "none",
            ),
            samples,
            || sort_scene(scene, &camera).map_err(|error| error.to_string()),
            digest_order,
        )?);
        for (viewport, viewport_label) in [(small, "core-80x48"), (large, "core-400x120")] {
            measurements.push(measure(
                spec(
                    if count == GAUSSIAN_100K {
                        if viewport.width == CORE_SMALL.0 {
                            "raster-gaussians-100k-80x48"
                        } else {
                            "raster-gaussians-100k-400x120"
                        }
                    } else if viewport.width == CORE_SMALL.0 {
                        "raster-gaussians-1m-80x48"
                    } else {
                        "raster-gaussians-1m-400x120"
                    },
                    "render-sort-and-raster",
                    "render_scene",
                    label,
                    primitives,
                    viewport_label,
                ),
                samples,
                || {
                    render_scene(scene, &camera, viewport, &options)
                        .map_err(|error| error.to_string())
                },
                digest_image,
            )?);
        }
    }

    measurements.push(measure(
        spec(
            "sort-soft-triangles-64k",
            "sort-only",
            "sort_scene",
            "soft-triangle-cloud-64k",
            soft_triangle_count,
            "none",
        ),
        samples,
        || sort_scene(&soft_triangles, &camera).map_err(|error| error.to_string()),
        digest_order,
    )?);
    for (viewport, viewport_label) in [(small, "core-80x48"), (large, "core-400x120")] {
        measurements.push(measure(
            spec(
                if viewport.width == CORE_SMALL.0 {
                    "raster-soft-triangles-64k-80x48"
                } else {
                    "raster-soft-triangles-64k-400x120"
                },
                "render-sort-and-raster",
                "render_scene",
                "soft-triangle-cloud-64k",
                soft_triangle_count,
                viewport_label,
            ),
            samples,
            || {
                render_scene(&soft_triangles, &camera, viewport, &options)
                    .map_err(|error| error.to_string())
            },
            digest_image,
        )?);
    }
    measurements.push(measure(
        spec(
            "frame-soft-triangles-64k-80x24",
            "half-block-render",
            "SplatFrame::render_orbit",
            "soft-triangle-cloud-64k",
            soft_triangle_count,
            "half-block-80x24",
        ),
        samples,
        || {
            SplatFrame::render_orbit(&soft_triangles, &orbit, CELL_SMALL.0, CELL_SMALL.1)
                .map_err(|error| error.to_string())
        },
        |frame: &SplatFrame| digest_image(frame.image()),
    )?);

    measurements.push(measure(
        spec(
            "order-opaque-mesh-2m",
            "order-only-submission",
            "sort_scene",
            "triangle-mesh-1001",
            mesh_triangles,
            "none",
        ),
        samples,
        || sort_scene(&mesh, &camera).map_err(|error| error.to_string()),
        digest_order,
    )?);
    for (viewport, viewport_label) in [(small, "core-80x48"), (large, "core-400x120")] {
        measurements.push(measure(
            spec(
                if viewport.width == CORE_SMALL.0 {
                    "raster-opaque-mesh-2m-80x48"
                } else {
                    "raster-opaque-mesh-2m-400x120"
                },
                "render-opaque-no-sort",
                "render_scene",
                "triangle-mesh-1001",
                mesh_triangles,
                viewport_label,
            ),
            samples,
            || render_scene(&mesh, &camera, viewport, &options).map_err(|error| error.to_string()),
            digest_image,
        )?);
    }

    for (cells, label) in [
        (CELL_SMALL, "half-block-80x24"),
        (CELL_LARGE, "half-block-200x60"),
    ] {
        measurements.push(measure(
            spec(
                if cells.0 == CELL_SMALL.0 {
                    "frame-gaussians-1m-80x24"
                } else {
                    "frame-gaussians-1m-200x60"
                },
                "half-block-render",
                "SplatFrame::render_orbit",
                "gaussian-cloud-1m",
                gaussian_1m_count,
                label,
            ),
            samples,
            || {
                SplatFrame::render_orbit(&gaussians_1m, &orbit, cells.0, cells.1)
                    .map_err(|error| error.to_string())
            },
            |frame: &SplatFrame| digest_image(frame.image()),
        )?);
    }

    measurements.push(measure(
        spec(
            "sort-gaussians-5m",
            "sort-only",
            "sort_scene",
            "gaussian-cloud-5m",
            GAUSSIAN_5M,
            "none",
        ),
        samples,
        || sort_scene(&gaussians_5m, &camera).map_err(|error| error.to_string()),
        digest_order,
    )?);
    let desktop_lod = LodOptions::for_target(LodTarget::Desktop);
    measurements.push(measure(
        spec(
            "lod-gaussians-5m-400x120",
            "lod-cull-and-order",
            "select_lod",
            "gaussian-cloud-5m",
            GAUSSIAN_5M,
            "core-400x120",
        ),
        samples,
        || {
            select_lod(&gaussians_5m, &camera, large, &desktop_lod)
                .map_err(|error| error.to_string())
        },
        digest_lod,
    )?);
    // A full LOD frame over 5M Gaussians exceeds the five-second per-sample
    // bound on this host: 5.286 s at 80x48 and 5.755 s at 400x120 on the first
    // attempts. The frame cells are recorded as blocked instead of widening
    // the checked protocol; the LOD selection above isolates the culling cost.

    let mut receipt = String::new();
    receipt.push_str(&format!("schema={SCHEMA}\n"));
    receipt.push_str("profile=release\n");
    receipt.push_str(&format!(
        "target={}-{}\n",
        env::consts::ARCH,
        env::consts::OS
    ));
    receipt.push_str("backend=cpu\n");
    receipt.push_str(&format!("warmups={WARMUPS}\n"));
    receipt.push_str(&format!("samples={samples}\n"));
    receipt.push_str(&format!(
        "sample_timeout_ms={}\n",
        SAMPLE_TIMEOUT.as_millis()
    ));
    receipt.push_str("camera=orbit-default-z4-fov55\n");
    receipt.push_str(&format!(
        "viewports=core-{}x{},core-{}x{},half-block-{}x{},half-block-{}x{}\n",
        CORE_SMALL.0,
        CORE_SMALL.1,
        CORE_LARGE.0,
        CORE_LARGE.1,
        CELL_SMALL.0,
        CELL_SMALL.1,
        CELL_LARGE.0,
        CELL_LARGE.1
    ));
    receipt.push_str(&format!(
        "fixture=gaussian-cloud-100k seed={GAUSSIAN_SEED} primitives={GAUSSIAN_100K}\n"
    ));
    receipt.push_str(&format!(
        "fixture=gaussian-cloud-1m seed={GAUSSIAN_SEED} primitives={GAUSSIAN_1M}\n"
    ));
    receipt.push_str(&format!(
        "fixture=gaussian-cloud-5m seed={GAUSSIAN_SEED} primitives={GAUSSIAN_5M}\n"
    ));
    receipt.push_str(&format!(
        "fixture=soft-triangle-cloud-64k seed={SOFT_TRIANGLE_SEED} primitives={SOFT_TRIANGLES}\n"
    ));
    receipt.push_str(&format!(
        "fixture=triangle-mesh-1001 seed={MESH_SEED} vertices={mesh_vertices} triangles={mesh_triangles}\n"
    ));
    receipt.push_str("gpu_sort=stable-radix-parity-measured-in-iced-splat-gpu-tests\n");
    receipt.push_str("gpu_raster=offscreen-triangle-frames-in-gpu-receipt\n");
    receipt.push_str("lod_5m_frame_80x48=blocked-sample-timeout-5s\n");
    receipt.push_str("lod_5m_frame_400x120=blocked-sample-timeout-5s\n");
    receipt.push_str("webp_export=blocked-no-webp-encoder\n");
    receipt.push_str("sog_loader=blocked-no-webp-decoder\n");
    receipt.push_str("claim=single-local-observation-not-a-performance-budget\n");
    for measurement in &measurements {
        receipt.push_str(&measurement.line());
        receipt.push('\n');
    }
    print!("{receipt}");
    Ok(())
}

#[derive(Clone, Copy)]
struct Spec {
    id: &'static str,
    mode: &'static str,
    timed_call: &'static str,
    fixture: &'static str,
    primitives: usize,
    viewport: &'static str,
}

const fn spec(
    id: &'static str,
    mode: &'static str,
    timed_call: &'static str,
    fixture: &'static str,
    primitives: usize,
    viewport: &'static str,
) -> Spec {
    Spec {
        id,
        mode,
        timed_call,
        fixture,
        primitives,
        viewport,
    }
}

struct Measurement {
    spec: Spec,
    samples: usize,
    min_us: u64,
    median_us: u64,
    p95_us: u64,
    max_us: u64,
    semantic_hash: u64,
    coverage: String,
}

impl Measurement {
    fn line(&self) -> String {
        format!(
            "measurement={} mode={} timed_call={} fixture={} primitives={} viewport={} warmups={WARMUPS} samples={} min_us={} median_us={} p95_us={} max_us={} semantic_hash={:016x} coverage={}",
            self.spec.id,
            self.spec.mode,
            self.spec.timed_call,
            self.spec.fixture,
            self.spec.primitives,
            self.spec.viewport,
            self.samples,
            self.min_us,
            self.median_us,
            self.p95_us,
            self.max_us,
            self.semantic_hash,
            self.coverage
        )
    }
}

fn measure<T, W, D>(
    spec: Spec,
    samples: usize,
    mut workload: W,
    mut digest: D,
) -> Result<Measurement, String>
where
    W: FnMut() -> Result<T, String>,
    D: FnMut(&T) -> Result<(u64, String), String>,
{
    let mut expected = None;
    for _ in 0..WARMUPS {
        let value = workload()?;
        let (hash, _) = digest(&value)?;
        if expected.is_some_and(|expected| expected != hash) {
            return Err(format!(
                "semantic output changed during warm-up: {}",
                spec.id
            ));
        }
        expected = Some(hash);
    }
    let mut times = Vec::with_capacity(samples);
    let mut semantic_hash = 0;
    let mut coverage = String::new();
    for _ in 0..samples {
        let started = Instant::now();
        let value = workload()?;
        let elapsed = started.elapsed();
        if elapsed > SAMPLE_TIMEOUT {
            return Err(format!(
                "scenario timed out: {} took {} ms",
                spec.id,
                elapsed.as_millis()
            ));
        }
        let (hash, output) = digest(&value)?;
        if expected != Some(hash) {
            return Err(format!("semantic output changed while timing: {}", spec.id));
        }
        semantic_hash = hash;
        coverage = output;
        times.push(
            u64::try_from(elapsed.as_micros())
                .unwrap_or(u64::MAX)
                .max(1),
        );
    }
    if times.len() < 7 {
        return Err(format!(
            "scenario has {} samples; at least 7 are required",
            times.len()
        ));
    }
    times.sort_unstable();
    let median = times[times.len() / 2];
    let p95_index = (times.len() * 95).div_ceil(100).saturating_sub(1);
    Ok(Measurement {
        spec,
        samples: times.len(),
        min_us: times[0],
        median_us: median,
        p95_us: times[p95_index],
        max_us: times[times.len() - 1],
        semantic_hash,
        coverage,
    })
}

fn gaussian_count(scene: &SplatScene) -> Result<usize, String> {
    match scene.sets() {
        [PrimitiveSet::Gaussians(items)] => Ok(items.len()),
        _ => Err("fixture must contain exactly one Gaussian set".into()),
    }
}

fn soft_triangle_count(scene: &SplatScene) -> Result<usize, String> {
    match scene.sets() {
        [PrimitiveSet::SoftTriangles(items)] => Ok(items.len()),
        _ => Err("fixture must contain exactly one soft-triangle set".into()),
    }
}

fn mesh_counts(scene: &SplatScene) -> Result<(usize, usize), String> {
    match scene.sets() {
        [PrimitiveSet::Mesh(mesh)] => Ok((mesh.vertices.len(), mesh.faces.len())),
        _ => Err("fixture must contain exactly one opaque mesh set".into()),
    }
}

fn digest_order(sorted: &SortedScene) -> Result<(u64, String), String> {
    let order = sorted.order(0).ok_or("missing per-set order")?;
    match order {
        SortOrder::Radix(indices) => Ok((
            hash_u32s(indices),
            format!("front-to-back-indices-{}", indices.len()),
        )),
        SortOrder::Submission => {
            let mesh = "opaque-submission-no-sort";
            Ok((hash_bytes(mesh.as_bytes()), mesh.to_string()))
        }
    }
}

fn digest_image(image: &RgbaImage) -> Result<(u64, String), String> {
    let covered = image
        .as_raw()
        .chunks_exact(4)
        .filter(|pixel| pixel[3] > 0)
        .count();
    Ok((
        hash_bytes(image.as_raw()),
        format!("covered-pixels-{covered}"),
    ))
}

fn digest_lod(selection: &LodSelection) -> Result<(u64, String), String> {
    let indices = selection.indices(0).ok_or("missing lod order")?;
    let stats = selection.stats(0).ok_or("missing lod stats")?;
    Ok((
        hash_u32s(indices),
        format!(
            "submitted-{}-opacity-culled-{}-size-culled-{}-frustum-culled-{}-invalid-culled-{}-budget-dropped-{}",
            stats.submitted,
            stats.opacity_culled,
            stats.size_culled,
            stats.frustum_culled,
            stats.invalid_culled,
            stats.budget_dropped
        ),
    ))
}

fn hash_u32s(values: &[u32]) -> u64 {
    let mut hash = FNV_OFFSET;
    for value in values {
        hash = hash_bytes_with(hash, &value.to_le_bytes());
    }
    hash
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    hash_bytes_with(FNV_OFFSET, bytes)
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn hash_bytes_with(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}
