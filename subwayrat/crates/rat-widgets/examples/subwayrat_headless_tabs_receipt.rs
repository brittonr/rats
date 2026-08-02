use std::process::ExitCode;

fn main() -> ExitCode {
    match rat_widgets::subway_tabs_adapter_receipt() {
        Ok(receipt) => {
            print!("{}", receipt.render());
            ExitCode::SUCCESS
        }
        Err(issues) => {
            eprintln!("Subwayrat tabs receipt failed: {issues:?}");
            ExitCode::FAILURE
        }
    }
}
