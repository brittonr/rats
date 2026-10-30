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
        // Compute wrapped line count.
        let mut lines = 0u16;
        for line in self.content.lines() {
            if line.is_empty() {
                lines += 1;
                continue;
            }
            let line_width = unicode_width::UnicodeWidthStr::width(line) as u16;
            lines += (line_width + width - 1) / width; // ceil division
        }
        // If content ends without a trailing newline and has at least one line.
        if lines == 0 {
            lines = 1;
        }
        lines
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
