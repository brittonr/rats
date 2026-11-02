//! Folio's replacement reader, built on Ratcore/Iced and Folio's pure engine.
//!
//! The first slice owns the shelf and a coarse paged reader: one EPUB is bundled
//! as a sample, any EPUBs placed in `<root>/books/` are scanned, and reading
//! positions are persisted through `folio_engine::library`.

use std::path::{Path, PathBuf};

use folio_engine::book::Book;
use folio_engine::cfi;
use folio_engine::doc::{Block, Locator, TextBlock, TextKind, TextPosition};
use folio_engine::library::{Library, Theme};
use iced::widget::{button, column, container, image, row, rule, scrollable, text};
use iced::{Color, Element, Length, Padding, Task};

#[cfg(target_os = "android")]
mod android;

const PAGE_BLOCKS: usize = 5;
const BODY_SIZE: f32 = 18.0;

#[derive(Debug, Clone)]
pub enum Message {
    Open(String),
    Back,
    Next,
    Previous,
    Theme(Theme),
    Import,
}

fn theme_colors(theme: Theme) -> (Color, Color, Color) {
    match theme {
        Theme::Paper => (
            Color::from_rgb(0.98, 0.97, 0.94),
            Color::from_rgb(0.12, 0.11, 0.10),
            Color::from_rgb(0.45, 0.42, 0.38),
        ),
        Theme::Sepia => (
            Color::from_rgb(0.94, 0.88, 0.76),
            Color::from_rgb(0.24, 0.18, 0.10),
            Color::from_rgb(0.50, 0.40, 0.28),
        ),
        Theme::Night => (
            Color::from_rgb(0.09, 0.11, 0.14),
            Color::from_rgb(0.86, 0.87, 0.88),
            Color::from_rgb(0.55, 0.58, 0.62),
        ),
        Theme::Black => (
            Color::BLACK,
            Color::from_rgb(0.82, 0.83, 0.85),
            Color::from_rgb(0.42, 0.45, 0.49),
        ),
    }
}

struct OpenBook {
    file: String,
    book: Book,
    chapter: usize,
    page: usize,
    blocks: Vec<Block>,
}

pub struct FolioReader {
    root: PathBuf,
    library: Library,
    open: Option<OpenBook>,
    theme: Theme,
    status: String,
}

