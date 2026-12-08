//! Native consumer test-kit dependency, privacy, and adoption boundary check.
//!
//! Replaces the retired consumer-test-kit shell rail. It validates the package
//! inventory and dev-only dependency direction, scans the kit for host or
//! renderer acquisition, requires the checked adoption tokens, and keeps the
//! documented non-claims present.

use super::format::{NIGHTLY_RUSTFMT_BLOCKER, nightly_rustfmt};
use super::native::read_full_metadata;
use super::scan::{self, Source};
use super::{Prerequisite, blocked_requirement, preflight};
use crate::output::{CheckFailure, report, run_process, run_process_with_env};
use std::path::Path;

const PROFILE: &str = "consumer-test-kit";
const KIT: &str = "subwayrat/crates/rat-test-kit";
const DOC: &str = "docs/consumer-app-testing.md";

const REQUIRED_FILES: &[&str] = &[
    "subwayrat/crates/rat-test-kit/Cargo.toml",
    "subwayrat/crates/rat-test-kit/src/lib.rs",
    "subwayrat/crates/rat-test-kit/src/model.rs",
    "subwayrat/crates/rat-test-kit/src/driver.rs",
    "subwayrat/crates/rat-test-kit/src/snapshot.rs",
    "subwayrat/crates/rat-test-kit/src/tests.rs",
    "subwayrat/crates/rat-starter/tests/test_kit.rs",
    "meteorite/crates/met-widgets/tests/test_kit_snapshot.rs",
    DOC,
];

const ACQUISITION_SCAN: &str = r"crossterm::|ratatui::|dioxus::|web_sys::|std::(fs|env|process|net)::|(Instant|SystemTime)::now\(|thread::|tokio::|async[[:space:]]+fn";

const EVIDENCE_TOKENS: &[&str] = &[
    "StepLimitExceeded",
    "WaitError::Unmet",
    "fact_values_reject_private_or_unbounded_content",
    "pure_snapshot_cannot_claim_mounted_runtime",
    "starter_accepted_script_uses_public_test_api",
    "starter_rejected_script_preserves_state",
    "consumer_test_kit_drives_accepted_showcase_flow",
    "consumer_test_kit_reports_rejected_showcase_flow_without_mutation",
    "meteorite_owns_its_deterministic_projection_adapter",
];

const EVIDENCE_ROOTS: &[&str] = &[
    "subwayrat/crates/rat-test-kit/src",
    "subwayrat/crates/rat-starter",
    "subwayrat/crates/rat-showcase",
    "meteorite/crates/met-widgets",
];

const CLAIMS: &[&str] = &[
    "never sleeps",
    "never rewrites",
    "cannot use the `MountedRuntime` role",
    "does not replace exact browser or PTY receipts",
    "does not inspect private state",
];

