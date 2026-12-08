//! Shared line-oriented source scanning for native check ports.
//!
//! Each port replaces `rg -n`/`rg -q` calls from a retired shell rail. The
//! helpers here read the same files, apply the same Rust-regex pattern or
//! literal token, and report one finding per matching line with a
//! repository-relative path.

use regex::Regex;
use std::path::{Path, PathBuf};

/// One scanned file keyed by its repository-relative path.
pub(crate) struct Source {
    /// Repository-relative display path.
    pub path: String,
    /// Full file contents.
    pub text: String,
}

/// One matching line in a scanned file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    /// Repository-relative path of the file.
    pub path: String,
    /// One-based line number.
    pub line: usize,
    /// Matched token.
    pub token: String,
}

/// Reads one repository-relative file.
pub(crate) fn read_source(root: &Path, relative: &str) -> Result<Source, String> {
    let text = std::fs::read_to_string(root.join(relative))
        .map_err(|error| format!("cannot read {relative}: {error}"))?;
    Ok(Source {
        path: relative.to_string(),
        text,
    })
}

/// Reads files and directories (recursively) as `rg` would.
///
/// Directory entries are filtered to `extensions`. `exclude_tests` mirrors
/// `--glob '!**/tests.rs'`.
pub(crate) fn collect(
    root: &Path,
    paths: &[&str],
    extensions: &[&str],
    exclude_tests: bool,
) -> Result<Vec<Source>, String> {
    let mut sources = Vec::new();
    for relative in paths {
        let path = root.join(relative);
        let metadata = std::fs::metadata(&path)
            .map_err(|error| format!("cannot read {relative}: {error}"))?;
        if metadata.is_dir() {
            collect_dir(root, &path, extensions, exclude_tests, &mut sources)?;
        } else {
            sources.push(read_source(root, relative)?);
        }
    }
    sources.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(sources)
}

fn collect_dir(
    root: &Path,
    directory: &Path,
    extensions: &[&str],
    exclude_tests: bool,
    sources: &mut Vec<Source>,
) -> Result<(), String> {
    let mut entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<PathBuf>, std::io::Error>>()
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_dir(root, &path, extensions, exclude_tests, sources)?;
            continue;
        }
        let extension = path.extension().and_then(|extension| extension.to_str());
        if !extension.is_some_and(|extension| extensions.contains(&extension)) {
            continue;
        }
        if exclude_tests && path.file_name().is_some_and(|name| name == "tests.rs") {
            continue;
        }
        let display = path
            .strip_prefix(root)
            .map(|relative| relative.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| path.to_string_lossy().to_string());
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        sources.push(Source {
            path: display,
            text,
        });
    }
    Ok(())
}

/// Applies one regex per line and returns every matching line.
pub(crate) fn regex_findings(sources: &[Source], pattern: &str) -> Result<Vec<Finding>, String> {
    let regex =
        Regex::new(pattern).map_err(|error| format!("invalid scan pattern {pattern}: {error}"))?;
    Ok(findings(sources, |line| {
        regex
            .find(line)
            .map(|matched| matched.as_str().to_string())
    }))
}

/// Applies one literal token per line and returns every matching line.
pub(crate) fn literal_findings(sources: &[Source], token: &str) -> Vec<Finding> {
    findings(sources, |line| {
        line.contains(token).then(|| token.to_string())
    })
}

fn findings(sources: &[Source], mut match_line: impl FnMut(&str) -> Option<String>) -> Vec<Finding> {
    let mut found = Vec::new();
    for source in sources {
        for (index, line) in source.text.lines().enumerate() {
            if let Some(token) = match_line(line) {
                found.push(Finding {
                    path: source.path.clone(),
                    line: index + 1,
                    token,
                });
            }
        }
    }
    found
}

/// Computes the lowercase SHA-256 digest of one repository-relative file.
pub(crate) fn sha256_hex(root: &Path, relative: &str) -> Result<String, String> {
    let output = std::process::Command::new("sha256sum")
        .arg(relative)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run sha256sum for {relative}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "sha256sum failed for {relative}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| format!("sha256sum produced no digest for {relative}"))
}

#[cfg(test)]
mod tests {
    use super::{Source, literal_findings, regex_findings};

    fn source(path: &str, text: &str) -> Source {
        Source {
            path: path.to_string(),
            text: text.to_string(),
        }
    }

    #[test]
    fn regex_findings_name_file_and_line() {
        let sources = vec![source(
            "ratcore/src/probe.rs",
            "fn clean() {}\nfn dirty() { std::fs::read_to_string(\"x\"); }\n",
        )];
        let findings = regex_findings(&sources, r"std::fs::").expect("pattern");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "ratcore/src/probe.rs");
        assert_eq!(findings[0].line, 2);
    }

    #[test]
    fn literal_findings_match_every_occurrence_line() {
        let sources = vec![source("a.rs", "alpha\nbeta alpha\n")];
        let findings = literal_findings(&sources, "alpha");
        assert_eq!(findings.len(), 2);
    }
}
