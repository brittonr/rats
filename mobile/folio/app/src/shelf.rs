//! Compact cover grid and the two-pane library used on the inner display.

use std::path::Path;

use folio_engine::library::{Entry, SortOrder};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, image, row, rule};
use iced::{ContentFit, Element, Length};

use crate::appearance::{self as ui, Control, Palette, caption, chip, control, heading};
use crate::listening::Playback;
use crate::{FolioReader, Message};

const EDGE: f32 = 20.0;
const GAP: f32 = 16.0;
const MIN_COVER: f32 = 128.0;
const WIDE: f32 = 720.0;
const MAX_SHELF: f32 = 1120.0;

impl FolioReader {
    pub(super) fn shelf_view(&self, colors: Palette) -> Element<'_, Message> {
        let width = self.view_size().width.min(MAX_SHELF);
        let works = self.visible_works();
        let recent = if self.unread_only || !self.query.trim().is_empty() || self.source_filter.is_some() {
            None
        } else {
            works.iter().map(|(entry, _)| *entry).filter(|entry| entry.opened > 0).max_by_key(|entry| entry.opened)
        };
        let split = recent.is_some() && width >= WIDE;
        let feature_width = if split { ((width - 1.0) / 2.0).floor() } else { 0.0 };
        let shelf_width = width - feature_width - if split { 1.0 } else { 0.0 };
        let (columns, cover_width) = grid_dimensions(shelf_width);
        let count = works.len();
        let total = self.library.entries.len();
        let filtered = self.unread_only || !self.query.trim().is_empty() || self.source_filter.is_some();
        let count_label = match count {
            0 if filtered => "No matching books".to_string(),
            1 => "1 book".to_string(),
            n => format!("{n} books"),
        };
        let bar = row![
            column![heading("Folio", 32.0, colors), caption(count_label, colors)].spacing(2).width(Length::Fill),
            control(colors, Control::Quiet, "Settings").on_press(Message::ToggleSettings).padding([0, 9]),
            control(colors, Control::Primary, "Add books").on_press(Message::Import),
        ].align_y(Vertical::Center).spacing(6);

        let mut shelf = column![self.shelf_filters(colors)].spacing(18).width(Length::Fill);
        if !self.status.is_empty() {
            shelf = shelf.push(container(caption(self.status.as_str(), colors))
                .padding([10, 12]).width(Length::Fill).style(move |_| colors.card(8.0)));
        }
        if let Some(entry) = recent.filter(|_| !split) {
            shelf = shelf.push(self.resume_card(entry, None, colors));
        }
        if count == 0 {
            let (title, hint) = if total == 0 {
                ("Your shelf is empty", "Add an EPUB to start reading.")
            } else {
                ("No books match", "Try another search or change the shelf filters.")
            };
            shelf = shelf.push(container(column![heading(title, 22.0, colors), caption(hint, colors)].spacing(6))
                .padding(20).width(Length::Fill).style(move |_| colors.card(14.0)));
        } else {
            let entries = works.into_iter().filter(|(entry, _)| recent.is_none_or(|book| book.file != entry.file));
            let mut rows = column![].spacing(22).width(Length::Fill);
            let mut cards = row![].spacing(GAP);
            let mut in_row = 0;
            for (entry, copies) in entries {
                cards = cards.push(self.cover_card(entry, copies, cover_width, colors));
                in_row += 1;
                if in_row == columns {
                    rows = rows.push(cards);
                    cards = row![].spacing(GAP);
                    in_row = 0;
                }
            }
            if in_row != 0 {
                rows = rows.push(cards);
            }
            if count > usize::from(recent.is_some()) {
                shelf = shelf.push(column![heading("Your shelf", 22.0, colors), rows].spacing(12));
            }
        }

