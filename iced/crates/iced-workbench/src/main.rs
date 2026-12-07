fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let receipt = match args.as_slice() {
        [] => None,
        [flag, path] if flag == "--smoke" => Some(std::path::PathBuf::from(path)),
        _ => {
            eprintln!("usage: iced-workbench [--smoke RECEIPT]");
            std::process::exit(2);
        }
    };
    if let Err(error) = iced_workbench::app::run(receipt) {
        eprintln!("iced-workbench: {error}");
        std::process::exit(1);
    }
}
