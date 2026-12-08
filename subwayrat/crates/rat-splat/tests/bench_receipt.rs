//! Structural check of the checked splat benchmark receipt.
//!
//! The receipt is one local release-profile observation, not a performance
//! budget. This test verifies the measured scenario roster, sample protocol,
//! semantic hashes, and the blocked backend decisions. It does not compare
//! elapsed times across runs or machines.

use std::collections::{BTreeMap, BTreeSet};

const RECEIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../docs/generated/splat/benchmark-receipt.txt"
));
const SCHEMA: &str = "rats.splat-bench.v1";
const WARMUPS: &str = "2";
const SAMPLES: &str = "9";
const HASH_HEX_LEN: usize = 16;

const MEASUREMENTS: &[(&str, &str, &str, &str)] = &[
    ("sort-gaussians-100k", "100000", "none", "sort-only"),
    (
        "raster-gaussians-100k-80x48",
        "100000",
        "core-80x48",
        "render-sort-and-raster",
    ),
    (
        "raster-gaussians-100k-400x120",
        "100000",
        "core-400x120",
        "render-sort-and-raster",
    ),
    ("sort-gaussians-1m", "1000000", "none", "sort-only"),
    (
        "raster-gaussians-1m-80x48",
        "1000000",
        "core-80x48",
        "render-sort-and-raster",
    ),
    (
        "raster-gaussians-1m-400x120",
        "1000000",
        "core-400x120",
        "render-sort-and-raster",
    ),
    ("sort-soft-triangles-64k", "65536", "none", "sort-only"),
    (
        "raster-soft-triangles-64k-80x48",
        "65536",
        "core-80x48",
        "render-sort-and-raster",
    ),
    (
        "raster-soft-triangles-64k-400x120",
        "65536",
        "core-400x120",
        "render-sort-and-raster",
    ),
    (
        "frame-soft-triangles-64k-80x24",
        "65536",
        "half-block-80x24",
        "half-block-render",
    ),
    (
        "order-opaque-mesh-2m",
        "2000000",
        "none",
        "order-only-submission",
    ),
    (
        "raster-opaque-mesh-2m-80x48",
        "2000000",
        "core-80x48",
        "render-opaque-no-sort",
    ),
    (
        "raster-opaque-mesh-2m-400x120",
        "2000000",
        "core-400x120",
        "render-opaque-no-sort",
    ),
    (
        "frame-gaussians-1m-80x24",
        "1000000",
        "half-block-80x24",
        "half-block-render",
    ),
    (
        "frame-gaussians-1m-200x60",
        "1000000",
        "half-block-200x60",
        "half-block-render",
    ),
    ("sort-gaussians-5m", "5000000", "none", "sort-only"),
    (
        "lod-gaussians-5m-400x120",
        "5000000",
        "core-400x120",
        "lod-cull-and-order",
    ),
];

fn measurement_rows() -> Vec<BTreeMap<&'static str, &'static str>> {
    RECEIPT
        .lines()
        .filter(|line| line.starts_with("measurement="))
        .map(|line| {
            line.split_whitespace()
                .filter_map(|token| token.split_once('='))
                .collect()
        })
        .collect()
}

fn parse_number(row: &BTreeMap<&str, &str>, key: &str) -> u64 {
    row.get(key)
        .unwrap_or_else(|| panic!("missing {key} in {row:?}"))
        .parse()
        .unwrap_or_else(|_| panic!("{key} is not an integer in {row:?}"))
}

#[test]
fn receipt_records_every_required_cpu_measurement() {
    assert!(RECEIPT.starts_with(&format!("schema={SCHEMA}\n")));
    for line in [
        "profile=release",
        "backend=cpu",
        "warmups=2",
        "samples=9",
        "sample_timeout_ms=5000",
        "camera=orbit-default-z4-fov55",
        "viewports=core-80x48,core-400x120,half-block-80x24,half-block-200x60",
        "fixture=gaussian-cloud-100k seed=7 primitives=100000",
        "fixture=gaussian-cloud-1m seed=7 primitives=1000000",
        "fixture=gaussian-cloud-5m seed=7 primitives=5000000",
        "fixture=soft-triangle-cloud-64k seed=11 primitives=65536",
        "fixture=triangle-mesh-1001 seed=3 vertices=1002001 triangles=2000000",
        "gpu_sort=stable-radix-parity-measured-in-iced-splat-gpu-tests",
        "gpu_raster=offscreen-triangle-frames-in-gpu-receipt",
        "lod_5m_frame_80x48=blocked-sample-timeout-5s",
        "lod_5m_frame_400x120=blocked-sample-timeout-5s",
        "webp_export=blocked-no-webp-encoder",
        "sog_loader=blocked-no-webp-decoder",
        "claim=single-local-observation-not-a-performance-budget",
    ] {
        assert!(RECEIPT.contains(&format!("{line}\n")), "missing: {line}");
    }
    assert!(
        !RECEIPT.contains("/home/") && !RECEIPT.contains("/tmp/"),
        "the receipt must not retain private or volatile paths"
    );

    let rows = measurement_rows();
    assert_eq!(rows.len(), MEASUREMENTS.len());
    let ids: BTreeSet<&str> = rows
        .iter()
        .map(|row| *row.get("measurement").expect("measurement id"))
        .collect();
    assert_eq!(ids.len(), rows.len(), "measurement ids must be unique");

    for (id, primitives, viewport, mode) in MEASUREMENTS {
        let row = rows
            .iter()
            .find(|row| row.get("measurement") == Some(id))
            .unwrap_or_else(|| panic!("missing measurement {id}"));
        assert_eq!(row.get("mode"), Some(mode));
        assert_eq!(row.get("primitives"), Some(primitives));
        assert_eq!(row.get("viewport"), Some(viewport));
        assert_eq!(row.get("warmups"), Some(&WARMUPS));
        assert_eq!(row.get("samples"), Some(&SAMPLES));

        let min = parse_number(row, "min_us");
        let median = parse_number(row, "median_us");
        let p95 = parse_number(row, "p95_us");
        let max = parse_number(row, "max_us");
        assert!(min > 0, "{id} min_us must be positive");
        assert!(min <= median && median <= p95 && p95 <= max);

        let hash = row
            .get("semantic_hash")
            .unwrap_or_else(|| panic!("missing semantic hash in {id}"));
        assert_eq!(hash.len(), HASH_HEX_LEN, "{id} hash length");
        assert!(
            hash.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{id} hash is not hexadecimal"
        );
        assert!(
            row.get("coverage").is_some_and(|value| !value.is_empty()),
            "{id} coverage summary is missing"
        );
    }
}

#[test]
fn receipt_rejects_volatile_fields_and_duplicate_tokens() {
    for forbidden in ["timestamp", "elapsed", "hostname", "rustc"] {
        assert!(
            !RECEIPT.contains(forbidden),
            "volatile field {forbidden} must stay out of the receipt"
        );
    }
    for line in RECEIPT.lines() {
        let mut seen = BTreeSet::new();
        for token in line.split_whitespace() {
            let key = token.split_once('=').map(|(key, _)| key).unwrap_or(token);
            assert!(seen.insert(key), "duplicate field {key} in {line:?}");
        }
    }
}
