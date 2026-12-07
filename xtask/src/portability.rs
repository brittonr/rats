//! Process and filesystem helpers shared by the host-portability commands.
//!
//! Policy decisions stay in `rats_verify::host_portability`; this module only reads
//! the checkout's source identity, the runner's exact target, and the toolchain
//! token bound into receipts.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Repository-relative checked receipt table.
pub const RECEIPT_TABLE_PATH: &str = "docs/generated/host-portability-matrix/receipts.tsv";

/// Documentation page named by command receipts.
pub const DOCS_PATH: &str = "docs/host-portability.md";

/// Revision and bounded source hash a receipt binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIdentity {
    /// Full Git object identity for the checkout.
    pub revision: String,
    /// Hash of the bounded source-content inputs.
    pub hash: String,
}

/// Resolves the checkout's source revision and bounded source hash.
///
/// `RATS_SOURCE_REVISION` and `RATS_SOURCE_HASH` override the process probes so
/// fixture tests and already-resolved callers can supply the same values a
/// receipt will be validated against.
pub fn source_identity(root: &Path) -> Result<SourceIdentity, String> {
    let revision = nonempty_env("RATS_SOURCE_REVISION")
        .or_else(|| command_stdout(root, "git", &["rev-parse", "HEAD"]).ok())
        .ok_or_else(|| "cannot resolve the source revision (git rev-parse HEAD)".to_string())?;
    let hash = nonempty_env("RATS_SOURCE_HASH")
        .or_else(|| {
            command_stdout(root, "bash", &["tools/host-portability-source-hash.sh"]).ok()
        })
        .ok_or_else(|| {
            "cannot resolve the bounded source hash (tools/host-portability-source-hash.sh)"
                .to_string()
        })?;
    Ok(SourceIdentity { revision, hash })
}

/// Resolves the exact target the current Rust compiler runs on.
///
/// `RATS_HOST_TARGET` overrides the probe so a fixture can exercise admission
/// without depending on the machine that happens to run the test.
pub fn host_target(root: &Path) -> Result<String, String> {
    if let Some(target) = nonempty_env("RATS_HOST_TARGET") {
        return Ok(target);
    }
    let text = command_stdout(root, "rustc", &["-vV"])?;
    text.lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(|host| host.trim().to_string())
        .filter(|host| !host.is_empty())
        .ok_or_else(|| "rustc -vV did not report a host target".to_string())
}

/// Resolves the bounded toolchain token recorded in receipts.
pub fn toolchain(root: &Path) -> Result<String, String> {
    if let Some(toolchain) = nonempty_env("RATS_TOOLCHAIN") {
        return Ok(toolchain);
    }
    let text = command_stdout(root, "rustc", &["-vV"])?;
    let release = text
        .lines()
        .find_map(|line| line.strip_prefix("release: "))
        .map(str::trim)
        .filter(|release| !release.is_empty())
        .ok_or_else(|| "rustc -vV did not report a release".to_string())?;
    let token = release
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || ".-_".contains(character) {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    Ok(format!("rustc-{token}"))
}

/// Resolves a command path argument against the repository root when relative.
#[must_use]
pub fn resolve(root: &Path, value: &str) -> PathBuf {
    let path = Path::new(value);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// Writes one generated view, creating its parent directories.
pub fn write_view(root: &Path, path: &str, bytes: &[u8]) -> Result<(), String> {
    let target = root.join(path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::write(&target, bytes).map_err(|error| format!("cannot write {}: {error}", target.display()))
}

fn nonempty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn command_stdout(root: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} exited with status {}",
            output.status.code().unwrap_or(-1)
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        Err(format!("{program} produced no output"))
    } else {
        Ok(text)
    }
}
