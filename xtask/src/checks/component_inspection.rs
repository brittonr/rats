//! Native component-inspection evaluation check.
//!
//! Replaces the retired component inspection evaluation shell rail. It validates the
//! three checked matrices, compiles and runs the private fixture, rejects
//! production inspection APIs/observers and forbidden dependency shapes,
//! proves the privacy seed still trips the reflection scan, and compares the
//! checked defer decision with the regenerated evidence.

use super::scan;
use super::table::Table;
use super::{Prerequisite, preflight};
use crate::output::{CheckFailure, report, run_process};
use std::path::Path;
use std::process::Command;

const PROFILE: &str = "component-inspection-evaluation";
const SCOPE: &str = "evidence";
const COMMAND: &str = "validate component-inspection inventory, private fixture, and defer decision";

const GENERATED: &str = "docs/generated/component-inspection";
const FIXTURE: &str = "tools/component-inspection-evaluation.rs";
const FACT_INVENTORY: &str = "docs/generated/component-inspection/fact-inventory.tsv";
const ALTERNATIVES: &str = "docs/generated/component-inspection/alternatives.tsv";
const FAMILY_MATRIX: &str = "docs/generated/component-inspection/family-matrix.tsv";
const DECISION: &str = "docs/generated/component-inspection/decision.txt";

const FORBIDDEN_PRODUCTION: &[&str] = &[
    "trait Inspectable",
    "InspectionEnvelope",
    "InspectionRegistry",
    "inspection_observer",
    "component_inspection",
];
const FORBIDDEN_RATCORE: &[&str] = &[
    "serde_json::Value",
    "dyn Any",
    "std::process",
    "std::fs",
    "std::net",
    "tile_core",
    "tile_protocol",
];

/// The planted candidate the retired rail used to prove its privacy scan fires.
const FORBIDDEN_CANDIDATE: &str = "family=universal\nproperties=HashMap<String, serde_json::Value>\ncallback=execute_downstream\nraw_terminal_output=secret\npath=/home/user/private\nobserver=always-on\n";
const CANDIDATE_SCAN: &str =
    r"HashMap<String|serde_json::Value|callback=|raw_terminal_output|/home/|always-on";

/// Runs the native component-inspection evaluation check.
pub(crate) fn run(root: &Path) -> u8 {
    let format_command = "rustfmt --edition 2024 --check tools/component-inspection-evaluation.rs";
    let requirements = [
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File(FIXTURE),
        Prerequisite::File(FACT_INVENTORY),
        Prerequisite::File(ALTERNATIVES),
        Prerequisite::File(FAMILY_MATRIX),
        Prerequisite::File(DECISION),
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
            "rustfmt",
            &["--edition", "2024", "--check", FIXTURE],
        ),
    );
    if code != 0 {
        return code;
    }
    report(PROFILE, SCOPE, COMMAND, verify(root))
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_tables(root)?;
    run_fixture(root)?;
    check_forbidden(root)?;
    check_candidate_seed()?;
    check_decision(root)?;
    check_metadata(root)
}

fn check_tables(root: &Path) -> Result<(), CheckFailure> {
    let facts = Table::read(root, FACT_INVENTORY).map_err(failed)?;
    facts.require_width(9).map_err(failed)?;
    facts.require_total_lines(13).map_err(failed)?;
    facts.require_non_empty(&[0, 1, 2, 3, 4, 5, 6, 7, 8]).map_err(failed)?;
    facts.require_unique(0).map_err(failed)?;

    let alternatives = Table::read(root, ALTERNATIVES).map_err(failed)?;
    alternatives.require_width(8).map_err(failed)?;
    alternatives.require_total_lines(7).map_err(failed)?;
    alternatives.require_non_empty(&[0, 7]).map_err(failed)?;
    alternatives.require_unique(0).map_err(failed)?;
    let property_bag = alternatives
        .require_row("universal-trait-property-bag", "privacy/defer classification")
        .map_err(failed)?;
    if property_bag.get(7).is_none_or(|decision| decision != "reject") {
        return Err(CheckFailure::Failed(
            "universal trait property bag is not rejected".to_string(),
        ));
    }

    let family = Table::read(root, FAMILY_MATRIX).map_err(failed)?;
    family.require_width(9).map_err(failed)?;
    family.require_non_empty(&[0, 1, 7, 8]).map_err(failed)?;
    let gates = [
        ("family", 0, "tabs", 2),
        ("family", 0, "workspace-actions", 2),
        ("renderer", 1, "Subwayrat", 2),
        ("renderer", 1, "Meteorite", 2),
        ("renderer", 1, "Iced experimental", 1),
    ];
    for (kind, column, value, minimum) in gates {
        let count = family.count(column, value);
        if count < minimum {
            return Err(CheckFailure::Failed(format!(
                "family matrix has {count} {kind} rows for {value}; expected at least {minimum}"
            )));
        }
    }
    Ok(())
}

fn run_fixture(root: &Path) -> Result<(), CheckFailure> {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("target"))
        .join("component-inspection-evaluation-work");
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    let binary = target.join("component-inspection-evaluation");
    let binary_text = binary.to_string_lossy().into_owned();
    run_process(
        PROFILE,
        SCOPE,
        root,
        "rustc",
        &[
            "--edition",
            "2024",
            "--test",
            "-D",
            "warnings",
            FIXTURE,
            "-o",
            &binary_text,
        ],
    )?;
    run_process(PROFILE, SCOPE, root, &binary_text, &[])
}

