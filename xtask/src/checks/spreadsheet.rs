//! Native typed spreadsheet address check.
//!
//! Replaces the retired spreadsheet address shell rail. It validates the checked
//! address inventories, requires the typed coordinate markers, rejects raw
//! public coordinates and geometry clamping, proves four compile-fail
//! fixtures, and compares the checked digest receipt.

use super::scan::{self, Finding, Source};
use super::table::Table;
use super::{Prerequisite, preflight};
use crate::output::{CheckFailure, report, run_process};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PROFILE: &str = "spreadsheet-addresses";
const CRATE: &str = "subwayrat/crates/rat-spreadsheet";
const COORDINATE: &str = "subwayrat/crates/rat-spreadsheet/src/spreadsheet/coordinate.rs";
const COORDINATE_TYPES: &str =
    "subwayrat/crates/rat-spreadsheet/src/spreadsheet/coordinate/types.rs";
const COMMANDS: &str = "subwayrat/crates/rat-spreadsheet/src/render/chrome/commands.rs";
const RENDER_MODEL: &str = "subwayrat/crates/rat-spreadsheet/src/render/model.rs";
const NAV: &str = "subwayrat/crates/rat-spreadsheet/src/nav.rs";
const INVENTORY: &str = "docs/generated/spreadsheet-addresses/inventory.tsv";
const COMPATIBILITY: &str = "docs/generated/spreadsheet-addresses/compatibility.tsv";
const RECEIPT: &str = "docs/generated/spreadsheet-addresses/receipt.txt";

const INVENTORY_HEADER: &str = "area\tbefore\tafter\tclassification\tconversion_or_bound";
const COMPATIBILITY_HEADER: &str = "surface\tbefore\treplacement\tbehavior";
const INVENTORY_CLASSIFICATIONS: &[&str] = &[
    "logical-address",
    "logical-range",
    "logical-index-count",
    "logical-sum-target",
    "compatibility-ingestion",
    "terminal-geometry",
    "local-iteration",
    "storage-representation",
];

const COORDINATE_MARKERS: &[&str] = &[
    "coordinate_type!(RowIndex)",
    "coordinate_type!(ColumnIndex)",
    "coordinate_type!(RowCount)",
    "coordinate_type!(ColumnCount)",
    "pub struct CellAddr",
    "pub struct CellRange",
    "pub enum A1ParseError",
];
const HEADER_MARKERS: &[&str] = &[
    "pub enum HeaderTarget",
    "Row(crate::RowIndex)",
    "Column(crate::ColumnIndex)",
];

const RAW_FIELD_PATTERN: &str = r"pub (col|row): (usize|u64)|pub (index|col|row): u64|HashMap<u64, ValidatorCallback>|pub kind: super::HeaderAffordanceKind";
const CLAMP_PATTERN: &str =
    r"(min|clamp)\(u64::from\(u16::MAX\)\)|value\.min\(u64::from\(u16::MAX\)\)";

/// One compile-fail fixture: name, expected diagnostic, and source.
const FIXTURES: &[(&str, &str, &str)] = &[
    (
        "axis-swap",
        "expected `ColumnIndex`, found `RowIndex`",
        "use rat_spreadsheet::{CellAddr, ColumnIndex, RowIndex};\nfn main() {\n    let row = RowIndex::try_from(1_u64).unwrap();\n    let column = ColumnIndex::try_from(2_u64).unwrap();\n    let _ = CellAddr::new(row, column);\n}\n",
    ),
    (
        "count-swap",
        "expected `ColumnCount`, found `RowCount`",
        "use rat_spreadsheet::{ColumnCount, Grid, RowCount};\nfn main() {\n    let rows = RowCount::try_from(2_u64).unwrap();\n    let columns = ColumnCount::try_from(3_u64).unwrap();\n    let _ = Grid::new(rows, columns);\n}\n",
    ),
    (
        "metadata-axis",
        "expected `ColumnIndex`, found `RowIndex`",
        "use rat_spreadsheet::{ColumnCount, RowCount, RowIndex, SpreadsheetState};\nfn main() {\n    let mut state = SpreadsheetState::new(\n        ColumnCount::try_from(2_u64).unwrap(),\n        RowCount::try_from(2_u64).unwrap(),\n    );\n    state.set_col_width(RowIndex::try_from(0_u64).unwrap(), 8);\n}\n",
    ),
    (
        "header-axis",
        "expected `ColumnIndex`, found `RowIndex`",
        "use rat_spreadsheet::{ColumnIndex, RowIndex};\nuse rat_spreadsheet::render::HeaderTarget;\nfn main() {\n    let _: HeaderTarget = HeaderTarget::Column(RowIndex::try_from(0_u64).unwrap());\n}\n",
    ),
];