        let books = ui::scroll(container(shelf).padding([18, EDGE as u16]), colors).width(Length::Fill);
        let body: Element<'_, Message> = match recent.filter(|_| split) {
            Some(entry) => row![
                container(ui::scroll(
                    container(self.resume_card(entry, Some(feature_width), colors)).padding(EDGE), colors,
                )).width(feature_width).height(Length::Fill).style(move |_| colors.surface()),
                rule::vertical(1).style(move |_| colors.divider()),
                books,
            ].height(Length::Fill).into(),
            None => books.into(),
        };
        let mut layout = column![
            container(bar).padding([14, EDGE as u16]).width(Length::Fill),
            rule::horizontal(1).style(move |_| colors.divider()),
            body,
        ].width(Length::Fill).height(Length::Fill);
        if let Some(player) = self.shelf_player(colors) {
            layout = layout.push(rule::horizontal(1).style(move |_| colors.divider())).push(player);
        }
        container(layout).max_width(MAX_SHELF).into()
    }

    fn shelf_player(&self, colors: Palette) -> Option<Element<'_, Message>> {
        let event = &self.listening.current;
        let (status, label, transport) = match event.state {
            Playback::Loading => ("Preparing audio…", "Pause", Message::PauseListening),
            Playback::Playing => ("Now listening", "Pause", Message::PauseListening),
            Playback::Paused if event.continuation_interrupted => (
                "Audio interrupted", "Resume", Message::ResumeListening,
            ),
            Playback::Paused => (
                if event.paused_at_chapter_end { "Paused at chapter end" } else { "Narration paused" },
                "Resume", Message::ResumeListening,
            ),
            Playback::Stopped | Playback::Error => return None,
        };
        // The service's book need not be recent or match the shelf's filters.
        let entry = self.library.entry(&event.file)?;
        let title = heading(entry.display_title(), 16.0, colors).wrapping(iced::widget::text::Wrapping::WordOrGlyph);
        let details = column![caption(status, colors), container(title).max_height(40).clip(true)]
            .spacing(2).width(Length::Fill);
        Some(container(row![details,
            control(colors, Control::Outline, "Open book").on_press(Message::OpenNarration),
            control(colors, Control::Primary, label).width(82).on_press(transport),
        ].spacing(8).align_y(Vertical::Center))
            .padding([10, EDGE as u16]).width(Length::Fill).style(move |_| colors.surface()).into())
    }

    fn shelf_filters(&self, colors: Palette) -> Element<'_, Message> {
        let search_active = !self.query.trim().is_empty();
        let mut tools = row![].spacing(6);
        #[cfg(target_os = "android")]
        {
            tools = tools.push(control(colors, Control::Outline, "Search").on_press(Message::PromptSearch));
        }
        for sort in [SortOrder::Recent, SortOrder::Title, SortOrder::Author] {
            tools = tools.push(chip(colors, sort.label(), self.sort == sort, Message::Sort(sort)));
        }
        tools = tools.push(chip(colors, "Unread", self.unread_only, Message::ToggleUnread));
        let mut filters = column![].spacing(8);
        #[cfg(not(target_os = "android"))]
        {
            filters = filters.push(iced::widget::text_input("Search title or author", &self.query)
                .on_input(Message::Search).font(ui::SANS).size(15).padding(12)
                .style(move |_, status| ui::input_style(colors, status)));
        }
        filters = filters.push(tools.wrap());
        if search_active {
            filters = filters.push(row![caption(format!("Search: {}", self.query), colors).width(Length::Fill),
                control(colors, Control::Quiet, "Clear").on_press(Message::Search(String::new()))]
                .align_y(Vertical::Center).spacing(8));
        }
        if !self.library.sources.is_empty() {
            let mut sources = row![chip(colors, "All sources", self.source_filter.is_none(), Message::FilterSource(None))]
                .spacing(6);
            for source in &self.library.sources {
                sources = sources.push(chip(colors, source.name.as_str(),
                    self.source_filter.as_deref() == Some(source.tree.as_str()),
                    Message::FilterSource(Some(source.tree.clone()))));
            }
            filters = filters.push(sources.wrap());
        }
        filters.into()
    }

    fn cover_card<'a>(&self, entry: &'a Entry, copies: usize, width: f32, colors: Palette) -> Element<'a, Message> {
        let progress = entry.progress.clamp(0.0, 1.0);
        let status = if entry.opened == 0 && progress == 0.0 { "New".into() } else { format!("{:.0}%", progress * 100.0) };
        let authors = if copies > 1 {
            format!("{} · {copies} copies", entry.display_authors()).into()
        } else {
            std::borrow::Cow::Borrowed(entry.display_authors())
        };
        button(column![
            self.cover_art(entry, width, colors),
            container(heading(entry.display_title(), 15.0, colors)).max_height(43).clip(true),
            container(caption(authors, colors).wrapping(iced::widget::text::Wrapping::None)).height(19).clip(true),
            row![ui::progress(progress, colors), caption(status, colors)].align_y(Vertical::Center).spacing(8),
        ].spacing(6))
            .width(width).padding(0).clip(true)
            .style(move |_, state| colors.button(Control::Quiet, state))
            .on_press(Message::Open(entry.file.clone()))
            .into()
    }

    fn cover_art<'a>(&self, entry: &'a Entry, width: f32, colors: Palette) -> Element<'a, Message> {
        let height = (width * 1.5).round();
        let handle = entry.cover.as_deref().and_then(|name| {
            let mut covers = self.cover_handles.borrow_mut();
            if let Some(handle) = covers.get(name) {
                return handle.clone();
            }
            let handle = thumbnail(&self.library.covers_dir().join(name));
            covers.insert(name.to_owned(), handle.clone());
            handle
        });
        if let Some(handle) = handle {
            return image(handle)
                .width(width).height(height).border_radius(6).content_fit(ContentFit::Cover).into();
        }
        let cover = column![
            rule::horizontal(2).style(move |_| rule::Style { color: colors.accent, ..colors.divider() }),
            heading(entry.display_title(), 14.0, colors).align_x(Horizontal::Center),
        ].spacing(9).align_x(Horizontal::Center);
        container(cover).center_x(width).center_y(height).padding(10).clip(true)
            .style(move |_| colors.cover()).into()
    }

    fn resume_card<'a>(&self, entry: &'a Entry, pane_width: Option<f32>, colors: Palette) -> Element<'a, Message> {
        let fraction = entry.progress.clamp(0.0, 1.0);
        let label = caption("CONTINUE READING", colors).size(12);
        let title = heading(entry.display_title(), if pane_width.is_some() { 24.0 } else { 18.0 }, colors);
        let details = column![
            container(title).max_height(if pane_width.is_some() { 105 } else { 52 }).clip(true),
            container(caption(entry.display_authors(), colors)).max_height(40).clip(true),
            row![ui::progress(fraction, colors), caption(format!("{:.0}% read", fraction * 100.0), colors)]
                .align_y(Vertical::Center).spacing(9),
            control(colors, Control::Primary, "Resume").on_press(Message::Open(entry.file.clone())),
        ].spacing(7).width(Length::Fill);
        if let Some(width) = pane_width {
            let cover = (width - 72.0).min(224.0).min((self.view_size().height - 310.0).max(150.0) / 1.5);
            return container(column![label, self.cover_art(entry, cover, colors), details]
                .spacing(16).align_x(Horizontal::Center))
                .padding([14, 8]).width(Length::Fill).into();
        }
        container(column![label,
            row![self.cover_art(entry, 74.0, colors), details].spacing(14).align_y(Vertical::Center),
        ].spacing(9)).padding(14).width(Length::Fill).style(move |_| colors.card(14.0)).into()
    }
}

