use application_persistence_pilot::adapter::NativePersistenceAdapter;
use application_persistence_pilot::model::{LiveApplicationState, ThemeChoice, encode_live};
use std::path::PathBuf;

fn main() -> Result<(), &'static str> {
    let command = parse_args(std::env::args().skip(1))?;
    let mut adapter =
        NativePersistenceAdapter::open(&command.store).map_err(|_| "store-open-failed")?;
    if command.reset {
        let snapshot = LiveApplicationState {
            session_id: "reset-session".into(),
            theme: ThemeChoice::System,
            reduced_motion: false,
            workspaces: Vec::new(),
            external_preference: None,
            focused_part: None,
            renderer_cache_entries: 0,
            diagnostic_count: 0,
            process_handle_present: false,
        };
        let encoded = encode_live(&snapshot).map_err(|_| "snapshot-invalid")?;
        adapter.save(&encoded).map_err(|_| "store-save-failed")?;
    }
    adapter.close().map_err(|_| "store-flush-failed")?;
    Ok(())
}

struct Command {
    store: PathBuf,
    reset: bool,
}
fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, &'static str> {
    if args.next().as_deref() != Some("--store") {
        return Err("usage: --store PATH [--reset]");
    }
    let store = args.next().map(PathBuf::from).ok_or("missing-store-path")?;
    let reset = match args.next().as_deref() {
        None => false,
        Some("--reset") => true,
        Some(_) => return Err("unknown-argument"),
    };
    if args.next().is_some() {
        return Err("too-many-arguments");
    }
    Ok(Command { store, reset })
}