fn check_forbidden(root: &Path) -> Result<(), CheckFailure> {
    let production = scan::collect(
        root,
        &["ratcore/src", "subwayrat/crates", "meteorite/crates"],
        &["rs"],
        false,
    )
    .map_err(failed)?;
    for token in FORBIDDEN_PRODUCTION {
        let findings = scan::literal_findings(&production, token);
        if !findings.is_empty() {
            report_findings(&findings);
            return Err(CheckFailure::Failed(format!(
                "forbidden production inspection API/observer found: {token}"
            )));
        }
    }
    let ratcore =
        scan::collect(root, &["ratcore/src"], &["rs"], false).map_err(failed)?;
    for token in FORBIDDEN_RATCORE {
        let findings = scan::literal_findings(&ratcore, token);
        if !findings.is_empty() {
            report_findings(&findings);
            return Err(CheckFailure::Failed(format!(
                "forbidden Ratcore inspection dependency shape found: {token}"
            )));
        }
    }
    Ok(())
}

fn check_candidate_seed() -> Result<(), CheckFailure> {
    let seed = [scan::Source {
        path: "forbidden-candidate.txt".to_string(),
        text: FORBIDDEN_CANDIDATE.to_string(),
    }];
    let findings = scan::regex_findings(&seed, CANDIDATE_SCAN).map_err(failed)?;
    if findings.is_empty() {
        return Err(CheckFailure::Failed(
            "forbidden candidate seed escaped privacy/reflection scan".to_string(),
        ));
    }
    Ok(())
}

fn check_decision(root: &Path) -> Result<(), CheckFailure> {
    let inventory = scan::sha256_hex(root, &format!("{GENERATED}/fact-inventory.tsv"))
        .map_err(failed)?;
    let alternatives =
        scan::sha256_hex(root, &format!("{GENERATED}/alternatives.tsv")).map_err(failed)?;
    let family =
        scan::sha256_hex(root, &format!("{GENERATED}/family-matrix.tsv")).map_err(failed)?;
    let fixture = scan::sha256_hex(root, FIXTURE).map_err(failed)?;
    let expected = decision_evidence(&inventory, &alternatives, &family, &fixture);
    let actual = std::fs::read_to_string(root.join(DECISION)).map_err(|error| {
        CheckFailure::Failed(format!("cannot read {DECISION}: {error}"))
    })?;
    if actual != expected {
        return Err(CheckFailure::Failed(
            "component-inspection decision evidence is stale".to_string(),
        ));
    }
    Ok(())
}

fn decision_evidence(
    inventory: &str,
    alternatives: &str,
    family: &str,
    fixture: &str,
) -> String {
    format!(
        "schema=component-inspection-evaluation-v1\n\
         decision=defer\n\
         current_owner=family-and-renderer-local-composition\n\
         public_inspector_api=none\n\
         idle_observer=none\n\
         maintained_gate=not-satisfied\n\
         revisit_trigger=two-families-two-maintained-adapters-named-consumer-and-30-duplicate-lines-each\n\
         inventory_sha256={inventory}\n\
         alternatives_sha256={alternatives}\n\
         family_matrix_sha256={family}\n\
         private_fixture_sha256={fixture}\n\
         claim=evaluation-only\n"
    )
}

fn check_metadata(root: &Path) -> Result<(), CheckFailure> {
    let output = Command::new("cargo")
        .args(["metadata", "--locked", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run cargo metadata: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .join(" | ")
        )));
    }
    let metadata = String::from_utf8_lossy(&output.stdout);
    if metadata.contains("\"name\":\"component-inspection-evaluation\"") {
        return Err(CheckFailure::Failed(
            "private inspection evaluation entered workspace metadata".to_string(),
        ));
    }
    Ok(())
}

fn report_findings(findings: &[scan::Finding]) {
    for finding in findings {
        eprintln!(
            "{PROFILE}: {}:{}: forbidden token '{}'",
            finding.path, finding.line, finding.token
        );
    }
}

fn failed(reason: String) -> CheckFailure {
    CheckFailure::Failed(reason)
}

#[cfg(test)]
mod tests {
    use super::{
        CANDIDATE_SCAN, FORBIDDEN_CANDIDATE, decision_evidence, scan,
    };

    #[test]
    fn privacy_seed_matches_the_reflection_scan() {
        let seed = [scan::Source {
            path: "forbidden-candidate.txt".to_string(),
            text: FORBIDDEN_CANDIDATE.to_string(),
        }];
        let findings = scan::regex_findings(&seed, CANDIDATE_SCAN).expect("pattern");
        assert!(!findings.is_empty());
    }

    #[test]
    fn decision_evidence_names_the_hashes_and_claim() {
        let text = decision_evidence("a", "b", "c", "d");
        assert!(text.starts_with("schema=component-inspection-evaluation-v1\n"));
        assert!(text.contains("inventory_sha256=a\n"));
        assert!(text.contains("private_fixture_sha256=d\n"));
        assert!(text.ends_with("claim=evaluation-only\n"));
    }
}
