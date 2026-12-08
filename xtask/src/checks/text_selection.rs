//! Native cell-aware text selection boundary check.
//!
//! Replaces the retired text-selection shell rail. It requires the checked
//! cell-aware selection contract, rejects the ambiguous legacy API and host or
//! renderer mechanisms in the pure model, pins the grapheme dependency,
//! requires the documented evidence, and runs the package format, tests,
//! strict Clippy, and exact WASM compile. It then applies the reusable
//! host-effect and backend-neutral input boundaries natively.

use super::format::{NIGHTLY_RUSTFMT_BLOCKER, nightly_rustfmt};
use super::scan::{self, Finding, Source};
use super::{Prerequisite, blocked_requirement, preflight};
use crate::output::{CheckFailure, report, run_process, run_process_with_env};
use std::path::Path;

const PROFILE: &str = "text-selection";
const SOURCE: &str = "subwayrat/crates/rat-selection/src";
const DOC: &str = "docs/text-selection-cell-model.md";
const MANIFEST: &str = "subwayrat/crates/rat-selection/Cargo.toml";

const CONTRACT: &[&str] = &[
    "pub struct SelectionTextSnapshot",
    "pub struct SnapshotCellPoint",
    "pub struct LinearSelection",
    "pub struct RectangularSelection",
    "pub fn extract_linear",
    "pub fn extract_rectangular",
    "pub fn snap_unicode_run",
    "pub fn ratatui_screen_to_snapshot_point",
];

const REMOVED: &[&str] = &[
    "pub struct TextPos",
    "pub struct TextSelection",
    "pub fn visual_to_logical",
    "pub fn screen_to_text_pos",
    "pub fn col_range_for_row",
];

const PURE_FILES: &[&str] = &[
    "subwayrat/crates/rat-selection/src/coordinates.rs",
    "subwayrat/crates/rat-selection/src/snapshot.rs",
    "subwayrat/crates/rat-selection/src/selection.rs",
    "subwayrat/crates/rat-selection/src/token.rs",
];

const MODEL_SCAN: &str = r"ratatui::|crossterm::|web_sys::|dioxus::|std::(fs|process|env)::|Instant::now|SystemTime::now|wl-copy|OSC 52|copy_to_clipboard";
const HOST_SCAN: &str = r"std::(fs|process|env)::|web_sys::|wl-copy|OSC 52|stdout\(";

const DOC_MARKERS: &[&str] = &[
    "r[text-selection.cell-aware-model]",
    "Shitty revision `685a32b`",
    "unicode-segmentation 1.13.3",
    "Bidi layout",
    "ClipboardRequest",
];

