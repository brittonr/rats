use std::process::ExitCode;

fn main() -> ExitCode {
    match iced_widgets::tabs::iced_tabs_adapter_receipt() {
        Ok(receipt) => {
            print!("{}", receipt.render());
            ExitCode::SUCCESS
        }
        Err(issues) => {
            eprintln!("Iced tabs receipt failed: {issues:?}");
            ExitCode::FAILURE
        }
    }
}
