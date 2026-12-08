//! Native terminal-glyph writer boundary check.
//!
//! Replaces the retired shell rail. It scanned the maintained `rat-glyph`
//! crate for host authority, required the staged preparation API, and ran the
//! package tests. This module reads the same files, applies the same
//! line-oriented rules, and runs the same package test.

use crate::checks::{Prerequisite, preflight};
use crate::output::{emit_receipt, report, run_process};
use std::path::Path;

const PROFILE: &str = "terminal-glyph-boundary";
const DOCS: &str = "docs/workspace-validation.md";
const CRATE: &str = "subwayrat/crates/rat-glyph";
const LIB: &str = "subwayrat/crates/rat-glyph/src/lib.rs";
const GENERATED: &[&str] = &[
    "docs/generated/terminal-glyph/spec-audit.tsv",
    "docs/generated/terminal-glyph/allocation-inventory.tsv",
    "docs/generated/terminal-glyph/compatibility-fixtures.tsv",
];
const REQUIRED: &[&str] = &[
    "pub fn prepare_glyph_support",
    "pub fn prepare_glyph_query",
    "pub fn prepare_glyph_registration",
    "pub fn prepare_glyph_clear",
    "pub fn write_prepared_glyph_frames",
];
const FORBIDDEN: &[&str] = &[
    "std::env",
    "var(",
    "/dev/tty",
    "OpenOptions",
    "File::open",
    "Command::new",
    "ratcore",
    "meteorite",
    "tile",
    "dioxus",
    "ratatui",
    "write_all",
    "stdout",
    "stderr",
];

/// One source line that violates the writer boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Finding {
    path: String,
    line: usize,
    token: String,
}

/// Runs the native terminal-glyph boundary check.
pub(crate) fn run(root: &Path) -> u8 {
    let mut requirements = vec![
        Prerequisite::Command("cargo"),
        Prerequisite::File("subwayrat/crates/rat-glyph/Cargo.toml"),
        Prerequisite::File(LIB),
    ];
    for path in GENERATED {
        requirements.push(Prerequisite::File(path));
    }
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "cargo xtask check terminal-glyph-boundary",
        &requirements,
    ) {
        return code;
    }

    let sources = match read_sources(&root.join(CRATE).join("src")) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                PROFILE,
                "contract",
                "cargo xtask check terminal-glyph-boundary",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{PROFILE}: {error}");
            return 1;
        }
    };
    let findings = scan_forbidden(&sources);
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{PROFILE}: {}:{}: forbidden writer-boundary token '{}'",
                finding.path, finding.line, finding.token
            );
        }
        emit_receipt(
            PROFILE,
            "contract",
            "scan the maintained rat-glyph writer source",
            "fail",
            &format!("{} writer-boundary findings", findings.len()),
            DOCS,
        );
        return 1;
    }
    let lib = std::fs::read_to_string(root.join(LIB)).unwrap_or_default();
    let missing = REQUIRED
        .iter()
        .filter(|marker| !lib.contains(**marker))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        for marker in &missing {
            eprintln!("{PROFILE}: {LIB}: missing checked API '{marker}'");
        }
        emit_receipt(
            PROFILE,
            "contract",
            "scan the maintained rat-glyph writer source",
            "fail",
            &format!("{} missing checked APIs", missing.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        PROFILE,
        "contract",
        "scan the maintained rat-glyph writer source",
        "pass",
        "-",
        DOCS,
    );

    report(
        PROFILE,
        "rat-glyph",
        "cargo test -p rat-glyph",
        run_process(
            PROFILE,
            "rat-glyph",
            root,
            "cargo",
            &["test", "-p", "rat-glyph"],
        ),
    )
}

fn read_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut sources = Vec::new();
    collect(root, root, &mut sources)?;
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(sources)
}

fn collect(
    base: &Path,
    directory: &Path,
    sources: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read entry: {error}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect(base, &path, sources)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let display = path
                .strip_prefix(base)
                .map(|relative| relative.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| path.to_string_lossy().to_string());
            let contents = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            sources.push((display, contents));
        }
    }
    Ok(())
}

fn scan_forbidden(sources: &[(String, String)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, contents) in sources {
        for (index, line) in contents.lines().enumerate() {
            if let Some(token) = FORBIDDEN.iter().find(|token| line.contains(**token)) {
                findings.push(Finding {
                    path: path.clone(),
                    line: index + 1,
                    token: (*token).to_string(),
                });
            } else if line.contains("terminal") && line.contains("open") {
                findings.push(Finding {
                    path: path.clone(),
                    line: index + 1,
                    token: "terminal.*open".to_string(),
                });
            } else if line.contains("parse") && line.contains("reply") {
                findings.push(Finding {
                    path: path.clone(),
                    line: index + 1,
                    token: "parse.*reply".to_string(),
                });
            } else if line.contains("OpenType") && line.contains("parser") {
                findings.push(Finding {
                    path: path.clone(),
                    line: index + 1,
                    token: "OpenType.*parser".to_string(),
                });
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::scan_forbidden;

    #[test]
    fn planted_host_import_fails_naming_file_and_line() {
        let sources = vec![(
            "lib.rs".to_string(),
            "fn load() {\n    let _ = std::env::var(\"HOME\");\n}\n".to_string(),
        )];
        let findings = scan_forbidden(&sources);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].path, "lib.rs");
        assert_eq!(findings[0].line, 2);
        assert_eq!(findings[0].token, "std::env");
    }

    #[test]
    fn staged_writer_without_host_authority_passes() {
        let sources = vec![(
            "lib.rs".to_string(),
            "pub fn write_prepared_glyph_frames() {}\n".to_string(),
        )];
        assert!(scan_forbidden(&sources).is_empty());
    }
}
