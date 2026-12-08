//! Structural check of the checked iced GPU triangle receipt.
//!
//! The receipt is one local release observation on the RADV device, not a
//! performance budget. This test verifies the measured roster, sample
//! protocol, identity lines, parity tolerances and non-claims. It does not
//! compare elapsed times across runs or machines.

use std::collections::{BTreeMap, BTreeSet};

const RECEIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../docs/generated/splat/gpu-receipt.txt"
));
const SCHEMA: &str = "rats.splat-gpu-receipt.v1";
const WARMUPS: &str = "2";
const SAMPLES: &str = "9";
const HASH_HEX_LEN: usize = 16;

const MEASUREMENTS: &[(&str, &str, &str)] = &[
    (
        "frame-opaque-mesh-2m-80x48",
        "triangle-mesh-1001",
        "2000000",
    ),
    (
        "frame-soft-triangles-64k-80x48",
        "soft-triangle-cloud-64k",
        "65536",
    ),
    (
        "frame-opaque-mesh-2m-400x120",
        "triangle-mesh-1001",
        "2000000",
    ),
    (
        "frame-soft-triangles-64k-400x120",
        "soft-triangle-cloud-64k",
        "65536",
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

fn field<'a>(row: &'a BTreeMap<&'a str, &'a str>, key: &str) -> &'a str {
    row.get(key)
        .unwrap_or_else(|| panic!("missing {key} in {row:?}"))
}

fn number(row: &BTreeMap<&str, &str>, key: &str) -> u64 {
    field(row, key)
        .parse()
        .unwrap_or_else(|_| panic!("{key} is not an integer in {row:?}"))
}

#[test]
fn receipt_records_the_measured_pipeline_roster() {
    assert!(RECEIPT.starts_with(&format!("schema={SCHEMA}\n")));
    for line in [
        "target=x86_64-linux",
        "profile=release",
        "warmups=2",
        "samples=9",
        "camera=orbit-default-z4-fov55",
        "viewport=core-80x48,core-400x120",
        "fixture=triangle-mesh-1001 seed=3 vertices=1002001 triangles=2000000",
        "fixture=soft-triangle-cloud-64k seed=11 primitives=65536",
        "scene_pack=excluded-from-frame-timing",
        "frame_path=clear+prepare-noop+draw+submit+poll+readback",
        "nonclaim=offscreen-target-not-a-window-swapchain",
        "nonclaim=one-local-adapter-identity",
        "nonclaim=no-webgl-or-browser-frame",
        "claim=single-local-observation-not-a-performance-budget",
    ] {
        assert!(RECEIPT.contains(&format!("{line}\n")), "missing: {line}");
    }
    assert!(
        RECEIPT
            .lines()
            .any(|line| line.starts_with("adapter=") && line.len() > "adapter=".len()),
        "the receipt must name the observing adapter"
    );
    assert!(RECEIPT.contains("adapter_backend=Vulkan\n"));
    assert!(RECEIPT.contains("adapter_driver=radv\n"));
    assert!(RECEIPT.contains("parity_soft_window=fixture=soft-triangle-cloud-24"));
    assert!(RECEIPT.contains("mae=0.01/255 tolerance=32/255 viewport=64x64"));
    assert!(!RECEIPT.contains("/home/") && !RECEIPT.contains("/tmp/"));
    assert!(!RECEIPT.contains("hostname") && !RECEIPT.contains("timestamp"));

    let rows = measurement_rows();
    assert_eq!(rows.len(), MEASUREMENTS.len());
    let ids: BTreeSet<&str> = rows.iter().map(|row| field(row, "measurement")).collect();
    assert_eq!(ids.len(), rows.len(), "measurement ids must be unique");
    for (id, fixture, primitives) in MEASUREMENTS {
        let row = rows
            .iter()
            .find(|row| field(row, "measurement") == *id)
            .unwrap_or_else(|| panic!("missing measurement {id}"));
        assert_eq!(field(row, "mode"), "gpu-offscreen-frame");
        assert_eq!(field(row, "fixture"), *fixture);
        assert_eq!(field(row, "primitives"), *primitives);
        assert_eq!(field(row, "warmups"), WARMUPS);
        assert_eq!(field(row, "samples"), SAMPLES);
        let min = number(row, "min_us");
        let median = number(row, "median_us");
        let p95 = number(row, "p95_us");
        let max = number(row, "max_us");
        assert!(min > 0, "{id} min_us must be positive");
        assert!(min <= median && median <= p95 && p95 <= max);
        let hash = field(row, "semantic_hash");
        assert_eq!(hash.len(), HASH_HEX_LEN, "{id} hash length");
        assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(!field(row, "coverage").is_empty());
    }
}

#[test]
fn receipt_claims_only_the_stated_parity_tolerances() {
    let parity = RECEIPT
        .lines()
        .find(|line| line.starts_with("parity="))
        .expect("parity line");
    assert!(
        parity.contains("mesh_mae="),
        "mesh parity missing: {parity}"
    );
    assert!(
        parity.contains("tolerance=20/255"),
        "mesh tolerance changed: {parity}"
    );
    assert!(
        parity.contains("soft_mae="),
        "soft parity missing: {parity}"
    );
    assert!(
        parity.contains("tolerance=32/255"),
        "soft tolerance changed: {parity}"
    );
    let window = RECEIPT
        .lines()
        .find(|line| line.starts_with("parity_soft_window="))
        .expect("soft-window parity line");
    assert!(window.contains("fixture=soft-triangle-cloud-24"));
    assert!(
        window.contains("mae=0.01/255"),
        "the 24-triangle window parity changed: {window}"
    );
    assert!(window.contains("viewport=64x64"));
    assert!(
        !RECEIPT.contains("windowed") && !RECEIPT.contains("swapchain-verified"),
        "the offscreen receipt must not claim a windowed frame"
    );
}
