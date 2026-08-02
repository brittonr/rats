use std::process::ExitCode;

fn main() -> ExitCode {
    match met_widgets::meteorite_tabs_adapter_receipt() {
        Ok(receipt) => {
            print!("{}", receipt.render());
            ExitCode::SUCCESS
        }
        Err(issues) => {
            eprintln!("Meteorite tabs receipt failed: {issues:?}");
            ExitCode::FAILURE
        }
    }
}
