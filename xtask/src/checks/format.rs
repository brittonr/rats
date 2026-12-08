//! Formatter discovery for packages that use unstable rustfmt options.
//!
//! `meteorite/rustfmt.toml` enables nightly-only options, so `cargo fmt` must
//! run with a nightly-capable `rustfmt`. This module locates one without
//! hard-coding a toolchain path: an explicit `RUSTFMT` override wins, then a
//! nightly `rustfmt` on `PATH`, then the installed rustup toolchains.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Typed prerequisite named when no nightly formatter can be found.
pub(crate) const NIGHTLY_RUSTFMT_BLOCKER: &str = "missing-prerequisite:command:rustfmt-nightly";

/// Returns a `rustfmt` executable whose version names a nightly release.
pub(crate) fn nightly_rustfmt() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(override_path) = std::env::var_os("RUSTFMT") {
        candidates.push(PathBuf::from(override_path));
    }
    if let Some(path) = command_on_path("rustfmt") {
        candidates.push(path);
    }
    if let Some(home) = std::env::var_os("HOME") {
        let toolchains = PathBuf::from(home).join(".rustup").join("toolchains");
        if let Ok(entries) = std::fs::read_dir(toolchains) {
            let mut installed = entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path().join("bin").join("rustfmt"))
                .filter(|path| path.is_file())
                .collect::<Vec<_>>();
            installed.sort();
            candidates.extend(installed);
        }
    }
    candidates.into_iter().find(|path| is_nightly(path))
}

fn command_on_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

fn is_nightly(path: &Path) -> bool {
    let Ok(mut child) = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return false;
                }
                let Ok(output) = child.wait_with_output() else {
                    return false;
                };
                return String::from_utf8_lossy(&output.stdout).contains("nightly");
            }
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_nightly;

    #[test]
    fn missing_formatter_is_not_nightly() {
        assert!(!is_nightly(std::path::Path::new(
            "/nonexistent/rustfmt-for-rats-xtask"
        )));
    }
}
