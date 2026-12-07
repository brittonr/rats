//! Receipt formatting and process execution helpers.

use std::process::{Command, Stdio};

/// Exit code for usage errors.
pub const EX_USAGE: u8 = 64;
/// Exit code for data or validation errors.
pub const EX_DATAERR: u8 = 65;

/// Result of one check phase.
pub type CheckResult = Result<(), CheckFailure>;

/// Failure classification for a check phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckFailure {
    /// A package-scoped command exited nonzero.
    Failed(String),
    /// A prerequisite command is missing.
    Blocked(String),
}

impl CheckFailure {
    fn result(&self) -> &'static str {
        match self {
            Self::Failed(_) => "fail",
            Self::Blocked(_) => "blocked",
        }
    }

    fn blocker(&self) -> &str {
        match self {
            Self::Failed(reason) | Self::Blocked(reason) => reason,
        }
    }
}

/// Quotes a command string for a receipt field.
#[must_use]
pub fn shell_quote(value: &str) -> String {
    if value.is_empty() {
        return "''".to_string();
    }
    if value
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-_./:=,".contains(character))
    {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Emits the shared validation receipt line.
pub fn emit_receipt(
    profile: &str,
    scope: &str,
    command: &str,
    result: &str,
    blocker: &str,
    docs: &str,
) {
    println!(
        "validation receipt: profile={profile} scope={scope} command={} result={result} blocker={} docs={docs}",
        shell_quote(command),
        shell_quote(blocker)
    );
}

/// Runs a command in `cwd`, inheriting stdio, and returns a typed failure.
pub fn run_process(
    profile: &str,
    scope: &str,
    cwd: &std::path::Path,
    program: &str,
    args: &[&str],
) -> CheckResult {
    run_process_with_env(profile, scope, cwd, program, args, &[])
}

/// Runs a command in `cwd` with extra environment variables, inheriting stdio.
pub fn run_process_with_env(
    profile: &str,
    scope: &str,
    cwd: &std::path::Path,
    program: &str,
    args: &[&str],
    envs: &[(&str, &str)],
) -> CheckResult {
    let display = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    println!("== {profile}: {scope}: {display} ==");
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    for (key, value) in envs {
        command.env(key, value);
    }
    let status = command.status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(CheckFailure::Failed(format!(
            "command exited with status {}: {display}",
            status.code().unwrap_or(-1)
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(CheckFailure::Blocked(
            format!("missing prerequisite: {program}"),
        )),
        Err(error) => Err(CheckFailure::Failed(format!(
            "cannot run {display}: {error}"
        ))),
    }
}

/// Runs a command with captured output and returns bounded diagnostics on failure.
pub fn run_process_captured(
    profile: &str,
    scope: &str,
    cwd: &std::path::Path,
    program: &str,
    args: &[&str],
) -> CheckResult {
    let display = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    println!("== {profile}: {scope}: {display} ==");
    let output = match Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(CheckFailure::Blocked(format!(
                "missing prerequisite: {program}"
            )));
        }
        Err(error) => {
            return Err(CheckFailure::Failed(format!(
                "cannot run {display}: {error}"
            )));
        }
    };
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let summary = stderr
        .lines()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(" | ");
    Err(CheckFailure::Failed(format!(
        "command exited with status {}: {display}: {summary}",
        output.status.code().unwrap_or(-1)
    )))
}

/// Emits a receipt for one result and returns the process exit code.
pub fn report(profile: &str, scope: &str, command: &str, result: CheckResult) -> u8 {
    match result {
        Ok(()) => {
            emit_receipt(
                profile,
                scope,
                command,
                "pass",
                "-",
                "docs/workspace-validation.md",
            );
            0
        }
        Err(failure) => {
            let result_name = failure.result();
            let blocker = failure.blocker().to_string();
            emit_receipt(
                profile,
                scope,
                command,
                result_name,
                &blocker,
                "docs/workspace-validation.md",
            );
            eprintln!("{profile}: {result_name}: {blocker}");
            if matches!(failure, CheckFailure::Blocked(_)) {
                EX_DATAERR
            } else {
                1
            }
        }
    }
}
