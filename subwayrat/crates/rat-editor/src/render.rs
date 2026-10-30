//! Rendering and visual position calculations

use ratatui::Frame;
use ratatui::buffer::CellWidth;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::text::Span;
use ratatui::widgets::Block;
use ratatui::widgets::Borders;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Wrap;

use crate::layout::line_layout;
use crate::{Editor, clamp_column_to_char_boundary};

impl Editor {
    /// Compute the number of display-cell-wrapped rows given an available width.
    /// Paragraph may wrap earlier at word boundaries when the text contains spaces.
    /// `indicator_len` is the prompt indicator's terminal-cell width on the first line.
    pub fn visual_line_count(&self, width: usize, indicator_len: usize) -> usize {
        if width == 0 {
            return self.lines.len();
        }
        self.lines
            .iter()
            .enumerate()
            .map(|(i, line)| line_layout(line, width, if i == 0 { indicator_len } else { 2 }).rows)
            .sum()
    }

    /// Compute the display-cell (x, y) cursor position accounting for wrapping.
    /// Returns (col, row) relative to the inner area of the editor widget.
    /// `indicator_len` is the prompt indicator's terminal-cell width.
    pub fn visual_cursor_position(&self, width: usize, indicator_len: usize) -> (u16, u16) {
        if width == 0 {
            return (0, 0);
        }

        let mut visual_row: usize = 0;

        // Count visual rows from lines before the cursor line
        for (i, line) in self.lines.iter().enumerate() {
            if i == self.cursor_line {
                break;
            }
            let prefix_len = if i == 0 { indicator_len } else { 2 };
            visual_row = visual_row.saturating_add(line_layout(line, width, prefix_len).rows);
        }

        let prefix_len = if self.cursor_line == 0 {
            indicator_len
        } else {
            2
        };
        let line = &self.lines[self.cursor_line];
        let cursor_col = clamp_column_to_char_boundary(line, self.cursor_col);
        let position = line_layout(&line[..cursor_col], width, prefix_len).position;

        (
            position.col.min(usize::from(u16::MAX)) as u16,
            visual_row
                .saturating_add(position.row)
                .min(usize::from(u16::MAX)) as u16,
        )
    }
}

/// Render the editor widget, measuring the prompt indicator in terminal cells.
/// Subsequent lines display a two-cell indent without altering stored text.
pub fn render_editor(
    frame: &mut Frame,
    editor: &Editor,
    area: Rect,
    indicator: &str,
    border_color: Color,
    title: &str,
) {
    let lines: Vec<Line> = editor
        .content()
        .iter()
        .enumerate()
        .map(|(i, line)| {
            if i == 0 {
                Line::from(vec![Span::raw(indicator), Span::raw(line.as_str())])
            } else {
                Line::from(vec![Span::raw("  "), Span::raw(line.as_str())])
            }
        })
        .collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(title);

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);

    // Place the cursor only when its wrapped position is inside the visible editor body.
    // The paragraph clips content outside `area`; the backend cursor must follow the same rule.
    let inner_width = area.width.saturating_sub(2) as usize; // subtract left+right border
    let cursor = editor.visual_cursor_position(inner_width, usize::from(indicator.cell_width()));
    if let Some(position) = visible_cursor_position(area, cursor) {
        frame.set_cursor_position(position);
    }
}

