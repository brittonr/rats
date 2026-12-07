use std::process::ExitCode;

fn main() -> ExitCode {
    match iced_widgets::virtualized_table::iced_virtualized_table_receipt() {
        Ok(receipt) => {
            print!("{}", receipt.render());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Iced virtualized table receipt failed: {error:?}");
            ExitCode::FAILURE
        }
    }
}
