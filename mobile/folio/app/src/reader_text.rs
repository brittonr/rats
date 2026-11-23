//! Text geometry shared by pagination and the rich-text widget.

use std::borrow::Cow;
use std::ops::Range;

use folio_engine::doc::{Align, InlineStyle, Span as BookSpan, TextBlock, TextKind};
use folio_engine::library::Settings;
use hyphenation::Standard;
use iced::advanced::graphics::text::paragraph::Paragraph;
use iced::advanced::text::{Alignment, LineHeight, Paragraph as _, Shaping, Span, Text, Wrapping};
use iced::alignment::Vertical;
use iced::font::{Style, Weight};
use iced::{Font, Padding, Pixels, Size};

use crate::{BODY_SIZE, hyphenate, reader_font_for};

pub(super) struct StyledText<'a> {
    block: &'a TextBlock,
    indent_first: bool,
    pub(super) padding: Padding,
    pub(super) spec: Text<()>,
}

pub(super) struct Fragment {
    pub(super) end: usize,
    pub(super) height: f32,
    // Offsets in the displayed text (including the list/indent prefix), not EPUB offsets.
    pub(super) hyphens: Vec<usize>,
}

impl<'a> StyledText<'a> {
    pub(super) fn new(block: &'a TextBlock, settings: &Settings, width: f32) -> Self {
        let body = settings.font_size.clamp(14.0, 28.0);
        let scale = body / BODY_SIZE;
        let size = match block.kind {
            TextKind::Heading(1) => 27.0 * scale,
            TextKind::Heading(2) => 23.0 * scale,
            TextKind::Heading(_) => 20.0 * scale,
            TextKind::Preformatted => 15.0 * scale,
            TextKind::Body => body,
        };
        let padding = Padding::from([0, u16::from(block.indent) * 12]);
        let align_x = match (block.kind, block.align) {
            (TextKind::Preformatted, _) => Alignment::Default,
            (_, Align::Start) => Alignment::Left,
            (_, Align::Center) => Alignment::Center,
            (_, Align::End) => Alignment::Right,
            (TextKind::Body, Align::Auto | Align::Justify) if settings.justify => Alignment::Justified,
            _ => Alignment::Default,
        };
        Self {
            block,
            indent_first: settings.indent_paragraphs && block.kind == TextKind::Body
                && !matches!(align_x, Alignment::Center | Alignment::Right),
            padding,
            spec: Text {
                content: (),
                bounds: Size::new((width - padding.left - padding.right).max(0.0), f32::INFINITY),
                size: Pixels(size),
                line_height: LineHeight::Relative(settings.line_spacing),
                font: reader_font_for(settings.font),
                align_x,
                align_y: Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::WordOrGlyph,
            },
        }
    }

