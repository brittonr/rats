//! Reading chrome, chapter navigation, and the responsive panel frame.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, row, rule, stack, text};
use iced::{Element, Length};

use crate::appearance::{self as ui, Control, Palette, SANS, TOUCH, caption, chip, control, heading};
use crate::listening::Mode;
use crate::{FolioReader, Message, OpenBook, contrast_color};

const HEADER: f32 = 56.0;
const FOOTER: f32 = 104.0;
const PAGE_PADDING: f32 = 14.0;
const GUTTER: f32 = 16.0;

impl FolioReader {
    pub(super) fn reading_page<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
        let body_size = self.library.settings.font_size.clamp(14.0, 28.0);
        let ink = contrast_color(colors.ink, colors.page, self.library.settings.text_contrast);
        let ranges = self.page_ranges(&open.blocks);
        let pages = ranges.len();
        let step = self.page_step();
        let page = open.page.min(pages.saturating_sub(1));
        let page_end = (page + step).min(pages);
        let mut leaves = row![].width(self.page_width());
        for offset in 0..step {
            if offset != 0 {
                leaves = leaves.push(container(rule::vertical(1).style(move |_| colors.divider()))
                    .center_x(GUTTER).height(Length::Fill));
            }
            leaves = leaves.push(self.page_column(open, ranges.get(page + offset), body_size, ink, colors));
        }
        let page_area = container(leaves.height(Length::Fill))
            .center_x(Length::Fill).height(Length::Fill)
            .padding([PAGE_PADDING as u16, 0]).clip(true);

