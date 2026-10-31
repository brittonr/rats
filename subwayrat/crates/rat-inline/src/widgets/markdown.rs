//! Inline widget wrapper for rat-markdown rendered content.

use crate::widget::InlineWidget;
use rat_markdown::{MarkdownStyle, PlainHighlighter, SyntaxHighlighter, render_markdown};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::cell::OnceCell;

/// Inline markdown widget — renders markdown source into styled ratatui lines.
///
/// Wraps `rat_markdown::render_markdown` to satisfy `InlineWidget`.
/// Height is the number of rows the rendered markdown occupies once wrapped to the width,
/// saturating at `u16::MAX`.
pub struct InlineMarkdown {
    source: String,
    style: MarkdownStyle,
    highlighter: Box<dyn SyntaxHighlighter>,
    /// The rendered paragraph. Measuring and painting must agree on it, and rendering the
    /// markdown is the expensive part, so both share one.
    paragraph: OnceCell<Paragraph<'static>>,
}

impl InlineMarkdown {
    /// Create a markdown widget with default styling and no syntax highlighting.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            style: MarkdownStyle::from_base(Style::default()),
            highlighter: Box::new(PlainHighlighter),
            paragraph: OnceCell::new(),
        }
    }

    /// Set the markdown style.
    pub fn style(mut self, style: MarkdownStyle) -> Self {
        self.style = style;
        self.paragraph = OnceCell::new();
        self
    }

    /// Set the syntax highlighter for code blocks.
    pub fn highlighter(mut self, highlighter: impl SyntaxHighlighter + 'static) -> Self {
        self.highlighter = Box::new(highlighter);
        self.paragraph = OnceCell::new();
        self
    }

    fn paragraph(&self) -> &Paragraph<'static> {
        self.paragraph.get_or_init(|| {
            let lines = render_markdown(&self.source, &self.style, self.highlighter.as_ref());
            Paragraph::new(Text::from(lines)).wrap(Wrap { trim: false })
        })
    }
}

impl InlineWidget for InlineMarkdown {
    fn height(&self, width: u16) -> u16 {
        u16::try_from(self.paragraph().line_count(width)).unwrap_or(u16::MAX)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        self.paragraph().render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_counts_lines() {
        let md = InlineMarkdown::new("# Title\n\nSome **bold** text.\n\n- item 1\n- item 2");
        // 6 lines of markdown input
        assert_eq!(md.height(80), 6);
    }

    #[test]
    fn height_empty() {
        let md = InlineMarkdown::new("");
        assert_eq!(md.height(80), 0);
    }

    #[test]
    fn height_single_line() {
        let md = InlineMarkdown::new("hello world");
        assert_eq!(md.height(80), 1);
    }

    #[test]
    fn height_clamps_large_markdown_instead_of_wrapping_to_zero() {
        let markdown = "x\n".repeat(usize::from(u16::MAX) + 1);
        let md = InlineMarkdown::new(markdown);
        assert_eq!(md.height(80), u16::MAX);
    }

    /// Paint `md` into exactly the rows it asked for and return them as text.
    fn painted(md: &InlineMarkdown, width: u16) -> Vec<String> {
        let area = Rect::new(0, 0, width, md.height(width));
        let mut buf = Buffer::empty(area);
        md.render(area, &mut buf);
        (0..area.height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .map(|row| row.trim_end().to_string())
            .collect()
    }

    #[test]
    fn height_includes_the_rows_a_long_line_wraps_into() {
        let md = InlineMarkdown::new("one two three four five six seven eight nine ten eleven");

        // The renderer allocates exactly `height` rows, so a source line that wraps must be counted
        // per row or the end of the message is clipped.
        assert_eq!(
            painted(&md, 20),
            [
                "one two three four",
                "five six seven eight",
                "nine ten eleven"
            ]
        );
    }

    #[test]
    fn height_follows_the_rendered_blocks_not_the_source_lines() {
        let md =
            InlineMarkdown::new("> a quoted line that is long enough to wrap in a narrow view");

        let rows = painted(&md, 24);

        assert!(rows.len() > 1, "{rows:?}");
        assert!(
            rows.last().is_some_and(|row| row.ends_with("view")),
            "{rows:?}"
        );
    }
}
