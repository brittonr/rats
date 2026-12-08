//! Native prompt session and adapter check.
//!
//! Replaces the retired prompt completion shell rail. It validates the checked
//! prompt inventories, rejects provider/renderer/executor/clock dependencies
//! and global prompt ownership, requires both production adapters, regenerates
//! the deterministic replay, and compares the digest receipt.

use super::format::{NIGHTLY_RUSTFMT_BLOCKER, nightly_rustfmt};
use super::scan::{self, Finding};
use super::table::Table;
use super::{Prerequisite, blocked_requirement, preflight};
use crate::output::{CheckFailure, report, run_process, run_process_with_env};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PROFILE: &str = "prompt-completion";
const PROMPT: &str = "ratcore/src/interaction";
const SOURCE_AUDIT: &str = "docs/generated/prompt-completion/source-audit.tsv";
const INVENTORY: &str = "docs/generated/prompt-completion/inventory.tsv";
const ADAPTER_MATRIX: &str = "docs/generated/prompt-completion/adapter-matrix.tsv";
const UNPROMOTED: &str = "docs/generated/prompt-completion/unpromoted.tsv";
const REPLAY: &str = "docs/generated/prompt-completion/replay.txt";
const RECEIPT: &str = "docs/generated/prompt-completion/receipt.txt";

const SOURCE_AUDIT_HEADER: &str =
    "source\trevision\tlicense\treviewed_area\tadopted\trejected\tcopied_regions\tattribution";
const INVENTORY_HEADER: &str = "surface\towner_before\tquery\tcandidates\tmovement\thistory\tacceptance\tfocus_or_callback\tconvergence\tprivacy\tnext_action";
const ADAPTER_HEADER: &str =
    "fact\tRatcore\tMeteorite action prompt\tSubwayrat fuzzy\towner_or_limit";
const UNPROMOTED_HEADER: &str = "family\tstatus\treason\trevisit_requirement";
const UNPROMOTED_FAMILIES: &[&str] = &[
    "forms",
    "select",
    "date",
    "tags",
    "spreadsheet",
    "editor",
    "quick-capture",
];
const REPLAY_SCENARIOS: &[&str] = &[
    "normal",
    "filter",
    "disabled",
    "movement",
    "changing-catalog",
    "history",
    "stale",
    "validation",
    "submit",
    "cancel",
    "sensitive",
];
const FORBIDDEN_PATTERN: &str = r"dioxus|ratatui|crossterm|web_sys|tokio|async_std|std::(fs|net|process|time)|dyn Fn|mpsc|channel\(|thread::|SystemTime|Instant|localStorage";
const GLOBAL_PATTERN: &str = r"static (mut|[A-Z_]+:.*PromptSession)|OnceLock|LazyLock";
const SENSITIVE_PATTERN: &str = r"password|token=|secret=|protected";

/// Runs the native prompt completion check.
pub(crate) fn run(root: &Path) -> u8 {
    let format_command = "cargo fmt --check -p ratcore -p rat-fuzzy -p met-command-palette";
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File(SOURCE_AUDIT),
        Prerequisite::File(INVENTORY),
        Prerequisite::File(ADAPTER_MATRIX),
        Prerequisite::File(UNPROMOTED),
        Prerequisite::File(REPLAY),
        Prerequisite::File(RECEIPT),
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
            &[
                "fmt",
                "--check",
                "-p",
                "ratcore",
                "-p",
                "rat-fuzzy",
                "-p",
                "met-command-palette",
            ],
            &[("RUSTFMT", rustfmt.as_str())],
        ),
    );
    if code != 0 {
        return code;
    }
    for (scope, package, filter) in [
        (
            "ratcore-session",
            "ratcore",
            Some("interaction_core::tests"),
        ),
        ("ratcore-action", "ratcore", Some("command_palette")),
        ("subwayrat", "rat-fuzzy", None),
        ("meteorite-palette", "met-command-palette", None),
        ("meteorite-hooks", "met-hooks", None),
    ] {
        let mut args = vec!["test", "-p", package];
        if let Some(filter) = filter {
            args.push(filter);
        }
        let command = format!("cargo {}", args.join(" "));
        let code = report(
            PROFILE,
            scope,
            &command,
            run_process(PROFILE, scope, root, "cargo", &args),
        );
        if code != 0 {
            return code;
        }
    }
    report(
        PROFILE,
        "evidence",
        "validate prompt inventories, adapters, replay, privacy, and boundaries",
        verify(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    check_source_audit(root)?;
    check_inventory(root)?;
    check_adapter_matrix(root)?;
    check_unpromoted(root)?;
    check_replay_privacy(root)?;
    check_sources(root)?;
    check_adapters(root)?;
    compare_replay(root)?;
    check_receipt(root)
}

fn check_source_audit(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, SOURCE_AUDIT).map_err(CheckFailure::Failed)?;
    require_header(&table, SOURCE_AUDIT, SOURCE_AUDIT_HEADER)?;
    table.require_width(8).map_err(CheckFailure::Failed)?;
    if table.rows.len() != 2 {
        return Err(CheckFailure::Failed(format!(
            "{SOURCE_AUDIT}: expected exactly 2 lines, found {}",
            table.rows.len()
        )));
    }
    let row = &table.rows[1];
    if row[0] != "GNU Emacs 30.2"
        || row[1] != "29f3f150af5c5b065c3a9f39969429e5bb3285da"
        || row[2] != "GPL-3.0-or-later"
        || row[6] != "none"
    {
        return Err(CheckFailure::Failed(format!(
            "{SOURCE_AUDIT}: source audit row drift"
        )));
    }
    Ok(())
}

