//! `cargo xtask bless [--check] [view]`.
//!
//! Registration seam for generated-view regeneration. `bless` never writes
//! host-portability receipts; those are produced only by a direct matrix run.

use super::CommandSpec as RegisteredCommand;
use crate::context::Context;
use crate::checks;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "bless",
    description: "regenerate generated views, or verify them with --check",
    run,
};

fn run(_context: &Context, _args: &[String]) -> u8 {
    checks::blocked(
        "bless",
        "run",
        "cargo xtask bless",
        "bless-policy-module-not-linked",
    )
}
