//! Repository automation entry point.
//!
//! Run through the workspace alias: `cargo xtask <command>`.

mod checks;
mod commands;
mod context;
mod downstream;
mod hygiene;
mod output;
mod portability;
mod publication;
mod readme;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let Some(name) = args.first() else {
        commands::print_usage();
        return ExitCode::from(output::EX_USAGE);
    };
    if matches!(name.as_str(), "help" | "-h" | "--help") {
        commands::print_usage();
        return ExitCode::SUCCESS;
    }
    let Some(command) = commands::find(name) else {
        eprintln!("unsupported xtask command: {name}");
        commands::print_usage();
        return ExitCode::from(output::EX_USAGE);
    };
    let Some(context) = context::Context::discover() else {
        eprintln!("cannot locate the Rats workspace root; set RATS_ROOT");
        return ExitCode::from(output::EX_DATAERR);
    };
    ExitCode::from((command.run)(&context, &args[1..]))
}