fn check_inventory(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, INVENTORY).map_err(CheckFailure::Failed)?;
    require_header(&table, INVENTORY, INVENTORY_HEADER)?;
    table.require_width(11).map_err(CheckFailure::Failed)?;
    table
        .require_non_empty(&[0, 10])
        .map_err(CheckFailure::Failed)?;
    table
        .require_total_lines(12)
        .map_err(CheckFailure::Failed)?;
    Ok(())
}

fn check_adapter_matrix(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, ADAPTER_MATRIX).map_err(CheckFailure::Failed)?;
    require_header(&table, ADAPTER_MATRIX, ADAPTER_HEADER)?;
    table.require_width(5).map_err(CheckFailure::Failed)?;
    table
        .require_total_lines(13)
        .map_err(CheckFailure::Failed)?;
    Ok(())
}

fn check_unpromoted(root: &Path) -> Result<(), CheckFailure> {
    let table = Table::read(root, UNPROMOTED).map_err(CheckFailure::Failed)?;
    require_header(&table, UNPROMOTED, UNPROMOTED_HEADER)?;
    table.require_width(4).map_err(CheckFailure::Failed)?;
    for (line, row) in table.data() {
        if row.get(1).is_none_or(|status| status != "unpromoted") {
            return Err(CheckFailure::Failed(format!(
                "{UNPROMOTED} line {line}: expected status 'unpromoted'"
            )));
        }
    }
    let seen = table
        .data()
        .filter_map(|(_, row)| row.first())
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let missing = UNPROMOTED_FAMILIES
        .iter()
        .filter(|family| !seen.contains(**family))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(CheckFailure::Failed(format!(
            "{UNPROMOTED}: missing unpromoted families: {}",
            missing.join(", ")
        )));
    }
    Ok(())
}

fn check_replay_privacy(root: &Path) -> Result<(), CheckFailure> {
    let replay = std::fs::read_to_string(root.join(REPLAY))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {REPLAY}: {error}")))?;
    for scenario in REPLAY_SCENARIOS {
        let prefix = format!("scenario={scenario} ");
        let count = replay
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .count();
        if count != 1 {
            return Err(CheckFailure::Failed(format!(
                "missing or duplicate prompt replay scenario: {scenario}"
            )));
        }
    }
    let sensitive = regex_findings(&replay, SENSITIVE_PATTERN)?;
    if !sensitive.is_empty() {
        return fail(
            &sensitive,
            "sensitive raw prompt value entered replay evidence",
        );
    }
    Ok(())
}

fn check_sources(root: &Path) -> Result<(), CheckFailure> {
    let sources = scan::collect(root, &[PROMPT], &["rs"], false).map_err(CheckFailure::Failed)?;
    let findings =
        scan::regex_findings(&sources, FORBIDDEN_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "provider, renderer, executor, I/O, callback, or clock dependency entered Ratcore prompt",
        );
    }
    let findings = scan::regex_findings(&sources, GLOBAL_PATTERN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(&findings, "global prompt ownership entered Ratcore");
    }
    Ok(())
}

