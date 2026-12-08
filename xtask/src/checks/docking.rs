//! Native docking identity and persistence check.
//!
//! Replaces the retired docking identity shell rail. It applies the same
//! line-oriented rules to the Ratcore docking domain and the Meteorite docking
//! migration, requires the explicit v1 conversion markers, and compares the
//! checked typed-identity evidence with a fresh example run.

use super::format::{NIGHTLY_RUSTFMT_BLOCKER, nightly_rustfmt};
use super::scan::{self, Finding, Source};
use super::{Prerequisite, blocked_requirement, preflight};
use crate::output::{CheckFailure, report, run_process, run_process_with_env};
use std::path::Path;

const PROFILE: &str = "docking-identities";
const RATCORE: &[&str] = &["ratcore/src/arrange", "ratcore/src/docking"];
const METEORITE: &str = "meteorite/crates/met-docking/src";
const EVIDENCE: &str = "docs/generated/docking/typed-identities.txt";

const FRAMEWORK_PATTERN: &str =
    r"dioxus::|ratatui::|crossterm::|iced::|winit::|web_sys::|serde::|uuid::";
const IDENTITY_ALIAS_PATTERN: &str = r"pub[[:space:]]+(type[[:space:]]+(PanelId|DockNodeId)[[:space:]]*=[[:space:]]*String|struct[[:space:]]+NodeId[[:space:]]*\()";
const RAW_FIELD_PATTERN: &str = r"(panel_id|zone_id|target_zone_id|source_zone_id|split_id|insert_index|from_index|to_index)[[:space:]]*:[[:space:]]*(String|usize|u32|Option<usize>|Option<u32>)";
const RATIO_PATTERN: &str = r"(pub struct ResizeRatio|ratio[[:space:]]*:[[:space:]]*f32|new_ratio[[:space:]]*:[[:space:]]*f32)";

const FLEXIBLE_WIRE: &str = "meteorite/crates/met-docking/src/flexible_layout/wire.rs";
const LEGACY_WIRE: &str = "meteorite/crates/met-docking/src/wire_v1.rs";
const FLEXIBLE_WIRE_MARKERS: &[&str] = &[
    "LayoutTreeV1Dto",
    "checked_unique_node_id",
    "checked_unique_panel_id",
];
const LEGACY_WIRE_MODULES: &[&str] = &[
    "panel_id",
    "legacy_zone_map",
    "floating_panel_map",
    "panel_config_map",
];

/// Runs the native docking identity check.
pub(crate) fn run(root: &Path) -> u8 {
    let format_command = "cargo fmt --check -p ratcore -p met-docking";
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::Command("cmp"),
        Prerequisite::File("meteorite/crates/met-docking/Cargo.toml"),
        Prerequisite::File(EVIDENCE),
        Prerequisite::File(FLEXIBLE_WIRE),
        Prerequisite::File(LEGACY_WIRE),
    ];
    if let Err(code) = preflight(root, PROFILE, "format", format_command, &requirements) {
        return code;
    }
    let Some(rustfmt) = nightly_rustfmt() else {
        return blocked_requirement(
            PROFILE,
            "format",
            format_command,
            NIGHTLY_RUSTFMT_BLOCKER,
            "nightly-capable rustfmt is required for meteorite/rustfmt.toml",
        );
    };
    let rustfmt = rustfmt.display().to_string();
    let code = report(
        PROFILE,
        "format",
        format_command,
        run_process_with_env(
            PROFILE,
            "format",
            root,
            "cargo",
            &["fmt", "--check", "-p", "ratcore", "-p", "met-docking"],
            &[("RUSTFMT", rustfmt.as_str())],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "ratcore-tests",
        "cargo test -p ratcore arrange_core::tests",
        run_process(
            PROFILE,
            "ratcore-tests",
            root,
            "cargo",
            &["test", "-p", "ratcore", "arrange_core::tests"],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "meteorite-tests",
        "cargo test -p met-docking",
        run_process(
            PROFILE,
            "meteorite-tests",
            root,
            "cargo",
            &["test", "-p", "met-docking"],
        ),
    );
    if code != 0 {
        return code;
    }
    report(
        PROFILE,
        "boundaries",
        "scan docking identities and flexible-layout conversions",
        verify(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_forbidden_dependencies(root)?;
    check_identity_aliases(root)?;
    check_raw_fields(root)?;
    check_ratios(root)?;
    check_wire_markers(root)?;
    compare_evidence(root)
}

fn sources(root: &Path, paths: &[&str], exclude_tests: bool) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(root, paths, &["rs"], exclude_tests).map_err(|error| CheckFailure::Failed(error))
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

fn check_forbidden_dependencies(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, RATCORE, true)?;
    let findings =
        scan::regex_findings(&sources, FRAMEWORK_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "framework, renderer, persistence, or ID-generation dependency entered Ratcore docking",
        );
    }
    Ok(())
}

fn check_identity_aliases(root: &Path) -> Result<(), CheckFailure> {
    let mut sources = sources(root, RATCORE, false)?;
    sources.extend(sources_for(root, &[METEORITE])?);
    let findings =
        scan::regex_findings(&sources, IDENTITY_ALIAS_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "string alias or tuple-string docking identity re-entered the domain",
        );
    }
    Ok(())
}

