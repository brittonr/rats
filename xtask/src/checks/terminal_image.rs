//! Native terminal image admission, protocol, and writer boundary check.
//!
//! Replaces the retired terminal-image shell rail. It validates the checked
//! dependency/allocation/limit/corpus/compatibility inventories, the pinned
//! codec dependencies, the finite preparation and explicit writer contract,
//! and regenerates the checked receipt from the maintained sources.

use super::format::{NIGHTLY_RUSTFMT_BLOCKER, nightly_rustfmt};
use super::native::read_full_metadata;
use super::scan::{self, Finding, Source};
use super::{Prerequisite, blocked_requirement, preflight};
use crate::output::{CheckFailure, report, run_process, run_process_with_env};
use std::path::{Path, PathBuf};

const PROFILE: &str = "terminal-image-boundary";
const CRATE: &str = "subwayrat/crates/rat-image";
const GENERATED: &str = "docs/generated/terminal-image";
const EVIDENCE: &str = "docs/generated/terminal-image/receipt.txt";

const CONTENT_SCAN: &str = r"load_from_memory|stdout\(|Command::|TcpStream|UdpSocket|tokio|async_std|smol::|thread::spawn|std::env::|OpenOptions|/dev/tty";
const PREPARATION_SCAN: &str = r"OpenOptions|/dev/tty|std::env|write_prepared_terminal_image";
const AUTHORITY_SCAN: &str = r"tile[_-]|Tile|ratcore";

const REQUIRED_API: &[&str] = &[
    "pub fn prepare_terminal_image",
    "pub fn write_prepared_terminal_image",
    "pub struct TerminalImageLimits",
    "pub enum TerminalImageErrorCode",
    "pub struct PreparedTerminalImage",
];

const IMAGE_DEPENDENCY: &str = r#"image = { version = "0.25", default-features = false, features = ["png", "jpeg", "gif", "webp"] }"#;

/// One checked TSV inventory: header width, data-row bounds, and required fields.
struct Inventory {
    path: &'static str,
    columns: usize,
    rows: Rows,
    required: &'static [usize],
}

#[derive(Clone, Copy)]
enum Rows {
    Exact(usize),
    AtLeast(usize),
}

const INVENTORIES: &[Inventory] = &[
    Inventory {
        path: "dependency-audit.tsv",
        columns: 8,
        rows: Rows::Exact(5),
        required: &[0, 1, 3, 6, 7],
    },
    Inventory {
        path: "allocation-inventory.tsv",
        columns: 5,
        rows: Rows::AtLeast(16),
        required: &[0, 1, 2, 3, 4],
    },
    Inventory {
        path: "limits.tsv",
        columns: 4,
        rows: Rows::Exact(14),
        required: &[0, 1, 2, 3],
    },
    Inventory {
        path: "corpus.tsv",
        columns: 5,
        rows: Rows::AtLeast(15),
        required: &[0, 1, 2, 3, 4],
    },
    Inventory {
        path: "compatibility.tsv",
        columns: 5,
        rows: Rows::Exact(11),
        required: &[0, 1, 2, 3, 4],
    },
];

/// Runs the native terminal image boundary check.
pub(crate) fn run(root: &Path) -> u8 {
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("subwayrat/crates/rat-image/Cargo.toml"),
        Prerequisite::File(EVIDENCE),
        Prerequisite::File("docs/generated/terminal-image/dependency-audit.tsv"),
        Prerequisite::File("docs/generated/terminal-image/allocation-inventory.tsv"),
        Prerequisite::File("docs/generated/terminal-image/limits.tsv"),
        Prerequisite::File("docs/generated/terminal-image/corpus.tsv"),
        Prerequisite::File("docs/generated/terminal-image/compatibility.tsv"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt -p rat-image -- --check",
        &requirements,
    ) {
        return code;
    }
    let Some(rustfmt) = nightly_rustfmt() else {
        return blocked_requirement(
            PROFILE,
            "format",
            "cargo fmt -p rat-image -- --check",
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
        &["fmt", "-p", "rat-image", "--", "--check"],
        &[("RUSTFMT", rustfmt.as_str())],
    );
    let code = report(
        PROFILE,
        "format",
        "cargo fmt -p rat-image -- --check",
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
        &["test", "--locked", "-p", "rat-image"],
    );
    let code = report(PROFILE, "tests", "cargo test --locked -p rat-image", tests);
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
            "rat-image",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );
    let code = report(
        PROFILE,
        "clippy",
        "cargo clippy --locked -p rat-image --all-targets -- -D warnings",
        clippy,
    );
    if code != 0 {
        return code;
    }
    report(
        PROFILE,
        "contract",
        "validate terminal image admission, protocols, writers, dependencies, and checked receipt",
        verify(root),
    )
}

