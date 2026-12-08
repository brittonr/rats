//! Prints the mounted Iced offscreen family receipts for checking.
//!
//! Every run rebuilds all six receipts from the production adapters on the
//! tiny-skia `HeadlessSurface`. Each block starts with a `receipt=<path>` line,
//! followed by the exact checked artifact bytes. `tools/check-iced-mounted-family-receipts.sh`
//! splits and compares them; its `write` mode is the explicit reviewed
//! re-baseline. The example itself has no filesystem, environment, or argument
//! input, so the host-portability effect scan stays clean.

use std::process::ExitCode;

use iced_widgets::mounted_family::iced_mounted_family_receipts;
use ratcore::headless_components::known_mounted_family_iced_receipt_artifacts;

fn main() -> ExitCode {
    let receipts = match iced_mounted_family_receipts() {
        Ok(receipts) => receipts,
        Err(failure) => {
            eprintln!(
                "mounted Iced receipt failed: family={} code={}",
                failure.family.label(),
                failure.code,
            );
            return ExitCode::FAILURE;
        }
    };
    for artifact in known_mounted_family_iced_receipt_artifacts() {
        let Some(receipt) = receipts
            .iter()
            .find(|receipt| receipt.family == artifact.family)
        else {
            eprintln!("mounted Iced receipt missing: {}", artifact.receipt);
            return ExitCode::FAILURE;
        };
        println!("receipt={}", artifact.path);
        print!("{}", receipt.render());
    }
    ExitCode::SUCCESS
}