        let title = self.library.entry(&open.file).map_or(open.book.title.as_str(), |entry| entry.display_title());
        let interactive = !self.show_settings;
        let page_label = if page + 1 < page_end {
            format!("{}–{page_end} / {pages}", page + 1)
        } else {
            format!("{} / {pages}", page + 1)
        };
        let chapter_label = open.book.toc.iter().find(|item| item.spine == open.chapter)
            .map_or_else(|| format!("Chapter {}", open.chapter + 1).into(), |item| {
                std::borrow::Cow::Borrowed(item.label.as_str())
            });
        let progress = (open.chapter as f32 + page as f32 / pages.max(1) as f32)
            / open.book.spine.len().max(1) as f32;
        let header = row![
            control(colors, Control::Quiet, "‹ Library").on_press_maybe(interactive.then_some(Message::Back)),
            container(heading(title, 16.0, colors).wrapping(iced::widget::text::Wrapping::None))
                .center_y(HEADER - 1.0).width(Length::Fill).clip(true),
        ].spacing(6).align_y(Vertical::Center);
        let header = if self.listening.mode == Mode::Browse && !self.listening.pick {
            header.push(control(colors, Control::Selected, "Follow audio")
                .on_press_maybe(interactive.then_some(Message::FollowNarration)))
        } else if self.library.settings.status_line && !self.system_status.is_empty() {
            header.push(caption(self.system_status.as_str(), colors).size(12))
        } else { header };
        let actions = if self.listening.pick {
            row![text("Tap a sentence to listen").font(SANS).size(15).width(Length::Fill),
                control(colors, Control::Outline, "Cancel").on_press_maybe(interactive.then_some(Message::Back))]
                .align_y(Vertical::Center).spacing(8)
        } else {
            let nav = |label, message| control(colors, Control::Quiet, label)
                .on_press_maybe(interactive.then_some(message)).width(TOUCH).padding(0);
            let tool = |label, message, kind| control(colors, kind, label)
                .on_press_maybe(interactive.then_some(message)).width(Length::Fill).padding([0, 4]);
            let audio = self.audio_label();
            row![
                nav("‹ Prev", Message::Previous),
                tool("Contents", Message::ToggleToc, Control::Outline),
                tool(audio, Message::ToggleAudio, if audio == "Listen" { Control::Outline } else { Control::Selected }),
                tool("Display", Message::ToggleSettings, Control::Outline),
                nav("Next ›", Message::Next),
            ].align_y(Vertical::Center).spacing(6)
        };
        let footer = column![
            rule::horizontal(1).style(move |_| colors.divider()),
            container(column![
                row![
                    container(caption(chapter_label, colors).wrapping(iced::widget::text::Wrapping::None))
                        .width(Length::Fill).height(18).clip(true),
                    caption(page_label, colors),
                    caption(format!("{:.0}%", progress * 100.0), colors).color(colors.accent),
                ].height(19).align_y(Vertical::Center).spacing(12),
                ui::progress(progress, colors),
                actions,
            ].spacing(7)).padding([7, 12]).width(Length::Fill).max_width(720),
        ].align_x(Horizontal::Center).height(FOOTER).width(Length::Fill);
        column![
            container(column![
                container(header).padding([0, 12]).width(Length::Fill),
                rule::horizontal(1).style(move |_| colors.divider()),
            ]).height(HEADER).width(Length::Fill).style(move |_| colors.surface()),
            page_area,
            container(footer).width(Length::Fill).style(move |_| colors.surface()),
        ].height(Length::Fill).width(Length::Fill).into()
    }

    pub(super) fn contents_view<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
        let entry = self.library.entry(&open.file);
        let marked = self.current_locator().is_some_and(|locator| {
            entry.is_some_and(|entry| entry.bookmarks.iter().any(|bookmark| {
                bookmark.locator.spine == locator.spine && bookmark.locator.position.block == locator.position.block
            }))
        });
        let mut marks = column![
            heading("Bookmarks", 18.0, colors),
            chip(colors, if marked { "Remove this page’s mark" } else { "Mark this page" },
                marked, Message::ToggleBookmark),
        ].spacing(8);
        if let Some(entry) = entry {
            for (index, bookmark) in entry.bookmarks.iter().enumerate() {
                let spine = bookmark.locator.spine;
                let block = bookmark.locator.position.block;
                marks = marks.push(row![
                    control(colors, Control::Quiet, format!("Chapter {} · Passage {}", spine + 1, block + 1))
                        .on_press(Message::JumpBookmark(spine, block)).width(Length::Fill),
                    control(colors, Control::Outline, "Remove").on_press(Message::RemoveBookmark(index)),
                ].spacing(6));
            }
        }
        let mut entries = column![heading("Chapters", 18.0, colors)].width(Length::Fill).spacing(8);
        let current = open.book.toc.iter().rposition(|item| item.spine <= open.chapter);
        if open.book.toc.is_empty() {
            for spine in 0..open.book.spine.len() {
                entries = entries.push(chapter_row(format!("Chapter {}", spine + 1), 0, open.chapter == spine, spine, colors));
            }
        } else {
            for (index, item) in open.book.toc.iter().enumerate() {
                entries = entries.push(chapter_row(item.label.as_str(), item.depth as usize, Some(index) == current, item.spine, colors));
            }
        }
        column![
            ui::panel_header("Contents", "Done", Message::ToggleToc, colors),
            rule::horizontal(1).style(move |_| colors.divider()),
            ui::scroll(container(column![
                caption(self.current_title(), colors).size(14),
                entries,
                rule::horizontal(1).style(move |_| colors.divider()),
                marks,
            ].spacing(16)).padding(16), colors),
        ].height(Length::Fill).width(Length::Fill).into()
    }

    pub(super) fn panel_frame<'a>(&self, panel: Element<'a, Message>, colors: Palette) -> Element<'a, Message> {
        container(container(panel).max_width(620).width(Length::Fill).height(Length::Fill)
            .style(move |_| colors.surface()))
            .center_x(Length::Fill).height(Length::Fill).into()
    }

    pub(super) fn display_preview<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
        let size = self.view_size();
        let split = size.width >= 720.0 && self.page_step() > 1;
        let panel = container(self.settings_view(colors)).clip(true).style(move |_| colors.sheet());
        let overlay = if split {
            container(panel.width((size.width / 2.0 - 12.0).clamp(344.0, 600.0)).height(Length::Fill))
                .align_right(Length::Fill).height(Length::Fill).padding(6)
        } else {
            container(panel.width(Length::Fill).max_width(600).height((size.height * 0.76).min(660.0)))
                .center_x(Length::Fill).align_bottom(Length::Fill).padding(6)
        };
        stack![self.reading_page(open, colors), overlay].into()
    }

    pub(super) fn page_area_height(&self) -> f32 {
        (self.view_size().height - HEADER - FOOTER - PAGE_PADDING * 2.0).max(0.0)
    }

    pub(super) fn page_width(&self) -> f32 {
        self.view_size().width.min(if self.page_step() > 1 { 1360.0 } else { 680.0 })
    }

    pub(super) fn page_gutter(&self) -> f32 {
        if self.page_step() > 1 { GUTTER } else { 0.0 }
    }

    #[cfg(target_os = "android")]
    pub(super) fn in_page_area(&self, y: f32) -> bool {
        (HEADER..self.view_size().height - FOOTER).contains(&y)
    }
}

fn chapter_row<'a>(label: impl Into<std::borrow::Cow<'a, str>>, depth: usize, current: bool, spine: usize, colors: Palette)
    -> Element<'a, Message> {
    let mark = if current { "●" } else { "" };
    let kind = if current { Control::Selected } else { Control::Outline };
    container(iced::widget::button(row![
        text(label.into()).font(SANS).size(15).width(Length::Fill),
        text(mark).font(SANS).size(13).color(colors.accent),
    ].align_y(Vertical::Center).spacing(8))
        .width(Length::Fill).padding([14, 12])
        .on_press(Message::Jump(spine)).style(move |_, status| colors.button(kind, status)))
        .padding(iced::Padding { left: depth.min(4) as f32 * 12.0, ..iced::Padding::ZERO })
        .width(Length::Fill).into()
}