    pub(super) fn runs(&self, range: Range<usize>) -> impl Iterator<Item = (Range<usize>, InlineStyle)> + '_ {
        let unstyled = self.block.spans.is_empty()
            .then_some(BookSpan { len: self.block.text.len(), style: InlineStyle::default() });
        let mut start = 0usize;
        self.block.spans.iter().cloned().chain(unstyled).map_while(move |run| {
            if start >= range.end { return None; }
            let end = start + run.len;
            let slice = start.max(range.start)..end.min(range.end);
            start = end;
            Some((slice, run.style))
        }).filter(|(slice, _)| !slice.is_empty())
    }

    pub(super) fn font(&self, style: InlineStyle) -> Font {
        let mut font = if style.mono { Font::MONOSPACE } else { self.spec.font };
        if style.bold { font.weight = Weight::Bold; }
        if style.italic { font.style = Style::Italic; }
        font
    }

    pub(super) fn run_text(&self, range: Range<usize>) -> Cow<'a, str> {
        let text = &self.block.text[range.clone()];
        if range.start != 0 { return Cow::Borrowed(text); }
        let indent = if self.indent_first { "\u{2003}\u{2003}" } else { "" };
        if let Some(marker) = &self.block.marker {
            format!("{marker} {indent}{text}").into()
        } else if self.indent_first {
            format!("{indent}{text}").into()
        } else {
            text.into()
        }
    }

    pub(super) fn line_height(&self) -> f32 {
        self.spec.line_height.to_absolute(self.spec.size).0
    }

    /// Finish at a shaped line boundary, then remeasure that exact fragment:
    /// removing later text can change contextual glyphs or discretionary dashes.
    pub(super) fn fit(&self, start: usize, room: f32, dictionary: Option<&Standard>) -> Option<Fragment> {
        if room < self.line_height() { return None; }
        let text = self.block.text.as_str();
        // Shape at most a few pages of a very long block, not the whole tail
        // again on every split. Grow only if all of the probe fits.
        let mut bytes = 4096usize;
        let mut end = text.floor_char_boundary(start.saturating_add(bytes));
        let mut final_hyphen = false;
        let mut cut_to_page = false;
        loop {
            let (fragment, cut) = self.shape(start..end, room, dictionary, final_hyphen);
            if let Some((cut, hyphen)) = cut {
                if cut <= start { return None; }
                end = cut;
                final_hyphen = hyphen;
                cut_to_page = true;
            } else if end == text.len() || cut_to_page {
                return Some(fragment);
            } else {
                bytes = bytes.saturating_mul(2);
                end = text.floor_char_boundary(start.saturating_add(bytes));
            }
        }
    }

    pub(super) fn scrollable(&self, start: usize, dictionary: Option<&Standard>) -> Fragment {
        self.shape(start..self.block.text.len(), f32::INFINITY, dictionary, false).0
    }

    fn shape(&self, range: Range<usize>, room: f32, dictionary: Option<&Standard>, final_hyphen: bool)
        -> (Fragment, Option<(usize, bool)>)
    {
        let text = &self.block.text[range.clone()];
        let mut spans: Vec<Span<'_>> = self.runs(range.clone())
            .map(|(range, style)| Span::new(self.run_text(range)).font(self.font(style)))
            .collect();
        let display_len: usize = spans.iter().map(|span| span.text.len()).sum();
        let mut hyphens = dictionary.filter(|_| self.block.kind != TextKind::Preformatted)
            .map_or_else(Vec::new, |dict| hyphenate::line_hyphens(dict, text, &spans, self.spec));
        if final_hyphen { hyphens.push(display_len); }
        hyphenate::insert_marks(&mut spans, &hyphens, "-");
        let paragraph = Paragraph::with_spans(self.spec.with_content(spans.as_slice()));
        let height = paragraph.min_bounds().height;
        let cut = if height <= room {
            None
        } else {
            let prefix = display_len - text.len();
            let (count, hyphen) = first_hidden_byte(&paragraph, &spans, room).map_or_else(
                // If Iced ever transforms the logical line contents, still
                // remeasure a UTF-8 prefix rather than using its display offsets.
                || (text.floor_char_boundary(text.len() / 2), false),
                |offset| {
                    let added = hyphens.iter().enumerate().take_while(|(i, at)| **at + *i < offset).count();
                    let hyphen = added > 0 && hyphens[added - 1] + added == offset;
                    (offset.saturating_sub(prefix + added), hyphen)
                },
            );
            let count = count.min(text.len().saturating_sub(1));
            Some((range.start + text.floor_char_boundary(count), hyphen))
        };
        (Fragment { end: range.end, height, hyphens }, cut)
    }
}

/// Map Iced's per-logical-line byte offsets into the concatenated painted text.
fn first_hidden_byte(paragraph: &Paragraph, spans: &[Span<'_>], room: f32) -> Option<usize> {
    let buffer = paragraph.buffer();
    let run = buffer.layout_runs().find(|run| run.line_top + run.line_height > room)?;
    let mut displayed = spans.iter().flat_map(|span| span.text.chars());
    let mut base = 0;
    for line in &buffer.lines[..run.line_i] {
        if !line.text().chars().all(|c| displayed.next() == Some(c)) { return None; }
        base += line.text().len() + displayed.next().map_or(0, char::len_utf8);
    }
    let start = run.glyphs.iter().map(|glyph| glyph.start).min().unwrap_or(0);
    run.text[..start].chars().all(|c| displayed.next() == Some(c)).then_some(base + start)
}