/// Runs the native spreadsheet address check.
pub(crate) fn run(root: &Path) -> u8 {
    let format_command = "cargo fmt --check -p rat-spreadsheet -p rat-showcase";
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File(INVENTORY),
        Prerequisite::File(COMPATIBILITY),
        Prerequisite::File(RECEIPT),
        Prerequisite::File(COORDINATE),
        Prerequisite::File(COMMANDS),
    ];
    if let Err(code) = preflight(root, PROFILE, "format", format_command, &requirements) {
        return code;
    }
    let code = report(
        PROFILE,
        "format",
        format_command,
        run_process(
            PROFILE,
            "format",
            root,
            "cargo",
            &[
                "fmt",
                "--check",
                "-p",
                "rat-spreadsheet",
                "-p",
                "rat-showcase",
            ],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "tests",
        "cargo test -p rat-spreadsheet --all-features",
        run_process(
            PROFILE,
            "tests",
            root,
            "cargo",
            &["test", "-p", "rat-spreadsheet", "--all-features"],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "clippy",
        "cargo clippy -p rat-spreadsheet --all-features --all-targets --no-deps -- -D warnings",
        run_process(
            PROFILE,
            "clippy",
            root,
            "cargo",
            &[
                "clippy",
                "-p",
                "rat-spreadsheet",
                "--all-features",
                "--all-targets",
                "--no-deps",
                "--",
                "-D",
                "warnings",
            ],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "showcase",
        "cargo check -p rat-showcase",
        run_process(
            PROFILE,
            "showcase",
            root,
            "cargo",
            &["check", "-p", "rat-showcase"],
        ),
    );
    if code != 0 {
        return code;
    }
    report(
        PROFILE,
        "evidence",
        "scan typed spreadsheet addresses and regenerate the checked receipt",
        verify(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_inventory(root)?;
    check_compatibility(root)?;
    check_markers(root)?;
    check_forbidden(root)?;
    check_compile_fail(root)?;
    check_receipt(root)
}

fn check_inventory(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, INVENTORY).map_err(CheckFailure::Failed)?;
    let header = table
        .rows
        .first()
        .map(|row| row.join("\t"))
        .unwrap_or_default();
    if header != INVENTORY_HEADER {
        return Err(CheckFailure::Failed(format!(
            "{INVENTORY}: header drift: {header}"
        )));
    }
    table.require_width(5).map_err(CheckFailure::Failed)?;
    table
        .require_non_empty(&[0, 1, 2, 3, 4])
        .map_err(CheckFailure::Failed)?;
    let seen = table
        .data()
        .filter_map(|(_, row)| row.get(3))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let missing = INVENTORY_CLASSIFICATIONS
        .iter()
        .filter(|classification| !seen.contains(**classification))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(CheckFailure::Failed(format!(
            "{INVENTORY}: missing address classifications: {}",
            missing.join(", ")
        )));
    }
    Ok(())
}

fn check_compatibility(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, COMPATIBILITY).map_err(CheckFailure::Failed)?;
    let header = table
        .rows
        .first()
        .map(|row| row.join("\t"))
        .unwrap_or_default();
    if header != COMPATIBILITY_HEADER {
        return Err(CheckFailure::Failed(format!(
            "{COMPATIBILITY}: header drift: {header}"
        )));
    }
    table.require_width(4).map_err(CheckFailure::Failed)?;
    table
        .require_non_empty(&[0, 1, 2, 3])
        .map_err(CheckFailure::Failed)?;
    table
        .require_total_lines(12)
        .map_err(CheckFailure::Failed)?;
    Ok(())
}

fn check_markers(root: &Path) -> Result<(), CheckFailure> {
    let coordinate = read(root, COORDINATE)?;
    let types = read(root, COORDINATE_TYPES)?;
    let commands = read(root, COMMANDS)?;
    for marker in COORDINATE_MARKERS {
        if !coordinate.contains(marker) && !types.contains(marker) {
            return Err(CheckFailure::Failed(format!(
                "missing typed address marker: {marker}"
            )));
        }
    }
    for marker in HEADER_MARKERS {
        if !commands.contains(marker) {
            return Err(CheckFailure::Failed(format!(
                "missing typed header target marker: {marker}"
            )));
        }
    }
    Ok(())
}

fn check_forbidden(root: &Path) -> Result<(), CheckFailure> {
    let raw = forbidden_sources(root)?;
    let findings = scan::regex_findings(&raw, RAW_FIELD_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "raw public spreadsheet coordinate or split header target re-entered a typed boundary",
        );
    }
    let clamp = forbidden_sources(root)?;
    let findings = scan::regex_findings(&clamp, CLAMP_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "logical coordinate ingestion silently clamps to renderer geometry",
        );
    }
    Ok(())
}