impl FolioReader {
    pub fn new(root: PathBuf) -> Self {
        let mut status = String::new();
        let mut library = match Library::load(&root) {
            Ok(library) => library,
            Err(error) => {
                status = format!("library unavailable: {error}");
                Library::empty(root.clone())
            }
        };
        if let Err(error) = seed_and_scan(&mut library) {
            status = format!("sample book unavailable: {error}");
        }
        let theme = library.settings.theme;
        Self {
            root,
            library,
            open: None,
            theme,
            status,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Open(file) => self.open_book(&file),
            Message::Back => {
                self.record_position();
                self.open = None;
            }
            Message::Next => self.turn(true),
            Message::Previous => self.turn(false),
            Message::Theme(theme) => {
                self.theme = theme;
                self.library.settings.theme = theme;
                let _ = self.library.save();
            }
            Message::Import => {
                self.status = "Use the Android file picker to import an EPUB.".to_string();
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let (background, foreground, muted) = theme_colors(self.theme);
        let content = match &self.open {
            Some(book) => self.reader_view(book, foreground, muted),
            None => self.shelf_view(foreground, muted),
        };
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding::from(16))
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(background)),
                text_color: Some(foreground),
                ..container::Style::default()
            })
            .into()
    }

    fn shelf_view<'a>(&'a self, foreground: Color, muted: Color) -> Element<'a, Message> {
        let mut books = column![].spacing(10);
        if self.library.entries.is_empty() {
            books = books.push(
                text("No EPUBs yet. Put books in the app's books directory.")
                    .color(muted)
                    .size(16),
            );
        }
        for entry in &self.library.entries {
            books = books.push(
                button(
                    column![
                        text(entry.display_title().to_string())
                            .size(20)
                            .color(foreground),
                        text(entry.display_authors().to_string())
                            .size(14)
                            .color(muted),
                    ]
                    .spacing(3),
                )
                .on_press(Message::Open(entry.file.clone()))
                .width(Length::Fill)
                .padding(12),
            );
        }
        column![
            text("Folio").size(34).color(foreground),
            text("Rats Iced reader · sample shelf")
                .size(14)
                .color(muted),
            button("Import EPUB").on_press(Message::Import).padding(8),
            if self.status.is_empty() {
                Element::from(rule::horizontal(1))
            } else {
                Element::from(text(self.status.clone()).size(13).color(muted))
            },
            scrollable(books).height(Length::Fill),
        ]
        .spacing(12)
        .into()
    }

    fn reader_view<'a>(
        &'a self,
        open: &'a OpenBook,
        foreground: Color,
        muted: Color,
    ) -> Element<'a, Message> {
        let pages = page_count(&open.blocks);
        let page = open.page.min(pages.saturating_sub(1));
        let start = page * PAGE_BLOCKS;
        let end = (start + PAGE_BLOCKS).min(open.blocks.len());
        let mut blocks = column![].spacing(10);
        for block in &open.blocks[start..end] {
            blocks = blocks.push(block_view(block, &open.book, foreground));
        }
        let chapter_label = open
            .book
            .toc
            .iter()
            .find(|item| item.spine == open.chapter)
            .map_or_else(
                || format!("Chapter {}", open.chapter + 1),
                |item| item.label.clone(),
            );
        let progress = (open.chapter as f32 + page as f32 / pages.max(1) as f32)
            / open.book.spine.len().max(1) as f32;
        let mut themes = row![].spacing(6);
        for theme in Theme::ALL {
            themes = themes.push(
                button(theme.label())
                    .on_press(Message::Theme(theme))
                    .padding(5),
            );
        }
        column![
            row![
                button("Library").on_press(Message::Back).padding(6),
                text(open.book.title.clone()).size(18).color(foreground),
                text(format!("{:.0}%", progress * 100.0))
                    .size(13)
                    .color(muted),
            ]
            .spacing(10),
            text(chapter_label).size(13).color(muted),
            scrollable(blocks).height(Length::Fill),
            row![
                button("Previous").on_press(Message::Previous).padding(6),
                text(format!("page {}/{}", page + 1, pages))
                    .size(13)
                    .color(muted),
                button("Next").on_press(Message::Next).padding(6),
            ]
            .spacing(10),
            themes,
        ]
        .spacing(10)
        .into()
    }

    fn open_book(&mut self, file: &str) {
        let Some(entry) = self.library.entry(file).cloned() else {
            return;
        };
        let path = self.library.book_path(file);
        match Book::open(&path) {
            Ok(book) => {
                let chapter = entry
                    .locator
                    .map(|locator| locator.spine.min(book.spine.len().saturating_sub(1)))
                    .unwrap_or(0);
                let page = entry
                    .locator
                    .map(|locator| locator.position.block / PAGE_BLOCKS)
                    .unwrap_or(0);
                match book.chapter(chapter, true) {
                    Ok(parsed) => {
                        self.open = Some(OpenBook {
                            file: file.to_string(),
                            book,
                            chapter,
                            page,
                            blocks: parsed.blocks,
                        });
                    }
                    Err(error) => self.status = format!("cannot read chapter: {error}"),
                }
            }
            Err(error) => self.status = format!("cannot open book: {error}"),
        }
    }

    fn turn(&mut self, forward: bool) {
        enum Turn {
            Page,
            Chapter(usize, usize),
        }
        let turn = {
            let Some(open) = &mut self.open else {
                return;
            };
            let pages = page_count(&open.blocks);
            if forward {
                if open.page + 1 < pages {
                    open.page += 1;
                    Turn::Page
                } else if open.chapter + 1 < open.book.spine.len() {
                    Turn::Chapter(open.chapter + 1, 0)
                } else {
                    Turn::Page
                }
            } else if open.page > 0 {
                open.page -= 1;
                Turn::Page
            } else if open.chapter > 0 {
                Turn::Chapter(open.chapter - 1, usize::MAX)
            } else {
                Turn::Page
            }
        };
        if let Turn::Chapter(chapter, page) = turn {
            self.load_chapter(chapter, page);
        }
        self.record_position();
    }

    fn load_chapter(&mut self, chapter: usize, page: usize) {
        let Some(open) = &mut self.open else {
            return;
        };
        match open.book.chapter(chapter, true) {
            Ok(parsed) => {
                let pages = page_count(&parsed.blocks);
                open.chapter = chapter;
                open.page = page.min(pages.saturating_sub(1));
                open.blocks = parsed.blocks;
            }
            Err(error) => self.status = format!("cannot read chapter: {error}"),
        }
    }

    fn record_position(&mut self) {
        let Some(open) = &self.open else {
            return;
        };
        let start = open.page * PAGE_BLOCKS;
        let locator = Locator {
            spine: open.chapter,
            position: TextPosition {
                block: start,
                offset: 0,
            },
        };
        let progress = cfi::progress(&open.book, locator);
        // The borrow ends before the mutable library call.
        let file = open.file.clone();
        self.library.record_position(&file, locator, progress);
        let _ = self.library.save();
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Opens a book in the library by file name. Used by the desktop boot hook
    /// and by the state tests; the shelf calls the same path through a message.
    pub fn open(&mut self, file: &str) {
        self.open_book(file);
    }

    /// Reconciles the shelf with `books/` after an import. The open book is
    /// left alone unless the caller opens the newly found file.
    pub fn rescan(&mut self) {
        if let Err(error) = seed_and_scan(&mut self.library) {
            self.status = format!("cannot refresh the shelf: {error}");
        }
    }
}

