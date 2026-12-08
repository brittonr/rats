//! Native editor document/view evaluation check.
//!
//! Replaces the retired editor document/view evaluation shell rail. It validates the
//! nine checked matrices, compiles and runs the private fixture, rejects
//! unapproved production editor contracts and dependencies, and compares the
//! checked defer decision with the regenerated evidence.

use super::scan;
use super::table::Table;
use super::{Prerequisite, preflight};
use crate::output::{CheckFailure, report, run_process};
use serde_json::Value;
use std::path::Path;
use std::process::Command;

const PROFILE: &str = "editor-document-view-evaluation";
const SCOPE: &str = "evidence";
const COMMAND: &str = "validate editor document/view inventory, private fixture, and defer decision";

const GENERATED: &str = "docs/generated/editor-document-view";
const FIXTURE: &str = "tools/editor-document-view-evaluation.rs";
const DECISION: &str = "docs/generated/editor-document-view/decision.txt";

const EMACS_REVISION: &str = "29f3f150af5c5b065c3a9f39969429e5bb3285da";
const TILE_REVISION: &str = "62df72ca1ebbb33d96ca3c2714efed15054afe99";

const SOURCE_AUDIT: &str = "docs/generated/editor-document-view/source-audit.tsv";
const TERMINOLOGY: &str = "docs/generated/editor-document-view/terminology-inventory.tsv";
const TILE_BOUNDARY: &str = "docs/generated/editor-document-view/tile-boundary.tsv";
const CONSUMER_GATE: &str = "docs/generated/editor-document-view/consumer-gate.tsv";
const POSITION_MATRIX: &str = "docs/generated/editor-document-view/position-matrix.tsv";
const UNICODE_CORPUS: &str = "docs/generated/editor-document-view/unicode-corpus.tsv";
const DECORATION_MATRIX: &str = "docs/generated/editor-document-view/decoration-matrix.tsv";
const TRANSACTION_MATRIX: &str = "docs/generated/editor-document-view/transaction-matrix.tsv";
const RENDERER_MATRIX: &str = "docs/generated/editor-document-view/renderer-matrix.tsv";

/// Checked matrix, column count, and minimum total line count.
const TABLES: &[(&str, usize, usize)] = &[
    (SOURCE_AUDIT, 6, 7),
    (TERMINOLOGY, 6, 19),
    (TILE_BOUNDARY, 6, 10),
    (CONSUMER_GATE, 7, 8),
    (POSITION_MATRIX, 6, 8),
    (UNICODE_CORPUS, 7, 13),
    (DECORATION_MATRIX, 6, 7),
    (TRANSACTION_MATRIX, 7, 9),
    (RENDERER_MATRIX, 11, 8),
];

/// Hash order used by the checked decision receipt.
const HASHED: &[&str] = &[
    "consumer-gate",
    "decoration-matrix",
    "position-matrix",
    "renderer-matrix",
    "source-audit",
    "terminology-inventory",
    "tile-boundary",
    "transaction-matrix",
    "unicode-corpus",
];

const FORBIDDEN_CONTRACTS: &[&str] = &[
    "EditorDocumentId",
    "DocumentViewId",
    "TextPosition",
    "TextRange",
    "EditTransaction",
    "DecorationRegistry",
    "DocumentStore",
];
const FORBIDDEN_DEPENDENCIES: &[&str] =
    &["ropey", "crop", "xi-rope", "lsp-types", "yrs", "automerge"];

/// Runs the native editor document/view evaluation check.
pub(crate) fn run(root: &Path) -> u8 {
    let format_command = "rustfmt --edition 2024 --check tools/editor-document-view-evaluation.rs";
    let mut requirements = vec![
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File(FIXTURE),
        Prerequisite::File(DECISION),
    ];
    for (path, _, _) in TABLES {
        requirements.push(Prerequisite::File(path));
    }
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
    let metadata = read_metadata(root)?;
    check_contracts(root)?;
    check_dependencies(&metadata)?;
    check_tile_leak(root)?;
    check_decision(root)
}