fn check_raw_fields(root: &Path) -> Result<(), CheckFailure> {
    let mut sources = sources(root, RATCORE, true)?;
    sources.extend(sources_for(
        root,
        &[
            "meteorite/crates/met-docking/src/layout.rs",
            "meteorite/crates/met-docking/src/zones.rs",
            "meteorite/crates/met-docking/src/panels.rs",
            "meteorite/crates/met-docking/src/drag_drop.rs",
            "meteorite/crates/met-docking/src/flexible_layout/node.rs",
            "meteorite/crates/met-docking/src/flexible_layout/tree.rs",
            "meteorite/crates/met-docking/src/flexible_layout/operations.rs",
        ],
    )?);
    let findings =
        scan::regex_findings(&sources, RAW_FIELD_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "raw semantic docking identity or insertion position re-entered a public domain API",
        );
    }
    Ok(())
}

fn check_ratios(root: &Path) -> Result<(), CheckFailure> {
    let mut sources = sources(root, RATCORE, true)?;
    sources.extend(sources_for(
        root,
        &[
            "meteorite/crates/met-docking/src/flexible_layout/node.rs",
            "meteorite/crates/met-docking/src/flexible_layout/tree.rs",
            "meteorite/crates/met-docking/src/flexible_layout/operations.rs",
        ],
    )?);
    let findings = scan::regex_findings(&sources, RATIO_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "duplicate or unchecked floating split ratio re-entered docking state",
        );
    }
    Ok(())
}

fn sources_for(root: &Path, paths: &[&str]) -> Result<Vec<Source>, CheckFailure> {
    sources(root, paths, false)
}

fn check_wire_markers(root: &Path) -> Result<(), CheckFailure> {
    let wire = std::fs::read_to_string(root.join(FLEXIBLE_WIRE))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {FLEXIBLE_WIRE}: {error}")))?;
    let missing = FLEXIBLE_WIRE_MARKERS
        .iter()
        .filter(|marker| !wire.contains(**marker))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        for marker in &missing {
            eprintln!(
                "{PROFILE}: {FLEXIBLE_WIRE}: missing explicit flexible-layout v1 conversion marker: {marker}"
            );
        }
        return Err(CheckFailure::Failed(
            "missing explicit flexible-layout v1 conversion marker".to_string(),
        ));
    }
    let legacy = std::fs::read_to_string(root.join(LEGACY_WIRE))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {LEGACY_WIRE}: {error}")))?;
    let missing = LEGACY_WIRE_MODULES
        .iter()
        .filter(|module| !legacy.contains(&format!("mod {module}")))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        for module in &missing {
            eprintln!(
                "{PROFILE}: {LEGACY_WIRE}: missing explicit legacy docking v1 conversion module: {module}"
            );
        }
        return Err(CheckFailure::Failed(
            "missing explicit legacy docking v1 conversion module".to_string(),
        ));
    }
    Ok(())
}

fn compare_evidence(root: &Path) -> Result<(), CheckFailure> {
    let target = root.join("target/docking-identities");
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    let generated = target.join("typed-identities.txt");
    let output = std::process::Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "met-docking",
            "--example",
            "typed_docking_evidence",
        ])
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|error| {
            CheckFailure::Failed(format!("cannot run typed docking evidence: {error}"))
        })?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(format!(
            "typed docking evidence example exited with status {}",
            output.status.code().unwrap_or(-1)
        )));
    }
    std::fs::write(&generated, &output.stdout).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", generated.display()))
    })?;
    let checked = std::fs::read(root.join(EVIDENCE))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {EVIDENCE}: {error}")))?;
    if checked != output.stdout {
        return Err(CheckFailure::Failed(format!(
            "checked docking evidence differs from the regenerated example ({EVIDENCE})"
        )));
    }
    Ok(())
}