fn verify(root: &Path) -> Result<(), CheckFailure> {
    for inventory in INVENTORIES {
        validate_inventory(root, inventory)?;
    }
    validate_dependency(root)?;
    check_content_edges(root)?;
    check_preparation_edges(root)?;
    check_authority(root)?;
    check_required_api(root)?;
    check_metadata(root)?;
    compare_receipt(root)
}

fn validate_inventory(root: &Path, inventory: &Inventory) -> Result<(), CheckFailure> {
    let relative = format!("{GENERATED}/{}", inventory.path);
    let text = std::fs::read_to_string(root.join(&relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| CheckFailure::Failed(format!("{relative} has no header")))?;
    if header.split('\t').count() != inventory.columns {
        return Err(CheckFailure::Failed(format!(
            "{relative}: header must have {} columns",
            inventory.columns
        )));
    }
    let mut rows = 0usize;
    let mut seen = std::collections::BTreeSet::new();
    for (index, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != inventory.columns {
            return Err(CheckFailure::Failed(format!(
                "{relative}:{}: expected {} columns, found {}",
                index + 2,
                inventory.columns,
                fields.len()
            )));
        }
        for field in inventory.required {
            if fields[*field].is_empty() {
                return Err(CheckFailure::Failed(format!(
                    "{relative}:{}: required field {} is empty",
                    index + 2,
                    field + 1
                )));
            }
        }
        if !seen.insert(fields[0]) {
            return Err(CheckFailure::Failed(format!(
                "{relative}:{}: duplicate inventory identity: {}",
                index + 2,
                fields[0]
            )));
        }
        rows += 1;
    }
    let valid = match inventory.rows {
        Rows::Exact(expected) => rows == expected,
        Rows::AtLeast(minimum) => rows >= minimum,
    };
    if !valid {
        return Err(CheckFailure::Failed(format!(
            "{relative}: inventory row count changed: found {rows}"
        )));
    }
    Ok(())
}

fn read_relative(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}

fn validate_dependency(root: &Path) -> Result<(), CheckFailure> {
    let manifest = read_relative(root, &format!("{CRATE}/Cargo.toml"))?;
    if !manifest.contains(IMAGE_DEPENDENCY) {
        return Err(CheckFailure::Failed(
            "rat-image image dependency is not the pinned bounded-feature declaration".to_string(),
        ));
    }
    let lock = read_relative(root, "Cargo.lock")?;
    for (package, version) in [("image", "0.25.10"), ("base64", "0.23.1")] {
        if !lock_contains(&lock, package, version) {
            return Err(CheckFailure::Failed(format!(
                "Cargo.lock does not pin {package} {version}"
            )));
        }
    }
    Ok(())
}

fn lock_contains(lock: &str, package: &str, version: &str) -> bool {
    let marker = format!(r#"name = "{package}""#);
    let version = format!(r#"version = "{version}""#);
    let lines = lock.lines().collect::<Vec<_>>();
    lines.iter().enumerate().any(|(index, line)| {
        if line.trim() != marker {
            return false;
        }
        let end = lines.len().min(index + 5);
        let start = (index + 1).min(end);
        lines[start..end]
            .iter()
            .any(|candidate| candidate.trim() == version)
    })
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

fn check_content_edges(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[&format!("{CRATE}/src")])?;
    let findings = scan::regex_findings(&sources, CONTENT_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "unbounded decode, ambient acquisition, stdout fallback, process/network, or async path found",
        );
    }
    Ok(())
}

fn check_preparation_edges(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(
        root,
        &[
            &format!("{CRATE}/src/kitty.rs"),
            &format!("{CRATE}/src/sixel.rs"),
            &format!("{CRATE}/src/placeholder.rs"),
        ],
    )?;
    let findings =
        scan::regex_findings(&sources, PREPARATION_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "protocol preparation regained an ambient/effect edge",
        );
    }
    Ok(())
}

fn check_authority(root: &Path) -> Result<(), CheckFailure> {
    let mut sources = sources(root, &[&format!("{CRATE}/src")])?;
    sources.push(Source {
        path: format!("{CRATE}/Cargo.toml"),
        text: read_relative(root, &format!("{CRATE}/Cargo.toml"))?,
    });
    let findings = scan::regex_findings(&sources, AUTHORITY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "downstream or Ratcore authority leaked into rat-image",
        );
    }
    Ok(())
}

