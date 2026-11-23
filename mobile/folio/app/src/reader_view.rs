//! Reading chrome, chapter navigation, and the responsive panel frame.

use std::borrow::Cow;

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, mouse_area, opaque, row, rule, space, stack, text};
use iced::{Color, Element, Length};

use crate::appearance::{self as ui, Control, Palette, SANS, TOUCH, caption, chip, control, heading};
use crate::listening::Mode;
use crate::reader_pages::PageLeaf;
use crate::{FolioReader, Message, OpenBook, PageSource, Spread, contrast_color, reader_progress};

const HEADER: f32 = 56.0;
const FOOTER: f32 = 128.0;
const PAGE_PADDING: f32 = 14.0;
// Leave half a padding unit between the first line and the revealed header.
const STATUS_HEIGHT: f32 = HEADER - PAGE_PADDING / 2.0;
const GUTTER: f32 = 16.0;
const MAX_LEAF: f32 = 680.0;
const MIN_LEAF: f32 = 260.0;

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))] // Window events construct these on Android.
pub(super) enum Fold {
    Tabletop(Tabletop),
    Book(BookFold),
}

impl Fold {
    pub(super) fn fits(self, width: f32, height: f32) -> bool {
        match self {
            Self::Tabletop(fold) => fold.fits(width, height),
            Self::Book(fold) => fold.left > 0.0 && fold.right >= fold.left && fold.right < width,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BookFold {
    pub left: f32,
    pub right: f32,
}

impl BookFold {
    fn gutter(self) -> std::ops::Range<f32> {
        let inset = ((GUTTER - (self.right - self.left)) / 2.0).max(0.0);
        self.left - inset..self.right + inset
    }

    pub(super) fn allows_spread(self, width: f32) -> bool {
        let gap = self.gutter();
        gap.start.min(width - gap.end) >= MIN_LEAF
    }
}

/// Both leaves use the narrower width so the same chapter pagination applies
/// on either side of an asymmetric fold.
#[derive(Clone, Copy)]
pub(super) struct PageFrame {
    pub left: f32,
    pub leaf: f32,
    gap: f32,
}

impl PageFrame {
    fn right_leaf(self) -> f32 {
        self.left + self.leaf + self.gap
    }
}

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
        let page_area = self.spread_view(open, &open.spread, colors);
        let status_label = if self.library.settings.status_line { self.system_status.as_str() } else { "" };
        let heads = self.running_heads(open, status_label, colors);
        if let Some(fold) = self.tabletop() {
            let deck = self.tabletop_deck(open, colors);
            return column![
                container(column![heads, page_area]).width(Length::Fill).height(fold.top).clip(true),
                space().height(fold.bottom - fold.top),
                deck,
            ].width(Length::Fill).height(Length::Fill).into();
        }
        let interactive = self.is_reading();
        let rail: Element<'a, Message> = if !interactive || self.reader_controls {
            space().height(TOUCH).into()
        } else if self.listening.pick {
            container(container(self.sentence_prompt(colors)).max_width(720).padding([0, 12]))
                .center_x(Length::Fill).height(TOUCH).into()
        } else {
            self.running_feet(&open.spread, colors)
        };
        let base = column![heads, page_area, rail].width(Length::Fill).height(Length::Fill);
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
                opaque(self.reader_footer(open, colors, false)),
            ]);
        }
        book.into()
    }

    fn head_titles<'a>(&'a self, open: &'a OpenBook) -> (Cow<'a, str>, Option<Cow<'a, str>>) {
        let section = |leaf: &PageLeaf| {
            let start = leaf.locator();
            let index = open.book.toc_entry_at(start.spine, start.position.block, &leaf.layout.document.anchors);
            self.section_label(open, start.spine, index)
        };
        if let Some(right) = &open.spread.second {
            (self.book_title(open).into(), Some(section(right)))
        } else {
            (section(&open.spread.first), None)
        }
    }

    fn running_heads<'a>(&'a self, open: &'a OpenBook, status: &'a str, colors: Palette) -> Element<'a, Message> {
        let frame = self.page_frame(self.page_step());
        let margin = self.library.settings.margin.round().min(frame.leaf / 4.0);
        let (left, right) = self.head_titles(open);
        let (clock, charge) = status.split_once(" · ").unwrap_or((status, ""));
        let head = |label: Cow<'a, str>, start: &'a str, end: &'a str| {
            let title = container(caption(label, colors).wrapping(iced::widget::text::Wrapping::None))
                .center_x(Length::Fill).height(STATUS_HEIGHT).align_y(Vertical::Center).clip(true);
            let text_width = frame.leaf - margin * 2.0;
            let mut line = row![].height(STATUS_HEIGHT).align_y(Vertical::Center);
            if !start.is_empty() || !end.is_empty() {
                // Reserve equal space at both ends so the heading stays centered.
                let slot = (text_width / 4.0).min(44.0);
                line = line.push(container(caption(start, colors).size(12)).align_left(slot).clip(true));
                line = line.push(title);
                line = line.push(container(caption(end, colors).size(12)).align_right(slot).clip(true));
            } else {
                line = line.push(title);
            }
            container(line).padding([0.0, margin]).width(frame.leaf)
        };
        let heads = if let Some(right) = right {
            row![head(left, clock, ""), space().width(frame.gap), head(right, "", charge)]
        } else {
            row![head(left, clock, charge)]
        };
        container(heads).width(Length::Fill).height(STATUS_HEIGHT)
            .padding(iced::Padding { left: frame.left, ..iced::Padding::ZERO }).into()
    }

    fn running_feet(&self, spread: &Spread, colors: Palette) -> Element<'static, Message> {
        let frame = self.page_frame(self.page_step());
        let last = spread.second.as_ref().unwrap_or(&spread.first);
        let label = format!("{} / {}  ·  Controls", last.index + 1, last.layout.pages.len());
        let controls = iced::widget::button(container(caption(label, colors)
            .wrapping(iced::widget::text::Wrapping::None)).center_y(Length::Fill))
            .height(TOUCH).padding([0, 12]).on_press(Message::ToggleReaderControls)
            .style(move |_, state| colors.button(Control::Quiet, state));
        let last = container(controls).center_x(frame.leaf).height(TOUCH).clip(true);
        let feet = if spread.second.is_some() {
            let first = container(caption((spread.first.index + 1).to_string(), colors))
                .center_x(frame.leaf).center_y(TOUCH);
            row![first, space().width(frame.gap), last]
        } else {
            row![last]
        };
        container(feet).width(Length::Fill).height(TOUCH)
            .padding(iced::Padding { left: frame.left, ..iced::Padding::ZERO }).into()
    }

    fn tabletop_deck<'a>(&'a self, open: &'a OpenBook, colors: Palette) -> Element<'a, Message> {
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
                self.reader_footer(open, colors, true)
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

    fn spread_view<'a>(&'a self, open: &'a OpenBook, spread: &'a Spread, colors: Palette) -> Element<'a, Message> {
        let ink = contrast_color(colors.ink, colors.page, self.library.settings.text_contrast);
        let step = self.page_step();
        let frame = self.page_frame(step);
        let text_width = self.text_width(frame);
        let mut leaves = row![].width(frame.leaf * step as f32 + frame.gap);
        for (offset, leaf) in [Some(&spread.first), spread.second.as_ref()].into_iter().take(step).enumerate() {
            if offset != 0 {
                leaves = leaves.push(container(rule::vertical(1).style(move |_| colors.divider()))
                    .center_x(frame.gap).height(Length::Fill));
            }
            leaves = leaves.push(if let Some(leaf) = leaf {
                let blocks = &leaf.layout.document.blocks;
                let source = PageSource {
                    book: &open.book, illustrations: &open.layouts.illustrations, file: &open.file,
                    spine: leaf.spine(), blocks,
                };
                self.page_column(source, &leaf.layout.pages[leaf.index], ink, colors, text_width)
            } else {
                space().width(Length::Fill).height(Length::Fill).into()
            });
        }
        container(leaves.height(Length::Fill)).width(Length::Fill).height(Length::Fill)
            .padding(iced::Padding { top: PAGE_PADDING, bottom: PAGE_PADDING, left: frame.left, right: 0.0 })
            .clip(true).into()
    }

    #[cfg(target_os = "android")]
    pub(super) fn turn_preview<'a>(&'a self, target: &'a Spread) -> Element<'a, Message> {
        let open = self.open.as_ref().expect("preview from an open book");
        let colors = Palette::for_theme(self.effective_theme());
        let page = self.spread_view(open, target, colors);
        let mut spread = column![space().height(STATUS_HEIGHT), page];
        let content: Element<'_, Message> = if let Some(fold) = self.tabletop() {
            column![container(spread).width(Length::Fill).height(fold.top), space().height(Length::Fill)].into()
        } else {
            spread = spread.push(space().height(TOUCH));
            spread.into()
        };
        container(content)
            .width(Length::Fill).height(Length::Fill).padding(iced::Padding { bottom: crate::NAVIGATION_SPACE, ..iced::Padding::ZERO })
            .style(move |_| colors.background()).into()
    }

    fn book_title<'a>(&'a self, open: &'a OpenBook) -> &'a str {
        self.library.entry(&open.file).map_or(open.book.title.as_str(), |entry| entry.display_title())
    }

    fn reader_header<'a>(&'a self, open: &'a OpenBook, colors: Palette, status: &'a str) -> Element<'a, Message> {
        let header = row![
            control(colors, Control::Quiet, "‹ Library").on_press(Message::CloseBook),
            container(heading(self.book_title(open), 16.0, colors).wrapping(iced::widget::text::Wrapping::None))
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

    fn reader_footer<'a>(&self, open: &'a OpenBook, colors: Palette, deck: bool) -> Element<'a, Message> {
        let anchor = self.display_anchor().expect("book is open");
        let current = self.current_section(open, anchor);
        let progress = open.progress_at(anchor);
        let percentage = if let Some(preview) = self.progress_preview {
            format!("Jump to {:.0}%", preview * 100.0)
        } else {
            format!("{:.0}%", progress * 100.0)
        };
        let chapter_label = self.section_label(open, anchor.spine, current);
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
                caption(open.spread.page_label(), colors),
                caption(percentage, colors).color(colors.accent),
            ].height(19).align_y(Vertical::Center).spacing(12),
            reader_progress::track(reader_progress::TrackKind::Book, progress, self.progress_preview, colors),
            actions,
        ].spacing(2)).padding([4, 12]).width(Length::Fill).max_width(720);
        if deck {
            return container(content).center_x(Length::Fill).center_y(Length::Fill).into();
        }
        container(column![rule::horizontal(1).style(move |_| colors.divider()), content]
            .align_x(Horizontal::Center).height(FOOTER).width(Length::Fill))
            .width(Length::Fill).style(move |_| colors.surface()).into()
    }

    pub(super) fn current_section(&self, open: &OpenBook, anchor: folio_engine::doc::Locator) -> Option<usize> {
        if open.book.toc.is_empty() {
            return None;
        }
        let layout = open.spread.layout(anchor.spine)?;
        open.book.toc_entry_at(anchor.spine, anchor.position.block, &layout.document.anchors)
    }

    fn section_label<'a>(&self, open: &'a OpenBook, spine: usize, index: Option<usize>) -> Cow<'a, str> {
        index.and_then(|i| open.book.toc.get(i)).map_or_else(
            || format!("Chapter {}", spine + 1).into(),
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
        let anchor = self.display_anchor().expect("book is open");
        let current = self.current_section(open, anchor);
        if open.book.toc.is_empty() {
            for spine in 0..open.book.spine.len() {
                entries = entries.push(chapter_row(format!("Chapter {}", spine + 1), 0, anchor.spine == spine,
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
                container(heading(self.section_label(open, anchor.spine, current), 18.0, colors)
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
        let spread = self.page_step() > 1 && (self.book_fold().is_some() || size.width >= 720.0);
        // Keep the right leaf unobscured on a spread. On a narrow window, dim the page above the sheet.
        let shade = if spread { Color::TRANSPARENT } else { Color::BLACK.scale_alpha(0.24) };
        let backdrop = mouse_area(container(space()).width(Length::Fill).height(Length::Fill)
            .style(move |_| container::Style::default().background(shade)))
            .on_press(Message::ToggleToc);
        let panel = container(self.contents_view(open, colors)).clip(true).style(move |_| colors.sheet());
        let overlay = if spread {
            let frame = self.page_frame(2);
            container(opaque(panel.width(frame.leaf - 12.0).height(Length::Fill)))
                .height(Length::Fill).padding(iced::Padding { left: frame.left + 6.0, ..6.0.into() })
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
        let overlay = if self.book_fold().is_some() && self.page_step() > 1 {
            let frame = self.page_frame(2);
            let width = (frame.leaf - 12.0).min(600.0);
            let left = frame.right_leaf() + frame.leaf - width - 6.0;
            container(opaque(panel.width(width).height(Length::Fill)))
                .height(Length::Fill).padding(iced::Padding { left, ..6.0.into() })
        } else if split {
            container(opaque(panel.width((size.width / 2.0 - 12.0).clamp(344.0, 600.0)).height(Length::Fill)))
                .align_right(Length::Fill).height(Length::Fill).padding(6)
        } else {
            container(opaque(panel.width(Length::Fill).max_width(600).height((size.height * 0.76).min(660.0))))
                .center_x(Length::Fill).align_bottom(Length::Fill).padding(6)
        };
        stack![self.reading_page(open, colors), overlay].into()
    }

    pub(super) fn page_area_height(&self) -> f32 {
        let bottom = self.tabletop().map_or_else(|| self.view_size().height - TOUCH, |fold| fold.top);
        (bottom - STATUS_HEIGHT - PAGE_PADDING * 2.0).max(0.0)
    }

    pub(super) fn page_frame(&self, step: usize) -> PageFrame {
        let width = self.view_size().width;
        if let Some(fold) = self.book_fold() {
            if step == 2 {
                let gap = fold.gutter();
                let leaf = gap.start.min(width - gap.end).min(MAX_LEAF - GUTTER / 2.0);
                return PageFrame { left: gap.start - leaf, leaf, gap: gap.end - gap.start };
            } else if fold.left < fold.right {
                // A single page may cross a crease but not an opaque hinge.
                let (pane_start, pane_width) = if fold.left >= width - fold.right {
                    (0.0, fold.left)
                } else {
                    (fold.right, width - fold.right)
                };
                let leaf = pane_width.min(MAX_LEAF);
                return PageFrame { left: pane_start + (pane_width - leaf) / 2.0, leaf, gap: 0.0 };
            }
        }
        let gap = if step == 2 { GUTTER } else { 0.0 };
        let total = width.min(MAX_LEAF * step as f32);
        let leaf = (total - gap).max(0.0) / step as f32;
        PageFrame { left: (width - total) / 2.0, leaf, gap }
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn in_reader_footer(&self, y: f32) -> bool {
        let bottom = self.view_size().height;
        (self.tabletop().map_or(bottom - FOOTER, |fold| fold.bottom)..bottom).contains(&y)
    }

    #[cfg(target_os = "android")]
    pub(super) fn in_page_area(&self, y: f32) -> bool {
        self.page_band().contains(&y)
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn page_band(&self) -> std::ops::Range<f32> {
        if let Some(fold) = self.tabletop() { return STATUS_HEIGHT..fold.top; }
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
        let tabletop = self.tabletop().is_some();
        let toggle = (!tabletop).then_some(Message::ToggleReaderControls);
        if (self.reader_controls && !tabletop) || !(left || right) {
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

fn chapter_row<'a>(label: impl Into<Cow<'a, str>>, depth: usize, current: bool, jump: Message, colors: Palette)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PageMode;

    #[test]
    fn running_heads_follow_the_visible_leaf_across_a_chapter_boundary() {
        let root = crate::tests::root("running-heads");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(900.0, 1900.0, None);
        reader.open("sample.epub");
        let open = reader.open.as_ref().unwrap();
        let (left, right) = reader.head_titles(open);
        assert_eq!(left, "The Rats Reader Sample");
        assert_eq!(right.as_deref(), Some("The Next Turning"));

        let facing = open.spread.second.as_ref().unwrap().locator();
        let _ = reader.update(Message::JumpBookmark(facing));
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::ToggleReaderControls);
        reader.set_viewport(425.0, 900.0, None);
        let (head, empty) = reader.head_titles(reader.open.as_ref().unwrap());
        assert_eq!(head, "The Next Turning");
        assert_eq!(empty, None);
        assert_eq!(reader.display_anchor(), Some(facing));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn off_center_fold_separates_both_leaves_without_changing_the_saved_passage() {
        let root = crate::tests::root("book-fold");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(1050.0, 850.0, None);
        let _ = reader.update(Message::FoldAngle(Some(90.0)));
        assert_eq!(reader.page_step(), 1);
        reader.open("sample.epub");
        reader.seek_progress(0.44);
        let anchor = reader.display_anchor().unwrap();
        let saved = std::fs::read(root.join("library.json")).unwrap();

        let fold = BookFold { left: 610.0, right: 654.0 };
        reader.set_viewport(1050.0, 850.0, Some(Fold::Book(fold)));
        assert_eq!(reader.page_step(), 2);
        let frame = reader.page_frame(reader.page_step());
        assert!(frame.left > 0.0);
        assert_eq!(frame.left + frame.leaf, fold.left);
        assert_eq!(frame.right_leaf(), fold.right);
        assert_eq!(frame.right_leaf() + frame.leaf, 1050.0);
        assert_eq!(reader.display_anchor(), Some(anchor));
        reader.set_viewport(443.0, 995.0, None);
        assert_eq!(reader.display_anchor(), Some(anchor));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn one_page_avoids_an_opaque_hinge_and_a_narrow_pane_disables_the_spread() {
        let root = crate::tests::root("book-single");
        let mut reader = FolioReader::new(root.clone());
        let fold = Fold::Book(BookFold { left: 365.0, right: 395.0 });
        reader.set_viewport(840.0, 850.0, Some(fold));
        let _ = reader.update(Message::SetPageMode(PageMode::Single));
        assert_eq!(reader.page_step(), 1);
        let frame = reader.page_frame(1);
        assert_eq!((frame.left, frame.leaf), (395.0, 445.0));

        let _ = reader.update(Message::SetPageMode(PageMode::Spread));
        assert_eq!(reader.page_step(), 2);
        reader.set_viewport(590.0, 850.0, Some(fold));
        assert_eq!(reader.page_step(), 1);
        let frame = reader.page_frame(1);
        assert_eq!((frame.left, frame.leaf), (0.0, 365.0));
        std::fs::remove_dir_all(root).unwrap();
    }
}
