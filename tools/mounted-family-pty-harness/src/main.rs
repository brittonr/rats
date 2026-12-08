//! Real-PTY mounted receipts for the Core 10 families on Subwayrat.
//!
//! Every fixture drives one production terminal adapter through crossterm
//! physical keys and paints accepted frames inside the alternate screen. A run
//! publishes a bounded receipt only after the fixture's final facts validate.

use std::fs;
use std::io::{self, IsTerminal as _};
use std::path::Path;

mod command_palette;
mod date_time;
mod dialog;
mod harness;
mod listbox;
mod menu;
mod notifications;
mod split_pane;
mod tree;

fn main() {
    if let Err(code) = run() {
        eprintln!("mounted family PTY harness failed: {code}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), &'static str> {
    let mut args = std::env::args_os();
    let _program = args.next();
    let mode = args.next().ok_or("usage")?;
    if mode == "--self-test" {
        if args.next().is_some() {
            return Err("usage");
        }
        return self_test();
    }
    if mode != "--fixture" {
        return Err("usage");
    }
    let family = args.next().ok_or("usage")?;
    let output = args.next().ok_or("usage")?;
    if args.next().is_some() {
        return Err("usage");
    }
    let family = family.to_str().ok_or("usage")?;
    let output = Path::new(&output);
    if output.exists() {
        fs::remove_file(output).map_err(|_| "stale-receipt-remove")?;
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("not-a-pty");
    }
    let receipt = match family {
        "dialog" => dialog::run()?,
        "menu" => menu::run()?,
        "listbox" => listbox::run()?,
        "command-palette" => command_palette::run()?,
        "tree" => tree::run()?,
        "notifications" => notifications::run()?,
        "split-pane" => split_pane::run()?,
        "date-time" => date_time::run()?,
        _ => return Err("unknown-family"),
    };
    let pending = output.with_extension("pending");
    fs::write(&pending, receipt.render()).map_err(|_| "receipt-write")?;
    fs::rename(pending, output).map_err(|_| "receipt-publish")
}

fn self_test() -> Result<(), &'static str> {
    dialog::self_test()?;
    menu::self_test()?;
    listbox::self_test()?;
    command_palette::self_test()?;
    tree::self_test()?;
    notifications::self_test()?;
    split_pane::self_test()?;
    date_time::self_test()
}