fn seed_and_scan(library: &mut Library) -> anyhow::Result<()> {
    let books = library.books_dir();
    std::fs::create_dir_all(&books)?;
    let sample = books.join("sample.epub");
    if !sample.exists() {
        std::fs::write(&sample, include_bytes!("../assets/sample.epub"))?;
    }
    let pending = library.scan()?;
    for (file, size) in pending {
        match Library::describe(&books, &file, size) {
            Ok((entry, _)) => library.insert(entry),
            Err(error) => log::warn!("cannot describe {file}: {error}"),
        }
    }
    library.save()?;
    Ok(())
}

fn page_count(blocks: &[Block]) -> usize {
    blocks.len().div_ceil(PAGE_BLOCKS).max(1)
}

fn block_view<'a>(block: &'a Block, book: &'a Book, foreground: Color) -> Element<'a, Message> {
    match block {
        Block::Text(TextBlock {
            text: value,
            kind,
            indent,
            ..
        }) => {
            let size = match kind {
                TextKind::Heading(1) => 27.0,
                TextKind::Heading(2) => 23.0,
                TextKind::Heading(_) => 20.0,
                TextKind::Preformatted => 15.0,
                TextKind::Body => BODY_SIZE,
            };
            let padding = Padding::from([0, u16::from(*indent) * 12]);
            container(text(value.clone()).size(size).color(foreground))
                .padding(padding)
                .width(Length::Fill)
                .into()
        }
        Block::Image(block) => match book.resource(&block.path) {
            Ok(bytes) => image(image::Handle::from_bytes(bytes))
                .width(Length::Fill)
                .height(Length::Fixed(440.0))
                .content_fit(iced::ContentFit::Contain)
                .into(),
            Err(_) => text(format!("[image: {}]", block.alt))
                .size(14)
                .color(foreground)
                .into(),
        },
        Block::Rule => rule::horizontal(1).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("folio-reader-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn seeds_the_sample_and_opens_it() {
        let root = root("sample");
        let mut reader = FolioReader::new(root.clone());
        assert_eq!(reader.library.entries.len(), 1);
        assert_eq!(
            reader.library.entries[0].display_title(),
            "The Rats Reader Sample"
        );
        assert!(root.join("library.json").exists());

        reader.open("sample.epub");
        let open = reader.open.as_ref().expect("sample opens");
        assert_eq!(open.chapter, 0);
        assert!(!open.blocks.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn next_crosses_into_the_next_chapter_and_persists_the_position() {
        let root = root("turns");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);

        let _ = reader.update(Message::Next);
        assert_eq!(
            reader.open.as_ref().unwrap().chapter,
            0,
            "the first page turns within the chapter"
        );
        assert_eq!(reader.open.as_ref().unwrap().page, 1);
        let _ = reader.update(Message::Next);
        assert_eq!(
            reader.open.as_ref().unwrap().chapter,
            0,
            "the sample has a third page"
        );
        let _ = reader.update(Message::Next);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 1);
        let saved = reader.library.entry("sample.epub").unwrap().locator;
        assert_eq!(saved.map(|locator| locator.spine), Some(1));

        let _ = reader.update(Message::Next);
        assert_eq!(
            reader.open.as_ref().unwrap().chapter,
            1,
            "the last chapter holds"
        );
        let _ = reader.update(Message::Previous);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);

        let reloaded = Library::load(&root).unwrap();
        assert_eq!(
            reloaded
                .entry("sample.epub")
                .unwrap()
                .locator
                .map(|locator| locator.spine),
            Some(0)
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn themes_do_not_disturb_the_open_book() {
        let root = root("themes");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::Theme(Theme::Paper));
        assert_eq!(reader.theme, Theme::Paper);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);
        let reloaded = Library::load(&root).unwrap();
        assert_eq!(reloaded.settings.theme, Theme::Paper);
        let _ = std::fs::remove_dir_all(root);
    }
}