/// Runs the native text-selection check.
pub(crate) fn run(root: &Path) -> u8 {
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::File(DOC),
        Prerequisite::File(MANIFEST),
        Prerequisite::Dir(SOURCE),
        Prerequisite::File("subwayrat/crates/rat-showcase/src/terminal/input.rs"),
        Prerequisite::File("docs/reusable-host-effects.md"),
        Prerequisite::File("docs/generated/host-portability/packages.tsv"),
        Prerequisite::File("docs/generated/host-portability/effects.tsv"),
        Prerequisite::File("docs/backend-neutral-input.md"),
        Prerequisite::File("docs/generated/backend-neutral-input/inventory.tsv"),
        Prerequisite::File("docs/generated/backend-neutral-input/inventory.md"),
        Prerequisite::File("tools/render-backend-neutral-input-inventory.sh"),
        Prerequisite::File("docs/renderer-target-policy.md"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "boundaries",
        "scan cell-aware text selection and host boundaries",
        &requirements,
    ) {
        return code;
    }
    let code = report(
        PROFILE,
        "boundaries",
        "scan cell-aware text selection and host boundaries",
        verify(root),
    );
    if code != 0 {
        return code;
    }
    let Some(rustfmt) = nightly_rustfmt() else {
        return blocked_requirement(
            PROFILE,
            "format",
            "cargo fmt --check -p rat-selection",
            NIGHTLY_RUSTFMT_BLOCKER,
            "nightly-capable rustfmt is required for meteorite/rustfmt.toml",
        );
    };
    let rustfmt = rustfmt.display().to_string();
    let format = run_process_with_env(
        PROFILE,
        "format",
        root,
        "cargo",
        &["fmt", "--check", "-p", "rat-selection"],
        &[("RUSTFMT", rustfmt.as_str())],
    );
    let code = report(
        PROFILE,
        "format",
        "cargo fmt --check -p rat-selection",
        format,
    );
    if code != 0 {
        return code;
    }
    let tests = run_process(
        PROFILE,
        "tests",
        root,
        "cargo",
        &["test", "--locked", "-p", "rat-selection"],
    );
    let code = report(
        PROFILE,
        "tests",
        "cargo test --locked -p rat-selection",
        tests,
    );
    if code != 0 {
        return code;
    }
    let clippy = run_process(
        PROFILE,
        "clippy",
        root,
        "cargo",
        &[
            "clippy",
            "--locked",
            "-p",
            "rat-selection",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );
    let code = report(
        PROFILE,
        "clippy",
        "cargo clippy --locked -p rat-selection --all-targets -- -D warnings",
        clippy,
    );
    if code != 0 {
        return code;
    }
    let wasm = run_process(
        PROFILE,
        "wasm",
        root,
        "cargo",
        &[
            "check",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "rat-selection",
        ],
    );
    let code = report(
        PROFILE,
        "wasm",
        "cargo check --locked --target wasm32-unknown-unknown -p rat-selection",
        wasm,
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "reusable-host-effects",
        "apply reusable host-effect boundaries",
        super::host_effects::validate(root),
    );
    if code != 0 {
        return code;
    }
    report(
        PROFILE,
        "backend-neutral-input",
        "apply backend-neutral input boundaries",
        super::backend_neutral::validate(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_contract(root)?;
    check_removed(root)?;
    check_model_edges(root)?;
    check_host_edges(root)?;
    check_dependency(root)?;
    check_documentation(root)
}

fn read_relative(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}

fn sources(root: &Path, paths: &[&str]) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(root, paths, &["rs"], false).map_err(CheckFailure::Failed)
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

fn check_contract(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[SOURCE])?;
    let text = sources
        .iter()
        .map(|source| source.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for required in CONTRACT {
        if !text.contains(required) {
            return Err(CheckFailure::Failed(format!(
                "missing cell-aware selection contract: {required}"
            )));
        }
    }
    Ok(())
}

fn check_removed(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[SOURCE])?;
    for removed in REMOVED {
        let findings = scan::literal_findings(&sources, removed);
        if !findings.is_empty() {
            return fail(
                &findings,
                &format!("ambiguous legacy selection API returned: {removed}"),
            );
        }
    }
    Ok(())
}

fn check_model_edges(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, PURE_FILES)?;
    let findings = scan::regex_findings(&sources, MODEL_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "renderer or host mechanism entered the pure selection model",
        );
    }
    Ok(())
}

fn check_host_edges(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[SOURCE])?;
    let findings = scan::regex_findings(&sources, HOST_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(&findings, "host effect entered rat-selection");
    }
    Ok(())
}

fn check_dependency(root: &Path) -> Result<(), CheckFailure> {
    let manifest = read_relative(root, MANIFEST)?;
    if !manifest.contains(r#"unicode-segmentation = "=1.13.3""#) {
        return Err(CheckFailure::Failed(
            "Unicode grapheme dependency is not exact".to_string(),
        ));
    }
    Ok(())
}

fn check_documentation(root: &Path) -> Result<(), CheckFailure> {
    let doc = read_relative(root, DOC)?;
    for marker in DOC_MARKERS {
        if !doc.contains(marker) {
            return Err(CheckFailure::Failed(format!(
                "text selection evidence is missing: {marker}"
            )));
        }
    }
    Ok(())
}
