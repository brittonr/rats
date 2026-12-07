//! `cargo xtask hygiene`.

use super::CommandSpec as RegisteredCommand;
use crate::context::Context;
use crate::output::EX_USAGE;
use std::path::PathBuf;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "hygiene",
    description: "validate dependency direction, ambient effects, and no_std readiness",
    run,
};

fn run(context: &Context, args: &[String]) -> u8 {
    let mut metadata_file: Option<PathBuf> = None;
    let mut inventory_file: Option<PathBuf> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--metadata-file" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("hygiene: --metadata-file requires a path");
                    return EX_USAGE;
                };
                metadata_file = Some(PathBuf::from(value));
                index += 2;
            }
            "--inventory-file" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("hygiene: --inventory-file requires a path");
                    return EX_USAGE;
                };
                inventory_file = Some(PathBuf::from(value));
                index += 2;
            }
            flag => {
                eprintln!("hygiene: unknown argument: {flag}");
                eprintln!(
                    "usage: cargo xtask hygiene [--metadata-file <path>] [--inventory-file <path>]"
                );
                return EX_USAGE;
            }
        }
    }
    crate::hygiene::run(
        context.root(),
        metadata_file.as_deref(),
        inventory_file.as_deref(),
    )
}
