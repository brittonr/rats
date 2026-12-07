//! `cargo xtask list`.

use super::{COMMANDS, CommandSpec as RegisteredCommand};
use crate::checks;
use crate::context::Context;
use crate::output::EX_USAGE;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "list",
    description: "list commands and supported check names",
    run,
};

fn run(_context: &Context, args: &[String]) -> u8 {
    if !args.is_empty() {
        eprintln!("usage: cargo xtask list");
        return EX_USAGE;
    }
    println!("commands:");
    for command in COMMANDS {
        println!("  {}\t{}", command.name, command.description);
    }
    println!();
    println!("checks:");
    for check in checks::CHECKS {
        let status = if check.ported { "ported" } else { "script" };
        println!(
            "  {}\t{}\t{}\t{}",
            check.name, check.scope, status, check.description
        );
    }
    0
}