fn check_adapters(root: &Path) -> Result<(), CheckFailure> {
    let palette = read(root, "meteorite/crates/met-command-palette/src/palette.rs")?;
    if !palette.contains("reduce_command_palette_through_prompt") {
        return Err(CheckFailure::Failed(
            "Meteorite production command palette does not use the prompt adapter".to_string(),
        ));
    }
    let fuzzy = scan::collect(root, &["subwayrat/crates/rat-fuzzy/src"], &["rs"], false)
        .map_err(CheckFailure::Failed)?;
    let prompt = scan::collect(root, &[PROMPT], &["rs"], false).map_err(CheckFailure::Failed)?;
    let mut blocked = Vec::new();
    for marker in [
        "ratcore::prompt_completion::reduce_prompt",
        "PromptCompletionSnapshot",
        "project_prompt",
    ] {
        if !fuzzy
            .iter()
            .chain(prompt.iter())
            .any(|source| source.text.contains(marker))
        {
            blocked.push(marker);
        }
    }
    if !blocked.is_empty() {
        return Err(CheckFailure::Failed(format!(
            "missing Subwayrat/shared prompt adapter marker: {}",
            blocked.join(", ")
        )));
    }
    Ok(())
}

fn compare_replay(root: &Path) -> Result<(), CheckFailure> {
    let target = root.join("target/prompt-completion");
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    let generated = target.join("replay.txt");
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "ratcore",
            "--example",
            "prompt_completion_evidence",
        ])
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run prompt replay: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(format!(
            "prompt replay example exited with status {}",
            output.status.code().unwrap_or(-1)
        )));
    }
    std::fs::write(&generated, &output.stdout).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", generated.display()))
    })?;
    let checked = std::fs::read(root.join(REPLAY))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {REPLAY}: {error}")))?;
    if checked != output.stdout {
        return Err(CheckFailure::Failed(format!(
            "checked prompt replay differs from the regenerated example ({REPLAY})"
        )));
    }
    Ok(())
}

fn check_receipt(root: &Path) -> Result<(), CheckFailure> {
    let source = scan::sha256_hex(root, SOURCE_AUDIT).map_err(CheckFailure::Failed)?;
    let inventory = scan::sha256_hex(root, INVENTORY).map_err(CheckFailure::Failed)?;
    let adapter = scan::sha256_hex(root, ADAPTER_MATRIX).map_err(CheckFailure::Failed)?;
    let unpromoted = scan::sha256_hex(root, UNPROMOTED).map_err(CheckFailure::Failed)?;
    let replay = scan::sha256_hex(root, REPLAY).map_err(CheckFailure::Failed)?;
    let implementation = implementation_digest(root)?;
    let expected = format!(
        "profile=prompt-completion\nsource_sha256={source}\ninventory_sha256={inventory}\nadapter_sha256={adapter}\nunpromoted_sha256={unpromoted}\nreplay_sha256={replay}\nimplementation_sha256={implementation}\n"
    );
    let actual = read(root, RECEIPT)?;
    if actual != expected {
        return Err(CheckFailure::Failed(format!(
            "prompt completion receipt is stale ({RECEIPT})"
        )));
    }
    Ok(())
}

fn implementation_digest(root: &Path) -> Result<String, CheckFailure> {
    let sources = scan::collect(root, &[PROMPT], &["rs"], false).map_err(CheckFailure::Failed)?;
    let mut bytes = Vec::new();
    for source in sources {
        bytes.extend(source.text.as_bytes());
    }
    let directory = root.join("target/prompt-completion");
    std::fs::create_dir_all(&directory).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", directory.display()))
    })?;
    let path: PathBuf = directory.join("implementation.rs");
    std::fs::write(&path, &bytes).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", path.display()))
    })?;
    let output = Command::new("sha256sum")
        .arg(&path)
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

fn require_header(table: &Table, path: &str, expected: &str) -> Result<(), CheckFailure> {
    let header = table
        .rows
        .first()
        .map(|row| row.join("\t"))
        .unwrap_or_default();
    if header != expected {
        return Err(CheckFailure::Failed(format!(
            "{path}: header drift: {header}"
        )));
    }
    Ok(())
}

fn regex_findings(text: &str, pattern: &str) -> Result<Vec<Finding>, CheckFailure> {
    let source = scan::Source {
        path: REPLAY.to_string(),
        text: text.to_string(),
    };
    scan::regex_findings(&[source], pattern).map_err(CheckFailure::Failed)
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

fn read(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}
