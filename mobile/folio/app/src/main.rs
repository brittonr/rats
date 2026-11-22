use std::path::PathBuf;

use folio_reader::{FolioReader, Message};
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
            if std::env::var_os("FOLIO_SETTINGS").is_some() {
                reader.open_settings();
            }
            let task = if let Some(address) = std::env::var_os("FOLIO_SYNC_ADDRESS")
                && let Some(address) = address.to_str()
            {
                reader.sync_address(address)
            } else {
                Task::none()
            };
            (reader, task)
        },
        FolioReader::update,
        FolioReader::view,
    )
    .title("Folio")
    .font(include_bytes!("../assets/fonts/Literata-Regular.ttf").as_slice())
    .font(include_bytes!("../assets/fonts/Literata-Bold.ttf").as_slice())
    .font(include_bytes!("../assets/fonts/Literata-Italic.ttf").as_slice())
    .font(include_bytes!("../assets/fonts/Literata-BoldItalic.ttf").as_slice())
    .theme(theme)
    .subscription(|_| {
        iced::event::listen_with(|event, _, _| match event {
            iced::Event::Window(iced::window::Event::Opened { size, .. } | iced::window::Event::Resized(size)) => {
                Some(Message::Viewport(size.width, size.height))
            }
            _ => None,
        })
    })
    .window_size((900.0, 700.0))
    .run()
}

fn theme(_state: &FolioReader) -> iced::Theme {
    iced::Theme::Dark
}