fn visible_cursor_position(area: Rect, (column, row): (u16, u16)) -> Option<(u16, u16)> {
    let inner_width = area.width.saturating_sub(2);
    let inner_height = area.height.saturating_sub(2);
    if column >= inner_width || row >= inner_height {
        return None;
    }
    Some((
        area.x.saturating_add(1).saturating_add(column),
        area.y.saturating_add(1).saturating_add(row),
    ))
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::layout::{Position, Rect};
    use ratatui::style::Color;

    use crate::Editor;

    use super::{render_editor, visible_cursor_position};

    #[test]
    fn visible_cursor_stays_inside_editor_border() {
        let area = Rect::new(10, 20, 10, 5);
        assert_eq!(visible_cursor_position(area, (0, 0)), Some((11, 21)));
        assert_eq!(visible_cursor_position(area, (7, 2)), Some((18, 23)));
    }

    #[test]
    fn clipped_cursor_is_hidden_from_terminal_backend() {
        let area = Rect::new(10, 20, 10, 5);
        assert_eq!(visible_cursor_position(area, (8, 0)), None);
        assert_eq!(visible_cursor_position(area, (0, 3)), None);
        assert_eq!(visible_cursor_position(Rect::new(0, 0, 2, 2), (0, 0)), None);
    }

    #[test]
    fn unicode_indicator_places_cursor_after_rendered_text() {
        let mut editor = Editor::new();
        editor.insert_str("ab");

        for (indicator, expected_x) in [("❯ ", 5), ("中 ", 6)] {
            let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
            terminal
                .draw(|frame| {
                    render_editor(
                        frame,
                        &editor,
                        Rect::new(0, 0, 12, 3),
                        indicator,
                        Color::White,
                        "",
                    );
                })
                .unwrap();

            let backend = terminal.backend();
            assert!(backend.cursor_visible());
            assert_eq!(
                backend.cursor_position(),
                Position {
                    x: expected_x,
                    y: 1
                },
                "indicator {indicator:?}"
            );
            assert_eq!(
                backend.buffer().cell((expected_x - 1, 1)).unwrap().symbol(),
                "b"
            );
        }
    }

    #[test]
    fn multiline_unicode_and_title_keep_their_rendered_cells() {
        let mut editor = Editor::new();
        editor.insert_str("one\n中é");

        let mut terminal = Terminal::new(TestBackend::new(14, 5)).unwrap();
        terminal
            .draw(|frame| {
                render_editor(
                    frame,
                    &editor,
                    Rect::new(0, 0, 14, 5),
                    "> ",
                    Color::White,
                    "Notes",
                );
            })
            .unwrap();

        let backend = terminal.backend();
        assert_eq!(backend.buffer().cell((1, 0)).unwrap().symbol(), "N");
        assert_eq!(backend.buffer().cell((5, 0)).unwrap().symbol(), "s");
        assert_eq!(backend.buffer().cell((3, 1)).unwrap().symbol(), "o");
        assert_eq!(backend.buffer().cell((1, 2)).unwrap().symbol(), " ");
        assert_eq!(backend.buffer().cell((2, 2)).unwrap().symbol(), " ");
        assert_eq!(backend.buffer().cell((3, 2)).unwrap().symbol(), "中");
        assert_eq!(backend.buffer().cell((5, 2)).unwrap().symbol(), "é");
        assert_eq!(backend.cursor_position(), Position { x: 6, y: 2 });
    }

    #[test]
    fn unicode_content_places_cursor_after_rendered_cells() {
        let mut editor = Editor::new();
        editor.insert_str("é中x");

        let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
        terminal
            .draw(|frame| {
                render_editor(
                    frame,
                    &editor,
                    Rect::new(0, 0, 12, 3),
                    "> ",
                    Color::White,
                    "",
                );
            })
            .unwrap();

        let backend = terminal.backend();
        assert_eq!(backend.buffer().cell((6, 1)).unwrap().symbol(), "x");
        assert!(backend.cursor_visible());
        assert_eq!(backend.cursor_position(), Position { x: 7, y: 1 });
    }

    #[test]
    fn wide_graphemes_fit_on_one_visual_row() {
        let mut editor = Editor::new();
        editor.insert_str("中中");
        assert_eq!(editor.visual_line_count(4, 0), 1);
    }

    #[test]
    fn wide_grapheme_wraps_before_the_last_cell_of_a_row() {
        let mut editor = Editor::new();
        editor.insert_str("aa中xyz");
        editor.set_cursor(0, "aa中xy".len());
        assert_eq!(editor.visual_line_count(4, 1), 3);
        assert_eq!(editor.visual_cursor_position(4, 1), (0, 2));

        let mut terminal = Terminal::new(TestBackend::new(6, 6)).unwrap();
        terminal
            .draw(|frame| {
                render_editor(frame, &editor, Rect::new(0, 0, 6, 6), ">", Color::White, "");
            })
            .unwrap();

        let backend = terminal.backend();
        assert_eq!(backend.buffer().cell((1, 2)).unwrap().symbol(), "中");
        assert_eq!(backend.buffer().cell((3, 2)).unwrap().symbol(), "x");
        assert_eq!(backend.buffer().cell((1, 3)).unwrap().symbol(), "z");
        assert_eq!(backend.cursor_position(), Position { x: 1, y: 3 });
    }
}
