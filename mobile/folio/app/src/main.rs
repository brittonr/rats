use std::path::PathBuf;

use folio_reader::FolioReader;
use iced::Task;

fn main() -> iced::Result {
    let root = std::env::var_os("FOLIO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/folio-reader-root"));
    iced::application(
        move || {
            let mut reader = FolioReader::new(root.clone());
            if let Some(file) = std::env::var_os("FOLIO_OPEN")
                && let Some(file) = file.to_str()
            {
                reader.open(file);
            }
            (reader, Task::none())
        },
        FolioReader::update,
        FolioReader::view,
    )
    .title("Folio")
    .theme(theme)
    .window_size((900.0, 700.0))
    .run()
}

fn theme(_state: &FolioReader) -> iced::Theme {
    iced::Theme::Dark
}
