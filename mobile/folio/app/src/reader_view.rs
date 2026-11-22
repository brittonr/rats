//! Reading chrome, chapter navigation, and the responsive panel frame.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, mouse_area, opaque, row, rule, space, stack, text};
use iced::{Color, Element, Length};

use crate::appearance::{self as ui, Control, Palette, SANS, TOUCH, caption, chip, control, heading};
use crate::listening::Mode;
use crate::{FolioReader, Message, OpenBook, Page, PageSource, contrast_color, reader_progress};

const HEADER: f32 = 56.0;
const FOOTER: f32 = 128.0;
const PAGE_PADDING: f32 = 14.0;
// Leave half a padding unit between the first line and the revealed header.
const STATUS_HEIGHT: f32 = HEADER - PAGE_PADDING / 2.0;
const GUTTER: f32 = 16.0;

/// Edges of a horizontal, half-open fold in logical window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tabletop {
    pub top: f32,
    pub bottom: f32,
}

impl Tabletop {
    pub(super) fn fits(self, width: f32, height: f32) -> bool {
        // Both halves must fit useful content even in a resized window.
        width >= 480.0 && self.top >= 200.0 && self.bottom >= self.top && height - self.bottom >= 220.0
    }
}

impl FolioReader {
    pub(super) fn reading_page<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
        let ranges = self.page_ranges(&open.document.blocks);
        let pages = ranges.len();
        let step = self.page_step();
        let page = open.page.min(pages.saturating_sub(1));
        let page_end = (page + step).min(pages);
        let page_area = self.spread(open.page_source(), &ranges, page, colors);

