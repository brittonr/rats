//! Command registration seam.
//!
//! Every subcommand is a [`CommandSpec`] registered in [`COMMANDS`]. New
//! commands add a module with a `SPEC` constant and register it here; they keep
//! policy decisions in `rats-verify` and perform only parsing, process
//! execution, and receipt emission.

use crate::context::Context;

pub mod bless;
pub mod check;
pub mod hygiene;
pub mod list;
pub mod matrix;

/// One registered xtask subcommand.
#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    /// Subcommand name.
    pub name: &'static str,
    /// One-line description for `cargo xtask list`.
    pub description: &'static str,
    /// Command entry point; returns the process exit code.
    pub run: fn(&Context, &[String]) -> u8,
}

/// Every registered subcommand.
pub const COMMANDS: &[CommandSpec] = &[
    list::SPEC,
    check::SPEC,
    hygiene::SPEC,
    matrix::SPEC,
    bless::SPEC,
];

/// Looks up a command by exact name.
#[must_use]
pub fn find(name: &str) -> Option<&'static CommandSpec> {
    COMMANDS.iter().find(|command| command.name == name)
}

/// Prints the command list.
pub fn print_usage() {
    println!("Usage: cargo xtask <command> [args]");
    println!();
    println!("Commands:");
    for command in COMMANDS {
        println!("  {:<10} {}", command.name, command.description);
    }
}
