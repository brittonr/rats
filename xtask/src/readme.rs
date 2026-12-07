//! `cargo xtask check readme-quickstart`.
//!
//! Extracts every copyable command from the README quickstart and executes it
//! from the repository root. The maintained starter run is executed through
//! `script(1)` with a piped `q` so the check is non-interactive.

use crate::output::{EX_DATAERR, emit_receipt};
use rats_verify::readme::{QuickstartCommand, extract_quickstart, is_starter_run};
use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const PROFILE: &str = "readme-quickstart";
const COMMAND_DEADLINE: Duration = Duration::from_secs(900);

/// Runs the README quickstart check.
pub fn run(root: &Path) -> u8 {
    if let Err(code) = crate::checks::preflight(
        root,
        PROFILE,
        "quickstart",
        "cargo xtask check readme-quickstart",
        &[crate::checks::Prerequisite::Command("bash")],
    ) {
        return code;
    }
    let markdown = match std::fs::read_to_string(root.join("README.md")) {
        Ok(markdown) => markdown,
        Err(error) => {
            return fail(&format!("cannot read README.md: {error}"));
        }
    };
    let commands = match extract_quickstart(&markdown) {
        Ok(commands) => commands,
        Err(error) => return fail(&error.to_string()),
    };
    for command in &commands {
        if let Err(error) = run_command(root, command) {
            return fail(&error);
        }
    }
    emit_receipt(
        PROFILE,
        "quickstart",
        "cargo xtask check readme-quickstart",
        "pass",
        "-",
        "README.md",
    );
    0
}

fn fail(reason: &str) -> u8 {
    emit_receipt(
        PROFILE,
        "quickstart",
        "cargo xtask check readme-quickstart",
        "fail",
        reason,
        "README.md",
    );
    eprintln!("{PROFILE}: {reason}");
    EX_DATAERR
}

/// Executes one command, naming the command and exit status on failure.
///
/// # Errors
///
/// Returns a diagnostic naming the command and either its spawn error, exit
/// status, or deadline.
pub fn run_command(root: &Path, command: &QuickstartCommand) -> Result<(), String> {
    let mut process = if is_starter_run(&command.command) {
        let mut process = Command::new("script");
        process
            .args(["-qec", &command.command, "/dev/null"])
            .stdin(Stdio::piped());
        process
    } else {
        let mut process = Command::new("bash");
        process.arg("-c").arg(&command.command);
        process
    };
    process.current_dir(root);
    let mut child = process
        .spawn()
        .map_err(|error| format!("command `{}` failed to spawn: {error}", command.command))?;
    if is_starter_run(&command.command) {
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = stdin.write_all(b"q\n");
            let _ = stdin.flush();
        }
        let _ = child.stdin.take();
    }
    wait_with_deadline(&mut child, command)
}

fn wait_with_deadline(child: &mut Child, command: &QuickstartCommand) -> Result<(), String> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(format!(
                    "command `{}` exited with status {}",
                    command.command,
                    status.code().unwrap_or(-1)
                ));
            }
            Ok(None) if started.elapsed() >= COMMAND_DEADLINE => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "command `{}` exceeded the {}s quickstart deadline",
                    command.command,
                    COMMAND_DEADLINE.as_secs()
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                return Err(format!(
                    "command `{}` could not be waited on: {error}",
                    command.command
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(command: &str) -> QuickstartCommand {
        QuickstartCommand {
            line: 1,
            command: command.to_string(),
        }
    }

    #[test]
    fn missing_package_failure_names_the_command_and_status() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let error = run_command(
            &root,
            &command("cargo test -p rats-package-that-does-not-exist --offline"),
        )
        .expect_err("missing package must fail");
        assert!(
            error.contains("cargo test -p rats-package-that-does-not-exist"),
            "{error}"
        );
        assert!(error.contains("status 101"), "{error}");
    }

    #[test]
    fn nonstarter_commands_run_from_the_repository_root() {
        let root = std::env::temp_dir();
        run_command(&root, &command("true")).expect("true");
        let error = run_command(&root, &command("exit 7")).expect_err("exit 7");
        assert!(error.contains("`exit 7`"), "{error}");
        assert!(error.contains("status 7"), "{error}");
    }

    #[test]
    fn checked_readme_quickstart_stays_within_the_onboarding_limit() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let markdown = std::fs::read_to_string(root.join("README.md")).expect("README");
        let commands = extract_quickstart(&markdown).expect("quickstart");
        let first_run = commands
            .iter()
            .position(|command| is_starter_run(&command.command))
            .expect("starter run");
        assert!(first_run <= rats_verify::readme::MAX_COMMANDS_BEFORE_FIRST_RUN);
        assert!(
            commands
                .iter()
                .any(|command| command.command.contains("check workbench"))
        );
    }
}
