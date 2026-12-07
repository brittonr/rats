#![cfg(feature = "compiler")]

//! Structural check of the checked compile/raster timing receipt.
//!
//! The receipt is one local observation, not a performance budget. This test
//! verifies that both bounded fixtures are recorded at 80x24 with positive
//! times, bounded raster dimensions, and deterministic content hashes. It does
//! not compare elapsed times across runs or machines.

use std::collections::BTreeMap;

const RECEIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../docs/generated/typst/timing-receipt.txt"
));
const SCHEMA: &str = "rats.typst-timing.v1";
const HASH_HEX_LEN: usize = 64;
const MAX_RASTER_WIDTH: u32 = 4_096;
const MAX_RASTER_HEIGHT: u32 = 4_096;
const MAX_RASTER_PIXELS: u64 = 16_777_216;

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|token| token.strip_prefix(key)?.strip_prefix('='))
}

fn fixture_rows() -> Vec<BTreeMap<&'static str, &'static str>> {
    RECEIPT
        .lines()
        .filter(|line| line.starts_with("fixture="))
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
fn timing_receipt_records_both_fixtures_at_80x24() {
    assert!(RECEIPT.starts_with(&format!("schema={SCHEMA}\n")));
    assert!(RECEIPT.contains("viewport=80x24\n"));
    assert!(RECEIPT.contains("claim=single-local-observation-not-a-performance-budget\n"));
    assert!(
        !RECEIPT.contains("/home/") && !RECEIPT.contains("/tmp/"),
        "the receipt must not retain private or volatile paths"
    );

    let rows = fixture_rows();
    assert_eq!(rows.len(), 2, "expected the small and large fixtures");
    assert_eq!(rows[0].get("fixture"), Some(&"small"));
    assert_eq!(rows[1].get("fixture"), Some(&"large"));
    assert_eq!(parse_number(&rows[0], "pages"), 1);
    assert!(parse_number(&rows[1], "pages") >= 2);

    for row in &rows {
        assert!(parse_number(row, "compile_us") > 0);
        assert!(parse_number(row, "raster_us") > 0);
        let raster = row.get("raster").expect("raster dimensions");
        let (width, height) = raster.split_once('x').expect("WxH raster");
        let width: u32 = width.parse().expect("numeric raster width");
        let height: u32 = height.parse().expect("numeric raster height");
        assert!(width > 0 && height > 0);
        assert!(width <= MAX_RASTER_WIDTH && height <= MAX_RASTER_HEIGHT);
        assert!(u64::from(width) * u64::from(height) <= MAX_RASTER_PIXELS);

        let hash = row.get("content_hash").expect("content hash");
        assert_eq!(hash.len(), HASH_HEX_LEN);
        assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    let profile = RECEIPT
        .lines()
        .find_map(|line| line.strip_prefix("profile="))
        .expect("profile line");
    assert!(matches!(profile, "debug" | "release"));
}

#[test]
fn receipt_lines_have_no_duplicate_keys_except_records() {
    for line in RECEIPT.lines() {
        if line.starts_with("fixture=") {
            let mut seen = std::collections::BTreeSet::new();
            for token in line.split_whitespace() {
                let key = token.split_once('=').map(|(key, _)| key).unwrap_or(token);
                assert!(seen.insert(key), "duplicate field {key} in {line:?}");
            }
        } else {
            assert_eq!(
                line.matches('=').count(),
                1,
                "every header line has one key/value pair: {line:?}"
            );
        }
    }
}

#[test]
fn field_parser_reads_fixture_tokens() {
    let line = "fixture=small pages=1 compile_us=7 raster_us=9 raster=10x11 content_hash=abc";
    assert_eq!(field(line, "fixture"), Some("small"));
    assert_eq!(field(line, "pages"), Some("1"));
    assert_eq!(field(line, "missing"), None);
}