fn forbidden_sources(root: &Path) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(
        root,
        &[COORDINATE, COORDINATE_TYPES, RENDER_MODEL, COMMANDS, NAV],
        &["rs"],
        false,
    )
    .map_err(CheckFailure::Failed)
}

fn fail(findings: &[Finding], message: &str) -> Result<(), CheckFailure> {
    for finding in findings {
        eprintln!(
            "{PROFILE}: {}:{}: {}",
            finding.path, finding.line, finding.token
        );
    }
    Err(CheckFailure::Failed(message.to_string()))
}

fn check_compile_fail(root: &Path) -> Result<(), CheckFailure> {
    let fixture_root = root.join("target/spreadsheet-addresses/compile-fail");
    std::fs::create_dir_all(fixture_root.join("src")).map_err(|error| {
        CheckFailure::Failed(format!("cannot create compile-fail fixtures: {error}"))
    })?;
    let manifest = format!(
        "[package]\nname = \"spreadsheet-address-compile-fail\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\nrat-spreadsheet = {{ path = \"{}\" }}\n\n[workspace]\n",
        root.join(CRATE).display()
    );
    std::fs::write(fixture_root.join("Cargo.toml"), manifest)
        .map_err(|error| CheckFailure::Failed(format!("cannot write fixture manifest: {error}")))?;
    let fixture_target = fixture_root.join("target");
    for (name, expected, source) in FIXTURES {
        std::fs::write(fixture_root.join("src/main.rs"), source).map_err(|error| {
            CheckFailure::Failed(format!("cannot write {name} fixture: {error}"))
        })?;
        let output = Command::new("cargo")
            .args(["check", "--quiet"])
            .current_dir(&fixture_root)
            .env("CARGO_TARGET_DIR", &fixture_target)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| CheckFailure::Failed(format!("cannot run {name} fixture: {error}")))?;
        if output.status.success() {
            return Err(CheckFailure::Failed(format!(
                "compile-fail fixture unexpectedly compiled: {name}"
            )));
        }
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if !log.contains(expected) {
            return Err(CheckFailure::Failed(format!(
                "compile-fail fixture produced the wrong diagnostic: {name}"
            )));
        }
    }
    Ok(())
}

fn check_receipt(root: &Path) -> Result<(), CheckFailure> {
    let inventory = scan::sha256_hex(root, INVENTORY).map_err(CheckFailure::Failed)?;
    let compatibility = scan::sha256_hex(root, COMPATIBILITY).map_err(CheckFailure::Failed)?;
    let coordinate = concatenated_digest(root, &[COORDINATE, COORDINATE_TYPES])?;
    let expected = format!(
        "profile=spreadsheet-addresses\ninventory_sha256={inventory}\ncompatibility_sha256={compatibility}\ncoordinate_source_sha256={coordinate}\ncompile_fail_fixtures={}\n",
        FIXTURES.len()
    );
    let actual = read(root, RECEIPT)?;
    if actual != expected {
        return Err(CheckFailure::Failed(format!(
            "spreadsheet address receipt is stale ({RECEIPT})"
        )));
    }
    Ok(())
}

fn concatenated_digest(root: &Path, files: &[&str]) -> Result<String, CheckFailure> {
    let mut bytes = Vec::new();
    for file in files {
        bytes.extend(
            std::fs::read(root.join(file))
                .map_err(|error| CheckFailure::Failed(format!("cannot read {file}: {error}")))?,
        );
    }
    let directory = root.join("target/spreadsheet-addresses");
    std::fs::create_dir_all(&directory).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", directory.display()))
    })?;
    let path: PathBuf = directory.join("coordinate-source.rs");
    std::fs::write(&path, &bytes).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", path.display()))
    })?;
    digest_file(&path)
}

fn digest_file(path: &Path) -> Result<String, CheckFailure> {
    let output = Command::new("sha256sum")
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run sha256sum: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(format!(
            "sha256sum failed for {}",
            path.display()
        )));
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| CheckFailure::Failed("sha256sum produced no digest".to_string()))
}

fn read(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}
