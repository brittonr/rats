//! Measures the half-block splat path on a 1M-Gaussian fixture.
//!
//! Writes a `rats.splat-frame-time.v1` receipt. The fixture is generated in
//! memory, warm-ups are excluded, and every sample is a complete
//! `SplatFrame` render at the requested cell grid.
//!
//! Usage: `frame_time <output-path> [samples] [host-label]`.
//!
//! Run with `--release`: the budget is meaningless in a debug build.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use rat_splat::SplatFrame;
use splat_core::orbit::OrbitCamera;
use splat_core::{ChunkLayout, LodOptions, LodTarget, RenderOptions, fixture};

const DEFAULT_SAMPLES: usize = 3;
const WARMUPS: usize = 1;
const FIXTURE_SEED: u64 = 7;
const FIXTURE_COUNT: usize = 1_000_000;
const SMALL_CELLS: (u16, u16) = (80, 24);
const LARGE_CELLS: (u16, u16) = (200, 60);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "frame_time: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let output = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| "missing output path".to_string())?;
    let samples = match args.next() {
        Some(value) => value
            .to_str()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .ok_or_else(|| "samples must be a positive integer".to_string())?,
        None => DEFAULT_SAMPLES,
    };
    let host = match args.next() {
        Some(value) => value
            .into_string()
            .map_err(|_| "host label must be UTF-8".to_string())?,
        None => format!("{}-{}", env::consts::OS, env::consts::ARCH),
    };
    if args.next().is_some() {
        return Err("unexpected extra argument".to_string());
    }

    let scene = fixture::gaussian_cloud(FIXTURE_SEED, FIXTURE_COUNT);
    let orbit = OrbitCamera::default();
    let layout_start = Instant::now();
    let layout = ChunkLayout::build(&scene, 0.5).map_err(|error| error.to_string())?;
    let layout_ms = layout_start.elapsed().as_secs_f64() * 1000.0;
    let chunks = layout.set(0).map_or(0, |set| set.chunks());
    let mut receipt = String::new();
    receipt.push_str("schema=rats.splat-frame-time.v1\n");
    receipt.push_str("path=rat-splat.half-block\n");
    receipt.push_str(&format!("host={host}\n"));
    receipt.push_str(&format!(
        "profile={}\n",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    ));
    receipt.push_str(&format!(
        "fixture=gaussian-cloud-{FIXTURE_COUNT}\nfixture_seed={FIXTURE_SEED}\nprimitives={FIXTURE_COUNT}\n"
    ));
    receipt.push_str(&format!("warmups={WARMUPS}\nsamples={samples}\n"));
    receipt.push_str(&format!(
        "chunk_size=0.5\nchunk_layout_ms={layout_ms:.3}\nchunks={chunks}\n"
    ));

    for (label, target, (width, height)) in [
        ("small", LodTarget::Terminal, SMALL_CELLS),
        ("large", LodTarget::Web, LARGE_CELLS),
    ] {
        let pixels = (u32::from(width), u32::from(height) * 2);
        let full = measure(
            &scene,
            &orbit,
            width,
            height,
            &RenderOptions::default(),
            samples,
        )?;
        let options = RenderOptions {
            lod: Some(LodOptions::for_target(target)),
            ..RenderOptions::default()
        };
        let lod = measure(&scene, &orbit, width, height, &options, samples)?;
        let chunked = measure_chunked(
            &scene, &orbit, width, height, &options, &layout, samples,
        )?;
        receipt.push_str(&format!(
            "measurement={label},cells={width}x{height},pixels={}x{},mode=full,min_ms={:.3},median_ms={:.3},max_ms={:.3}\n",
            pixels.0,
            pixels.1,
            full.min_ms,
            full.median_ms,
            full.max_ms
        ));
        receipt.push_str(&format!(
            "measurement={label},cells={width}x{height},pixels={}x{},mode=lod-{},min_ms={:.3},median_ms={:.3},max_ms={:.3}\n",
            pixels.0,
            pixels.1,
            target_label(target),
            lod.min_ms,
            lod.median_ms,
            lod.max_ms
        ));
        receipt.push_str(&format!(
            "measurement={label},cells={width}x{height},pixels={}x{},mode=lod-{}-chunked,min_ms={:.3},median_ms={:.3},max_ms={:.3}\n",
            pixels.0,
            pixels.1,
            target_label(target),
            chunked.min_ms,
            chunked.median_ms,
            chunked.max_ms
        ));
    }
    if cfg!(debug_assertions) {
        receipt.push_str("warning=debug-profile-not-a-budget-claim\n");
    }
    receipt.push_str("evidence_grade=measured-release-frame-time\n");

    let pending = output.with_extension("pending");
    fs::write(&pending, receipt.as_bytes()).map_err(|error| error.to_string())?;
    fs::rename(&pending, &output).map_err(|error| error.to_string())?;
    Ok(())
}

const fn target_label(target: LodTarget) -> &'static str {
    match target {
        LodTarget::Terminal => "terminal",
        LodTarget::Web => "web",
        LodTarget::Desktop => "desktop",
    }
}

#[derive(Clone, Copy)]
struct Samples {
    min_ms: f64,
    median_ms: f64,
    max_ms: f64,
}

fn measure(
    scene: &splat_core::SplatScene,
    orbit: &OrbitCamera,
    width: u16,
    height: u16,
    options: &RenderOptions,
    samples: usize,
) -> Result<Samples, String> {
    for _ in 0..WARMUPS {
        SplatFrame::render_orbit_with_options(scene, orbit, width, height, options)
            .map_err(|error| error.to_string())?;
    }
    let mut times = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        SplatFrame::render_orbit_with_options(scene, orbit, width, height, options)
            .map_err(|error| error.to_string())?;
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    Ok(Samples {
        min_ms: times[0],
        median_ms: times[times.len() / 2],
        max_ms: times[times.len() - 1],
    })
}

fn measure_chunked(
    scene: &splat_core::SplatScene,
    orbit: &OrbitCamera,
    width: u16,
    height: u16,
    options: &RenderOptions,
    layout: &ChunkLayout,
    samples: usize,
) -> Result<Samples, String> {
    for _ in 0..WARMUPS {
        SplatFrame::render_orbit_with_chunks(scene, orbit, width, height, options, layout)
            .map_err(|error| error.to_string())?;
    }
    let mut times = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        SplatFrame::render_orbit_with_chunks(scene, orbit, width, height, options, layout)
            .map_err(|error| error.to_string())?;
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    Ok(Samples {
        min_ms: times[0],
        median_ms: times[times.len() / 2],
        max_ms: times[times.len() - 1],
    })
}