        let page_label = |suffix| if page + 1 < page_end {
            format!("{}–{page_end} / {pages}{suffix}", page + 1)
        } else {
            format!("{} / {pages}{suffix}", page + 1)
        };
        let status_label = if self.library.settings.status_line { self.system_status.as_str() } else { "" };
        let status = container(caption(status_label, colors).size(12))
            .align_right(Length::Fill).height(STATUS_HEIGHT).align_y(Vertical::Center).padding([0, 12]);
        if let Some(fold) = self.tabletop {
            let deck = self.tabletop_deck(open, page_label(""), colors);
            return column![
                container(column![status, page_area]).width(Length::Fill).height(fold.top).clip(true),
                space().height(fold.bottom - fold.top),
                deck,
            ].width(Length::Fill).height(Length::Fill).into();
        }
        let interactive = self.is_reading();
        let rail: Element<'a, Message> = if !interactive || self.reader_controls {
            space().into()
        } else if self.listening.pick {
            self.sentence_prompt(colors)
        } else {
            iced::widget::button(caption(page_label("  ·  Controls"), colors))
                .height(TOUCH).padding([0, 12])
                .on_press(Message::ToggleReaderControls)
                .style(move |_, state| colors.button(Control::Quiet, state)).into()
        };
        let rail = container(container(rail).max_width(720).padding([0, 12]))
            .center_x(Length::Fill).height(TOUCH);
        let base = column![status, page_area, rail].width(Length::Fill).height(Length::Fill);
        #[cfg(not(target_os = "android"))]
        let base: Element<'a, Message> = if !interactive || self.listening.pick {
            base.into()
        } else {
            mouse_area(base).on_press(Message::ToggleReaderControls).into()
        };

        // The page is always the base layer, with the same bounds and widget state.
        let mut book = stack![base];
        if self.can_scrub_progress() {
            book = book.push(column![
                opaque(self.reader_header(open, colors, status_label)),
                space().height(Length::Fill),
                opaque(self.reader_footer(open, page_label(""), colors, false)),
            ]);
        }
        book.into()
    }

    fn tabletop_deck<'a>(&'a self, open: &'a OpenBook, label: String, colors: Palette) -> Element<'a, Message> {
        let panel = if self.show_settings {
            self.settings_view(colors)
        } else if self.listening.panel {
            self.audio_panel(colors)
        } else if self.show_toc {
            self.contents_view(open, colors)
        } else {
            let controls = if self.listening.pick {
                container(self.sentence_prompt(colors)).padding(16).center_y(Length::Fill).into()
            } else {
                self.reader_footer(open, label, colors, true)
            };
            column![self.reader_header(open, colors, ""), controls].height(Length::Fill).into()
        };
        container(column![
            rule::horizontal(1).style(move |_| colors.divider()),
            container(container(panel).width(Length::Fill).height(Length::Fill).max_width(744))
                .center_x(Length::Fill).height(Length::Fill),
        ]).width(Length::Fill).height(Length::Fill).clip(true).style(move |_| colors.surface()).into()
    }

    fn sentence_prompt(&self, colors: Palette) -> Element<'static, Message> {
        row![text("Tap a sentence to listen").font(SANS).size(15).width(Length::Fill),
            control(colors, Control::Outline, "Cancel").on_press(Message::Back)]
            .align_y(Vertical::Center).spacing(8).into()
    }

    fn spread<'a>(&'a self, source: PageSource<'a>, ranges: &[Page], page: usize, colors: Palette)
        -> Element<'a, Message>
    {
        let body_size = self.library.settings.font_size.clamp(14.0, 28.0);
        let ink = contrast_color(colors.ink, colors.page, self.library.settings.text_contrast);
        let mut leaves = row![].width(self.page_width());
        for offset in 0..self.page_step() {
            if offset != 0 {
                leaves = leaves.push(container(rule::vertical(1).style(move |_| colors.divider()))
                    .center_x(GUTTER).height(Length::Fill));
            }
            leaves = leaves.push(self.page_column(source, ranges.get(page + offset), body_size, ink, colors));
        }
        container(leaves.height(Length::Fill)).center_x(Length::Fill).height(Length::Fill)
            .padding([PAGE_PADDING as u16, 0]).clip(true).into()
    }

    #[cfg(target_os = "android")]
    pub(super) fn turn_preview<'a>(&'a self, target: &'a crate::TurnTarget) -> Element<'a, Message> {
        let open = self.open.as_ref().expect("preview from an open book");
        let mut source = open.page_source();
        source.spine = target.chapter;
        if let Some(document) = &target.document { source.blocks = &document.blocks; }
        let colors = Palette::for_theme(self.effective_theme());
        let page = self.spread(source, &target.pages, target.page, colors);
        let mut spread = column![space().height(STATUS_HEIGHT), page];
        let content: Element<'_, Message> = if let Some(fold) = self.tabletop {
            column![container(spread).width(Length::Fill).height(fold.top), space().height(Length::Fill)].into()
        } else {
            spread = spread.push(space().height(TOUCH));
            spread.into()
        };
        container(content)
            .width(Length::Fill).height(Length::Fill).padding(iced::Padding { bottom: crate::NAVIGATION_SPACE, ..iced::Padding::ZERO })
            .style(move |_| colors.background()).into()
    }

    fn reader_header<'a>(&'a self, open: &'a OpenBook, colors: Palette, status: &'a str) -> Element<'a, Message> {
        let title = self.library.entry(&open.file).map_or(open.book.title.as_str(), |entry| entry.display_title());
        let header = row![
            control(colors, Control::Quiet, "‹ Library").on_press(Message::CloseBook),
            container(heading(title, 16.0, colors).wrapping(iced::widget::text::Wrapping::None))
                .center_y(HEADER - 1.0).width(Length::Fill).clip(true),
        ].spacing(6).align_y(Vertical::Center);
        let header = if self.listening.mode == Mode::Browse {
            header.push(control(colors, Control::Selected, "Follow audio")
                .on_press(Message::FollowNarration))
        } else if !status.is_empty() {
            header.push(caption(status, colors).size(12))
        } else { header };
        container(column![
            container(header).padding([0, 12]).width(Length::Fill),
            rule::horizontal(1).style(move |_| colors.divider()),
        ]).height(HEADER).width(Length::Fill).style(move |_| colors.surface()).into()
    }

    fn reader_footer<'a>(&self, open: &'a OpenBook, page_label: String, colors: Palette, deck: bool)
        -> Element<'a, Message>
    {
        let position = self.display_anchor().map_or_else(Default::default, |anchor| anchor.position);
        let current = open.book.toc_entry_at(open.chapter, position.block, &open.document.anchors);
        let progress = open.progress_index().fraction(open.chapter, open.document.weight_before(position));
        let percentage = if let Some(preview) = self.progress_preview {
            format!("Jump to {:.0}%", preview * 100.0)
        } else {
            format!("{:.0}%", progress * 100.0)
        };
        let chapter_label = self.section_label(open, current);
        let nav = |label, message| control(colors, if deck { Control::Selected } else { Control::Quiet }, label)
            .on_press(message).width(if deck { 96.0 } else { TOUCH }).height(if deck { 72.0 } else { TOUCH }).padding(0);
        let tool = |label, message, kind| control(colors, kind, label)
            .on_press(message).width(Length::Fill).padding([0, 4]);
        let audio = self.audio_label();
        let actions = row![
            nav("‹ Prev", Message::Previous),
            tool("Contents", Message::ToggleToc, Control::Outline),
            tool(audio, Message::ToggleAudio, if audio == "Listen" { Control::Outline } else { Control::Selected }),
            tool("Display", Message::ToggleSettings, Control::Outline),
            nav("Next ›", Message::Next),
        ].align_y(Vertical::Center).spacing(6);
        let content = container(column![
            row![
                container(caption(chapter_label, colors).wrapping(iced::widget::text::Wrapping::None))
                    .width(Length::Fill).height(18).clip(true),
                caption(page_label, colors),
                caption(percentage, colors).color(colors.accent),
            ].height(19).align_y(Vertical::Center).spacing(12),
            reader_progress::track(progress, self.progress_preview, colors),
            actions,
        ].spacing(2)).padding([4, 12]).width(Length::Fill).max_width(720);
        if deck {
            return container(content).center_x(Length::Fill).center_y(Length::Fill).into();
        }
        container(column![rule::horizontal(1).style(move |_| colors.divider()), content]
            .align_x(Horizontal::Center).height(FOOTER).width(Length::Fill))
            .width(Length::Fill).style(move |_| colors.surface()).into()
    }

    pub(super) fn current_section(&self, open: &OpenBook) -> Option<usize> {
        if open.book.toc.is_empty() {
            return None;
        }
        let position = self.display_anchor()?.position;
        open.book.toc_entry_at(open.chapter, position.block, &open.document.anchors)
    }

    fn section_label<'a>(&self, open: &'a OpenBook, index: Option<usize>) -> std::borrow::Cow<'a, str> {
        index.and_then(|i| open.book.toc.get(i)).map_or_else(
            || format!("Chapter {}", open.chapter + 1).into(),
            |item| item.label.as_str().into(),
        )
    }

    fn contents_view<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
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
                        .on_press(Message::JumpBookmark(bookmark.locator)).width(Length::Fill),
                    control(colors, Control::Outline, "Remove").on_press(Message::RemoveBookmark(index)),
                ].spacing(6));
            }
        }
        let mut entries = column![heading("Chapters", 18.0, colors)].width(Length::Fill).spacing(8);
        let current = self.current_section(open);
        if open.book.toc.is_empty() {
            for spine in 0..open.book.spine.len() {
                entries = entries.push(chapter_row(format!("Chapter {}", spine + 1), 0, open.chapter == spine,
                    Message::Jump(spine), colors));
            }
        } else {
            for (index, item) in open.book.toc.iter().enumerate() {
                entries = entries.push(chapter_row(item.label.as_str(), item.depth, Some(index) == current,
                    Message::JumpSection(index), colors));
            }
        }
        column![
            ui::panel_header("Contents", "Done", Message::ToggleToc, colors),
            rule::horizontal(1).style(move |_| colors.divider()),
            container(column![
                caption("READING NOW", colors).color(colors.accent).size(12),
                container(heading(self.section_label(open, current), 18.0, colors)
                    .wrapping(iced::widget::text::Wrapping::None)).width(Length::Fill).clip(true),
            ].spacing(4)).padding([10, 16]).width(Length::Fill),
            rule::horizontal(1).style(move |_| colors.divider()),
            ui::scroll(container(column![
                entries,
                rule::horizontal(1).style(move |_| colors.divider()),
                marks,
            ].spacing(16)).padding(16), colors),
        ].height(Length::Fill).width(Length::Fill).into()
    }

    pub(super) fn contents_preview<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
        let size = self.view_size();
        let spread = size.width >= 720.0 && self.page_step() > 1;
        // Keep the right leaf unobscured on a spread. On a narrow window, dim the page above the sheet.
        let shade = if spread { Color::TRANSPARENT } else { Color::BLACK.scale_alpha(0.24) };
        let backdrop = mouse_area(container(space()).width(Length::Fill).height(Length::Fill)
            .style(move |_| container::Style::default().background(shade)))
            .on_press(Message::ToggleToc);
        let panel = container(self.contents_view(open, colors)).clip(true).style(move |_| colors.sheet());
        let overlay = if spread {
            let leaf = (self.page_width() - self.page_gutter()) / 2.0;
            let inset = (size.width - self.page_width()) / 2.0 + 6.0;
            container(opaque(panel.width(leaf - 12.0).height(Length::Fill)))
                .height(Length::Fill).padding(iced::Padding { left: inset, ..6.0.into() })
        } else {
            container(opaque(panel.width(Length::Fill).max_width(600).height((size.height * 0.76).min(660.0))))
                .center_x(Length::Fill).align_bottom(Length::Fill).padding(6)
        };
        stack![self.reading_page(open, colors), opaque(backdrop), overlay].into()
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
            container(opaque(panel.width((size.width / 2.0 - 12.0).clamp(344.0, 600.0)).height(Length::Fill)))
                .align_right(Length::Fill).height(Length::Fill).padding(6)
        } else {
            container(opaque(panel.width(Length::Fill).max_width(600).height((size.height * 0.76).min(660.0))))
                .center_x(Length::Fill).align_bottom(Length::Fill).padding(6)
        };
        stack![self.reading_page(open, colors), overlay].into()
    }

    pub(super) fn page_area_height(&self) -> f32 {
        let bottom = self.tabletop.map_or_else(|| self.view_size().height - TOUCH, |fold| fold.top);
        (bottom - STATUS_HEIGHT - PAGE_PADDING * 2.0).max(0.0)
    }

    pub(super) fn page_width(&self) -> f32 {
        self.view_size().width.min(if self.page_step() > 1 { 1360.0 } else { 680.0 })
    }

    pub(super) fn page_gutter(&self) -> f32 {
        if self.page_step() > 1 { GUTTER } else { 0.0 }
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn in_reader_footer(&self, y: f32) -> bool {
        let bottom = self.view_size().height;
        (self.tabletop.map_or(bottom - FOOTER, |fold| fold.bottom)..bottom).contains(&y)
    }

    #[cfg(target_os = "android")]
    pub(super) fn in_page_area(&self, y: f32) -> bool {
        self.page_band().contains(&y)
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn page_band(&self) -> std::ops::Range<f32> {
        if let Some(fold) = self.tabletop { return STATUS_HEIGHT..fold.top; }
        let (top, bottom) = if self.reader_controls && !self.listening.pick {
            (HEADER, FOOTER)
        } else {
            (STATUS_HEIGHT, TOUCH)
        };
        top..self.view_size().height - bottom
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn blank_page_tap(&self, x: f32) -> Option<Message> {
        use crate::TapZones;

        if self.listening.pick {
            return None;
        }
        let width = self.view_size().width;
        let left = x < width * 0.2;
        let right = x > width * 0.8;
        let toggle = self.tabletop.is_none().then_some(Message::ToggleReaderControls);
        if (self.reader_controls && self.tabletop.is_none()) || !(left || right) {
            return toggle;
        }
        Some(match self.tap_zones() {
            TapZones::Edges if left => Message::Previous,
            TapZones::Reversed if right => Message::Previous,
            TapZones::Edges | TapZones::BothForward | TapZones::Reversed => Message::Next,
            TapZones::Off => return toggle,
        })
    }
}

fn chapter_row<'a>(label: impl Into<std::borrow::Cow<'a, str>>, depth: usize, current: bool, jump: Message, colors: Palette)
    -> Element<'a, Message> {
    let mark = if current { "●" } else { "" };
    let kind = if current { Control::Selected } else { Control::Quiet };
    container(iced::widget::button(row![
        text(label.into()).font(SANS).size(15).width(Length::Fill),
        text(mark).font(SANS).size(13).color(colors.accent),
    ].align_y(Vertical::Center).spacing(8))
        .width(Length::Fill).padding([16, 12])
        .on_press(jump).style(move |_, status| colors.button(kind, status)))
        .padding(iced::Padding { left: depth.min(4) as f32 * 12.0, ..iced::Padding::ZERO })
        .width(Length::Fill).into()
}
