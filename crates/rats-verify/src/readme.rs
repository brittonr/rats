//! README quickstart extraction and onboarding limits.
//!
//! The parser is pure: callers read the file and execute the returned
//! commands. It fails closed on a missing quickstart, a missing shell block,
//! or more than five commands before the first maintained starter run.

/// Maximum copyable commands allowed before the first `rat-starter` run.
pub const MAX_COMMANDS_BEFORE_FIRST_RUN: usize = 5;

/// One copyable quickstart command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickstartCommand {
    /// One-based source line.
    pub line: usize,
    /// Command text without the surrounding fence.
    pub command: String,
}

/// Stable quickstart extraction failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickstartError {
    /// The README has no `## Quickstart` section.
    MissingSection,
    /// The quickstart has no fenced shell block.
    MissingBlock,
    /// The quickstart has no commands.
    Empty,
    /// The quickstart has no maintained starter run.
    MissingStarterRun,
    /// Too many commands appear before the first starter run.
    TooManyBeforeRun {
        /// Commands counted before the run.
        count: usize,
    },
}

impl std::fmt::Display for QuickstartError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingSection => formatter.write_str("README has no ## Quickstart section"),
            Self::MissingBlock => formatter.write_str("README quickstart has no fenced bash block"),
            Self::Empty => formatter.write_str("README quickstart has no commands"),
            Self::MissingStarterRun => {
                formatter.write_str("README quickstart does not run rat-starter")
            }
            Self::TooManyBeforeRun { count } => write!(
                formatter,
                "README quickstart has {count} commands before the first rat-starter run; the limit is {MAX_COMMANDS_BEFORE_FIRST_RUN}"
            ),
        }
    }
}

impl std::error::Error for QuickstartError {}

/// Extracts every command from the README quickstart section.
///
/// # Errors
///
/// Returns a stable [`QuickstartError`] when the section, shell block, command
/// list, or starter-run limit is missing or exceeded.
pub fn extract_quickstart(markdown: &str) -> Result<Vec<QuickstartCommand>, QuickstartError> {
    let mut in_section = false;
    let mut in_block = false;
    let mut saw_block = false;
    let mut commands = Vec::new();
    for (index, line) in markdown.lines().enumerate() {
        let trimmed = line.trim();
        if !in_section {
            if trimmed == "## Quickstart" {
                in_section = true;
            }
            continue;
        }
        if !in_block && trimmed.starts_with("## ") {
            break;
        }
        if !in_block && (trimmed == "```bash" || trimmed == "```sh") {
            in_block = true;
            saw_block = true;
            continue;
        }
        if in_block && trimmed == "```" {
            in_block = false;
            continue;
        }
        if !in_block || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        commands.push(QuickstartCommand {
            line: index + 1,
            command: trimmed.to_string(),
        });
    }
    if !in_section {
        return Err(QuickstartError::MissingSection);
    }
    if !saw_block {
        return Err(QuickstartError::MissingBlock);
    }
    if commands.is_empty() {
        return Err(QuickstartError::Empty);
    }
    let Some(first_run) = commands
        .iter()
        .position(|command| is_starter_run(&command.command))
    else {
        return Err(QuickstartError::MissingStarterRun);
    };
    if first_run > MAX_COMMANDS_BEFORE_FIRST_RUN {
        return Err(QuickstartError::TooManyBeforeRun { count: first_run });
    }
    Ok(commands)
}

/// Returns true when the command runs the maintained Linux starter.
#[must_use]
pub fn is_starter_run(command: &str) -> bool {
    command.contains("run -p rat-starter") || command.contains("--bin rat-starter")
}

#[cfg(test)]
mod tests {
    use super::*;

    const README: &str = "# Product\n\n## Quickstart\n\n```bash\n# comment\ngit clone example\ncd rats\ncargo run -p rat-starter\n```\n\nAfter exit:\n\n```bash\ncargo test -p rat-starter\n```\n\n## Next\n\n```bash\necho ignored\n```\n";

    #[test]
    fn extracts_every_block_until_the_next_section() {
        let commands = extract_quickstart(README).expect("quickstart");
        assert_eq!(
            commands,
            vec![
                QuickstartCommand {
                    line: 7,
                    command: "git clone example".to_string()
                },
                QuickstartCommand {
                    line: 8,
                    command: "cd rats".to_string()
                },
                QuickstartCommand {
                    line: 9,
                    command: "cargo run -p rat-starter".to_string()
                },
                QuickstartCommand {
                    line: 15,
                    command: "cargo test -p rat-starter".to_string()
                },
            ]
        );
    }

    #[test]
    fn too_many_commands_before_the_run_fail() {
        let readme = "## Quickstart\n\n```bash\na\nb\nc\nd\ne\nf\ncargo run -p rat-starter\n```\n";
        assert_eq!(
            extract_quickstart(readme),
            Err(QuickstartError::TooManyBeforeRun { count: 6 })
        );
    }

    #[test]
    fn five_commands_before_the_run_pass() {
        let readme = "## Quickstart\n\n```bash\na\nb\nc\nd\ne\ncargo run -p rat-starter\n```\n";
        assert_eq!(extract_quickstart(readme).expect("quickstart").len(), 6);
    }

    #[test]
    fn missing_section_block_and_run_fail_closed() {
        assert_eq!(
            extract_quickstart("# Empty\n"),
            Err(QuickstartError::MissingSection)
        );
        assert_eq!(
            extract_quickstart("## Quickstart\n\nNo block.\n"),
            Err(QuickstartError::MissingBlock)
        );
        assert_eq!(
            extract_quickstart("## Quickstart\n\n```bash\necho hello\n```\n"),
            Err(QuickstartError::MissingStarterRun)
        );
        assert_eq!(
            extract_quickstart("## Quickstart\n\n```bash\n# only a comment\n```\n"),
            Err(QuickstartError::Empty)
        );
    }

    #[test]
    fn starter_run_detection_accepts_both_repository_entries() {
        assert!(is_starter_run("cargo run -p rat-starter"));
        assert!(is_starter_run(
            "./subwayrat/.cargo-check.sh run -p rat-starter"
        ));
        assert!(is_starter_run("cargo run --bin rat-starter"));
        assert!(!is_starter_run("cargo test -p rat-starter"));
    }
}