/// Runs the native consumer test-kit check.
pub(crate) fn run(root: &Path) -> u8 {
    let mut requirements = vec![
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
    ];
    requirements.extend(REQUIRED_FILES.iter().map(|path| Prerequisite::File(path)));
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-test-kit -p rat-starter -p rat-showcase",
        &requirements,
    ) {
        return code;
    }
    let Some(rustfmt) = nightly_rustfmt() else {
        return blocked_requirement(
            PROFILE,
            "format",
            "cargo fmt --check -p rat-test-kit -p rat-starter -p rat-showcase",
            NIGHTLY_RUSTFMT_BLOCKER,
            "nightly-capable rustfmt is required for meteorite/rustfmt.toml",
        );
    };
    let rustfmt_path = rustfmt.display().to_string();
    let format = run_process_with_env(
        PROFILE,
        "format",
        root,
        "cargo",
        &[
            "fmt",
            "--check",
            "-p",
            "rat-test-kit",
            "-p",
            "rat-starter",
            "-p",
            "rat-showcase",
        ],
        &[("RUSTFMT", rustfmt_path.as_str())],
    );
    let code = report(
        PROFILE,
        "format",
        "cargo fmt --check -p rat-test-kit -p rat-starter -p rat-showcase",
        format,
    );
    if code != 0 {
        return code;
    }
    let meteorite_format = run_process(
        PROFILE,
        "meteorite-format",
        root,
        &rustfmt_path,
        &[
            "--edition",
            "2024",
            "--check",
            "meteorite/crates/met-widgets/tests/test_kit_snapshot.rs",
        ],
    );
    let code = report(
        PROFILE,
        "meteorite-format",
        "rustfmt --edition 2024 --check meteorite/crates/met-widgets/tests/test_kit_snapshot.rs",
        meteorite_format,
    );
    if code != 0 {
        return code;
    }
    let tests = run_process(
        PROFILE,
        "subwayrat-tests",
        root,
        "cargo",
        &[
            "test",
            "-p",
            "rat-test-kit",
            "-p",
            "rat-starter",
            "-p",
            "rat-showcase",
        ],
    );
    let code = report(
        PROFILE,
        "subwayrat-tests",
        "cargo test -p rat-test-kit -p rat-starter -p rat-showcase",
        tests,
    );
    if code != 0 {
        return code;
    }
    let projection = run_process(
        PROFILE,
        "meteorite-projection",
        root,
        "cargo",
        &["test", "-p", "met-widgets", "--test", "test_kit_snapshot"],
    );
    let code = report(
        PROFILE,
        "meteorite-projection",
        "cargo test -p met-widgets --test test_kit_snapshot",
        projection,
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
            "-p",
            "rat-test-kit",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ],
    );
    let code = report(
        PROFILE,
        "clippy",
        "cargo clippy -p rat-test-kit --all-targets --no-deps -- -D warnings",
        clippy,
    );
    if code != 0 {
        return code;
    }
    report(
        PROFILE,
        "boundaries",
        "validate consumer test-kit dependency, privacy, snapshot, and adoption boundaries",
        verify(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_dependencies(root)?;
    check_acquisition(root)?;
    check_evidence_tokens(root)?;
    check_claims(root)
}

fn check_dependencies(root: &Path) -> Result<(), CheckFailure> {
    let metadata = read_full_metadata(root).map_err(CheckFailure::Failed)?;
    let packages = packages(&metadata)?;
    let kit = package(&packages, "rat-test-kit")?;
    let mut dependencies = dependency_names(kit);
    dependencies.sort();
    if dependencies != ["blake3"] {
        return Err(CheckFailure::Failed(
            "consumer test-kit production dependency boundary failed".to_string(),
        ));
    }
    for consumer in ["rat-starter", "rat-showcase", "met-widgets"] {
        let package = package(&packages, consumer)?;
        let dev_entries = package
            .get("dependencies")
            .and_then(serde_json::Value::as_array)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter(|dependency| {
                        dependency.get("name").and_then(serde_json::Value::as_str)
                            == Some("rat-test-kit")
                            && dependency.get("kind").and_then(serde_json::Value::as_str)
                                == Some("dev")
                    })
                    .count()
            })
            .unwrap_or(0);
        if dev_entries != 1 {
            return Err(CheckFailure::Failed(
                "consumer test-kit production/dev dependency boundary failed".to_string(),
            ));
        }
    }
    Ok(())
}

fn packages(metadata: &serde_json::Value) -> Result<Vec<&serde_json::Value>, CheckFailure> {
    metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .map(|packages| packages.iter().collect())
        .ok_or_else(|| CheckFailure::Failed("metadata has no packages array".to_string()))
}

fn package<'a>(
    packages: &[&'a serde_json::Value],
    name: &str,
) -> Result<&'a serde_json::Value, CheckFailure> {
    packages
        .iter()
        .copied()
        .find(|package| package.get("name").and_then(serde_json::Value::as_str) == Some(name))
        .ok_or_else(|| CheckFailure::Failed(format!("metadata has no {name} package")))
}

fn dependency_names(package: &serde_json::Value) -> Vec<String> {
    package
        .get("dependencies")
        .and_then(serde_json::Value::as_array)
        .map(|dependencies| {
            dependencies
                .iter()
                .filter_map(|dependency| dependency.get("name").and_then(serde_json::Value::as_str))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn sources(root: &Path, paths: &[&str]) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(root, paths, &["rs"], false).map_err(CheckFailure::Failed)
}

fn check_acquisition(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[&format!("{KIT}/src")])?;
    let findings =
        scan::regex_findings(&sources, ACQUISITION_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{PROFILE}: {}:{}: {}",
                finding.path, finding.line, finding.token
            );
        }
        return Err(CheckFailure::Failed(
            "consumer test-kit acquired a renderer, host resource, clock, thread, or executor"
                .to_string(),
        ));
    }
    Ok(())
}

fn check_evidence_tokens(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, EVIDENCE_ROOTS)?;
    let text = sources
        .iter()
        .map(|source| source.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for token in EVIDENCE_TOKENS {
        if !text.contains(token) {
            return Err(CheckFailure::Failed(format!(
                "consumer test-kit evidence token missing: {token}"
            )));
        }
    }
    Ok(())
}

fn check_claims(root: &Path) -> Result<(), CheckFailure> {
    let doc = std::fs::read_to_string(root.join(DOC))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {DOC}: {error}")))?;
    for claim in CLAIMS {
        if !doc.contains(claim) {
            return Err(CheckFailure::Failed(format!(
                "consumer test-kit claim boundary missing: {claim}"
            )));
        }
    }
    Ok(())
}
