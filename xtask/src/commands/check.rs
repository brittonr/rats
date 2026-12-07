//! `cargo xtask check <name>...`.

use super::CommandSpec as RegisteredCommand;
use crate::checks;
use crate::context::Context;
use crate::output::EX_USAGE;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "check",
    description: "run one or more named workspace checks",
    run,
};

fn run(context: &Context, args: &[String]) -> u8 {
    if args.is_empty() {
        eprintln!(
            "usage: cargo xtask check <name>...; supported checks: {}",
            checks::supported_names_csv()
        );
        return EX_USAGE;
    }
    for name in args {
        if checks::find(name).is_none() {
            eprintln!(
                "unsupported workspace check: requested profile={name}; supported checks: {}",
                checks::supported_names_csv()
            );
            return EX_USAGE;
        }
    }
    let mut code = 0;
    for name in args {
        let next = checks::run(context.root(), name);
        if next != 0 && code == 0 {
            code = next;
        }
    }
    code
}
