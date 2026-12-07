//! `cargo xtask matrix`.
//!
//! Registration seam for host-portability view generation. Policy and render
//! logic live in `rats-verify`; this command only parses arguments, reads and
//! writes files, and emits receipts.

use super::CommandSpec as RegisteredCommand;
use crate::context::Context;
use crate::checks;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "matrix",
    description: "generate or validate host-portability inventory and matrix views",
    run,
};

fn run(_context: &Context, _args: &[String]) -> u8 {
    checks::blocked(
        "matrix",
        "run",
        "cargo xtask matrix",
        "matrix-policy-module-not-linked",
    )
}