fn check_required_api(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, &[&format!("{CRATE}/src/boundary")])?;
    let text = sources
        .iter()
        .map(|source| source.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    for required in REQUIRED_API {
        if !text.contains(required) {
            return Err(CheckFailure::Failed(format!(
                "missing checked terminal image API: {required}"
            )));
        }
    }
    Ok(())
}

fn check_metadata(root: &Path) -> Result<(), CheckFailure> {
    let metadata = read_full_metadata(root).map_err(CheckFailure::Failed)?;
    let packages = metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| CheckFailure::Failed("metadata has no packages array".to_string()))?;
    let package = packages
        .iter()
        .find(|package| {
            package.get("name").and_then(serde_json::Value::as_str) == Some("rat-image")
        })
        .ok_or_else(|| CheckFailure::Failed("metadata has no rat-image package".to_string()))?;
    let mut dependencies = package
        .get("dependencies")
        .and_then(serde_json::Value::as_array)
        .map(|dependencies| {
            dependencies
                .iter()
                .filter_map(|dependency| dependency.get("name").and_then(serde_json::Value::as_str))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    dependencies.sort();
    if dependencies != ["base64", "image"] {
        return Err(CheckFailure::Failed(format!(
            "rat-image dependency drift: {}",
            dependencies.join(",")
        )));
    }
    Ok(())
}

fn scratch_target(root: &Path) -> Result<PathBuf, CheckFailure> {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(value) if !value.is_empty() => PathBuf::from(value).join("terminal-image-boundary"),
        _ => root.join("target/terminal-image-boundary"),
    };
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    Ok(target)
}

fn compare_receipt(root: &Path) -> Result<(), CheckFailure> {
    let target = scratch_target(root)?;
    let mut receipt = String::from(
        "schema=terminal-image-boundary-v1\n\
         package=rat-image\n\
         image=0.25.10\n\
         base64=0.23.1\n\
         formats=png,jpeg,gif,webp\n\
         preparation=bounded-staged-before-effect\n\
         writer=explicit-exact-partial-reporting\n\
         legacy=ambient-wrapper-removed\n\
         acquisition=caller-supplied-protocol-facts-and-writer\n\
         claim=finite-library-contract-only\n",
    );
    for inventory in INVENTORIES {
        let name = inventory.path.trim_end_matches(".tsv");
        let relative = format!("{GENERATED}/{}", inventory.path);
        let digest = scan::sha256_hex(root, &relative).map_err(CheckFailure::Failed)?;
        receipt.push_str(&format!("{name}_sha256={digest}\n"));
    }
    let source_digest = source_digest(root, &target)?;
    receipt.push_str(&format!("source_sha256={source_digest}\n"));
    let checked = read_relative(root, EVIDENCE)?;
    if checked != receipt {
        return Err(CheckFailure::Failed(format!(
            "checked terminal image receipt differs from the regenerated artifacts ({EVIDENCE})"
        )));
    }
    Ok(())
}

fn source_digest(root: &Path, target: &Path) -> Result<String, CheckFailure> {
    let relative_root = format!("{CRATE}/src");
    let mut files = Vec::new();
    collect_files(&root.join(&relative_root), &relative_root, &mut files)
        .map_err(CheckFailure::Failed)?;
    files.sort();
    let mut listing = String::new();
    for relative in &files {
        let digest = scan::sha256_hex(root, relative).map_err(CheckFailure::Failed)?;
        listing.push_str(&format!("{digest}  {relative}\n"));
    }
    let listing_path = target.join("source-listing.txt");
    std::fs::write(&listing_path, &listing).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", listing_path.display()))
    })?;
    let output = std::process::Command::new("sha256sum")
        .arg(&listing_path)
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run sha256sum: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(
            "sha256sum failed for the rat-image source listing".to_string(),
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| CheckFailure::Failed("sha256sum produced no source digest".to_string()))
}

fn collect_files(absolute: &Path, relative: &str, files: &mut Vec<String>) -> Result<(), String> {
    let mut entries = std::fs::read_dir(absolute)
        .map_err(|error| format!("cannot read {}: {error}", absolute.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()
        .map_err(|error| format!("cannot read {}: {error}", absolute.display()))?;
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("non-UTF-8 path under {}", absolute.display()))?;
        let child = format!("{relative}/{name}");
        if path.is_dir() {
            collect_files(&path, &child, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(child);
        }
    }
    Ok(())
}