fn thumbnail(path: &Path) -> Option<image::Handle> {
    // GPUI and Iced both keep the original encoded cover. Decode by content
    // once, not by the suffix, and never hand damaged data to the renderer.
    let mut reader = ::image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = ::image::Limits::default();
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let art = reader.decode().ok()?;
    let art = if art.width() > 384 || art.height() > 576 {
        art.thumbnail(384, 576)
    } else {
        art
    };
    let art = art.into_rgba8();
    Some(image::Handle::from_rgba(art.width(), art.height(), art.into_raw()))
}

fn grid_dimensions(width: f32) -> (usize, f32) {
    let usable = (width - 2.0 * EDGE).max(1.0);
    let columns = ((usable + GAP) / (MIN_COVER + GAP)).floor().max(1.0) as usize;
    (columns, ((usable - GAP * (columns - 1) as f32) / columns as f32).floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_loads_stored_covers_by_content_and_ignores_damaged_art() {
        let root = crate::tests::root("cover-thumbnail");
        let reader = FolioReader::new(root.clone());
        let sample = reader.library.entry("sample.epub").unwrap();
        let path = reader.library.covers_dir().join(sample.cover.as_ref().unwrap());
        let Some(image::Handle::Rgba { width, height, .. }) = thumbnail(&path) else {
            panic!("expected a readable .cover thumbnail");
        };
        assert!(width > 0 && width <= 384 && height > 0 && height <= 576);
        std::fs::write(&path, b"damaged cover").unwrap();
        assert!(thumbnail(&path).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn two_covers_fit_on_the_fold_cover_and_beside_the_resume_pane() {
        for width in [320.0, 443.0, (852.0 - 1.0) / 2.0] {
            let (count, cover) = grid_dimensions(width);
            assert_eq!(count, 2);
            assert!(cover >= MIN_COVER);
            assert!(count as f32 * cover + (count - 1) as f32 * GAP + 2.0 * EDGE <= width);
        }
    }
}