fn check_tables(root: &Path) -> Result<(), CheckFailure> {
    for (path, columns, minimum) in TABLES {
        let table = Table::read(root, path).map_err(failed)?;
        table.require_width(*columns).map_err(failed)?;
        table.require_total_lines(*minimum).map_err(failed)?;
        table
            .require_non_empty(&(0..*columns).collect::<Vec<_>>())
            .map_err(failed)?;
    }

    let gate = Table::read(root, CONSUMER_GATE).map_err(failed)?;
    let candidate = gate
        .require_row("candidate Ratcore API", "consumer gate decision")
        .map_err(failed)?;
    if candidate.get(5).is_none_or(|value| value != "fails two-consumer and named-app gates")
        || candidate.get(6).is_none_or(|value| value != "do not create")
    {
        return Err(CheckFailure::Failed(
            "candidate Ratcore editor API cleared the consumer gate".to_string(),
        ));
    }

    let renderers = Table::read(root, RENDERER_MATRIX).map_err(failed)?;
    let iced = renderers
        .require_row("Iced experimental", "renderer evidence classification")
        .map_err(failed)?;
    if iced
        .get(1)
        .is_none_or(|value| value != "private plain fixture only")
        || iced.get(10).is_none_or(String::is_empty)
    {
        return Err(CheckFailure::Failed(
            "Iced experimental renderer row overclaims evidence".to_string(),
        ));
    }

    let terminology = Table::read(root, TERMINOLOGY).map_err(failed)?;
    if !terminology
        .data()
        .any(|(_, row)| row.first().is_some_and(|value| value == "Tile-ViewId"))
    {
        return Err(CheckFailure::Failed(
            "terminology inventory omits Tile-ViewId".to_string(),
        ));
    }

    let audit = scan::read_source(root, SOURCE_AUDIT).map_err(failed)?;
    for revision in [EMACS_REVISION, TILE_REVISION] {
        if !audit.text.contains(revision) {
            return Err(CheckFailure::Failed(format!(
                "source audit omits pinned revision {revision}"
            )));
        }
    }
    Ok(())
}

fn run_fixture(root: &Path) -> Result<(), CheckFailure> {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("target"))
        .join("editor-document-view-evaluation-work");
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    let binary = target.join("editor-document-view-evaluation");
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

fn read_metadata(root: &Path) -> Result<Value, CheckFailure> {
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
    serde_json::from_slice(&output.stdout)
        .map_err(|error| CheckFailure::Failed(format!("cannot parse cargo metadata: {error}")))
}

fn check_contracts(root: &Path) -> Result<(), CheckFailure> {
    let sources = scan::collect(
        root,
        &["ratcore/src", "subwayrat/crates", "meteorite/crates"],
        &["rs"],
        false,
    )
    .map_err(failed)?;
    for forbidden in FORBIDDEN_CONTRACTS {
        let pattern = format!("pub (struct|enum|trait) {forbidden}");
        let findings = scan::regex_findings(&sources, &pattern).map_err(failed)?;
        if !findings.is_empty() {
            report_findings(&findings);
            return Err(CheckFailure::Failed(format!(
                "unapproved production editor contract found: {forbidden}"
            )));
        }
    }
    Ok(())
}

fn check_dependencies(metadata: &Value) -> Result<(), CheckFailure> {
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| CheckFailure::Failed("cargo metadata has no packages".to_string()))?;
    for dependency in FORBIDDEN_DEPENDENCIES {
        let present = packages.iter().any(|package| {
            package.get("name").and_then(Value::as_str) == Some(*dependency)
                || dependencies(package).any(|name| name == *dependency)
        });
        if present {
            return Err(CheckFailure::Failed(format!(
                "unapproved editor evaluation dependency found: {dependency}"
            )));
        }
    }
    let ratcore_uses_segmentation = packages.iter().any(|package| {
        package.get("name").and_then(Value::as_str) == Some("ratcore")
            && dependencies(package).any(|name| name == "unicode-segmentation")
    });
    if ratcore_uses_segmentation {
        return Err(CheckFailure::Failed(
            "unapproved editor evaluation dependency found in ratcore: unicode-segmentation"
                .to_string(),
        ));
    }
    Ok(())
}

