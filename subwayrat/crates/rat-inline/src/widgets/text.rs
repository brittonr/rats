//! Basic styled text widget with word wrapping.

use crate::widget::InlineWidget;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Widget;
use ratatui::widgets::Wrap;

/// A simple styled text widget for inline rendering.
///
/// Wraps text at the given width, painting each newline-separated line on
/// its own row (including empty interior lines), with an optional style.
/// Measured height saturates at the `u16` terminal-geometry limit.
pub struct InlineText {
    content: String,
    style: Style,
}

impl InlineText {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            style: Style::default(),
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl InlineWidget for InlineText {
    fn height(&self, width: u16) -> u16 {
        if width == 0 || self.content.is_empty() {
            return if self.content.is_empty() { 0 } else { 1 };
        }
        let width = usize::from(width);
        let max_height = usize::from(u16::MAX);
        let mut lines = 0usize;
        for line in self.content.lines() {
            let line_width = unicode_width::UnicodeWidthStr::width(line);
            let additional = line_width.div_ceil(width).max(1);
            if additional >= max_height - lines {
                return u16::MAX;
            }
            lines += additional;
        }
        u16::try_from(lines.max(1)).expect("height is below u16::MAX")
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let paragraph = Paragraph::new(Text::styled(self.content.as_str(), self.style))
            .wrap(Wrap { trim: false });
        paragraph.render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_single_line() {
        let text = InlineText::new("hello");
        assert_eq!(text.height(80), 1);
    }

    #[test]
    fn height_wrapping() {
        let text = InlineText::new("hello world"); // 11 chars
        assert_eq!(text.height(5), 3); // "hello" / " worl" / "d"
    }

    #[test]
    fn height_empty() {
        let text = InlineText::new("");
        assert_eq!(text.height(80), 0);
    }

    #[test]
    fn height_multiline() {
        let text = InlineText::new("line1\nline2\nline3");
        assert_eq!(text.height(80), 3);
    }

    #[test]
    fn height_handles_maximum_width_and_saturates_oversized_content() {
        assert_eq!(InlineText::new("ab").height(u16::MAX), 1);

        let long_line = InlineText::new("a".repeat(usize::from(u16::MAX) + 1));
        assert_eq!(long_line.height(1), u16::MAX);

        let many_lines = InlineText::new("\n".repeat(usize::from(u16::MAX)) + "x");
        assert_eq!(many_lines.height(80), u16::MAX);
    }

    #[test]
    fn multiline_text_paints_each_line_on_its_measured_row() {
        let text = InlineText::new("top\nmiddle\nbottom")
            .style(Style::default().fg(ratatui::style::Color::Yellow));
        let area = Rect::new(0, 0, 20, text.height(20));
        let mut buffer = Buffer::empty(area);
        text.render(area, &mut buffer);

        for (row, symbol) in ["t", "m", "b"].into_iter().enumerate() {
            let cell = &buffer[(0, u16::try_from(row).unwrap())];
            assert_eq!(cell.symbol(), symbol, "wrong text on row {row}");
            assert_eq!(cell.fg, ratatui::style::Color::Yellow);
        }
    }

    #[test]
    fn empty_interior_line_does_not_hide_following_text() {
        let text = InlineText::new("top\n\nbottom");
        let area = Rect::new(0, 0, 20, text.height(20));
        assert_eq!(area.height, 3);
        let mut buffer = Buffer::empty(area);
        text.render(area, &mut buffer);

        assert_eq!(buffer[(0, 0)].symbol(), "t");
        assert_eq!(buffer[(0, 1)].symbol(), " ");
        assert_eq!(buffer[(0, 2)].symbol(), "b");
    }
}