fn dependencies<'a>(package: &'a Value) -> impl Iterator<Item = &'a str> {
    package
        .get("dependencies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|dependency| dependency.get("name").and_then(Value::as_str))
}

fn check_tile_leak(root: &Path) -> Result<(), CheckFailure> {
    let sources = scan::collect(
        root,
        &["ratcore", "subwayrat/crates", "meteorite/crates"],
        &["rs", "toml"],
        false,
    )
    .map_err(failed)?;
    let findings = scan::regex_findings(&sources, r"tile[_-](core|protocol)|emacs").map_err(failed)?;
    if findings.is_empty() {
        return Ok(());
    }
    report_findings(&findings);
    Err(CheckFailure::Failed(
        "Emacs or Tile dependency leaked into reusable source".to_string(),
    ))
}

fn check_decision(root: &Path) -> Result<(), CheckFailure> {
    let mut hashes = Vec::with_capacity(HASHED.len());
    for file in HASHED {
        let digest = scan::sha256_hex(root, &format!("{GENERATED}/{file}.tsv")).map_err(failed)?;
        hashes.push((*file, digest));
    }
    let fixture = scan::sha256_hex(root, FIXTURE).map_err(failed)?;
    let expected = decision_evidence(&hashes, &fixture);
    let actual = std::fs::read_to_string(root.join(DECISION))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {DECISION}: {error}")))?;
    if actual != expected {
        return Err(CheckFailure::Failed(
            "editor document/view decision evidence is stale".to_string(),
        ));
    }
    Ok(())
}

fn decision_evidence(hashes: &[(&str, String)], fixture: &str) -> String {
    let mut text = String::from(
        "schema=editor-document-view-evaluation-v1\n\
         decision=defer-shared-contract-localize-terminal-work\n\
         public_api=none\n\
         production_dependency=none\n",
    );
    text.push_str(&format!("emacs_revision={EMACS_REVISION}\n"));
    text.push_str(&format!("tile_revision={TILE_REVISION}\n"));
    text.push_str(
        "consumer_gate=failed-one-terminal-family-no-maintained-meteorite-consumer\n\
         position_policy=unresolved-explicit-boundary-conversions-preferred\n\
         revisit_trigger=two-maintained-semantic-consumers-plus-named-application-plus-100-duplicate-lines-plus-position-policy\n",
    );
    for (file, digest) in hashes {
        text.push_str(&format!(
            "{}_sha256={digest}\n",
            file.replace('-', "_")
        ));
    }
    text.push_str(&format!("private_fixture_sha256={fixture}\n"));
    text.push_str("claim=evaluation-only-no-editor-or-parity-implementation\n");
    text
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
    use super::{decision_evidence, scan};

    #[test]
    fn decision_evidence_names_every_checked_hash_in_order() {
        let hashes = vec![
            ("consumer-gate", "a".to_string()),
            ("unicode-corpus", "b".to_string()),
        ];
        let text = decision_evidence(&hashes, "c");
        assert!(text.contains("consumer_gate_sha256=a\n"));
        assert!(text.contains("unicode_corpus_sha256=b\n"));
        assert!(text.contains("private_fixture_sha256=c\n"));
        assert!(text.ends_with("claim=evaluation-only-no-editor-or-parity-implementation\n"));
    }

    #[test]
    fn forbidden_contract_pattern_requires_the_pub_item_shape() {
        let sources = [scan::Source {
            path: "ratcore/src/probe.rs".to_string(),
            text: "pub struct EditorDocumentId;\n".to_string(),
        }];
        let findings =
            scan::regex_findings(&sources, "pub (struct|enum|trait) EditorDocumentId")
                .expect("pattern");
        assert_eq!(findings.len(), 1);
    }
}
