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
use unicode_segmentation::UnicodeSegmentation;

use crate::layout::{
    CONTINUATION_INDENT, CONTINUATION_INDENT_CELLS, line_layout, usable_prefix_cells,
};
use crate::{Editor, clamp_column_to_char_boundary};

impl Editor {
    /// Compute the number of display-cell-wrapped rows given an available width: the rows
    /// [`render_editor`] paints (words wrap whole, see `layout`).
    /// `indicator_len` is the prompt indicator's terminal-cell width on the first line.
    pub fn visual_line_count(&self, width: usize, indicator_len: usize) -> usize {
        if width == 0 {
            return self.lines.len();
        }
        self.lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let prefix_len = if i == 0 {
                    indicator_len
                } else {
                    CONTINUATION_INDENT_CELLS
                };
                line_layout(line, width, prefix_len).rows()
            })
            .sum()
    }

    /// Compute the display-cell (x, y) cursor position accounting for wrapping.
    /// Returns (col, row) relative to the inner area of the editor widget.
    /// `indicator_len` is the prompt indicator's terminal-cell width.
    pub fn visual_cursor_position(&self, width: usize, indicator_len: usize) -> (u16, u16) {
        if width == 0 || self.lines.is_empty() {
            return (0, 0);
        }

        // `content_mut` may have removed lines under the cached cursor since the last edit.
        let (cursor_line, cursor_col) = self.reconciled_cursor();
        debug_assert!(cursor_line < self.lines.len());
        let mut visual_row: usize = 0;

        // Count visual rows from lines before the cursor line
        for (i, line) in self.lines.iter().enumerate() {
            if i == cursor_line {
                break;
            }
            let prefix_len = if i == 0 {
                indicator_len
            } else {
                CONTINUATION_INDENT_CELLS
            };
            visual_row = visual_row.saturating_add(line_layout(line, width, prefix_len).rows());
        }

        let prefix_len = if cursor_line == 0 {
            indicator_len
        } else {
            CONTINUATION_INDENT_CELLS
        };
        let line = &self.lines[cursor_line];
        let cursor_col = clamp_column_to_char_boundary(line, cursor_col);
        debug_assert!(line.is_char_boundary(cursor_col));
        let position = line_layout(line, width, prefix_len).cursor(line, cursor_col);
        let col = saturating_usize_to_u16(position.col);
        let row = saturating_usize_to_u16(visual_row.saturating_add(position.row));

        (col, row)
    }
}

fn saturating_usize_to_u16(value: usize) -> u16 {
    let Ok(converted) = u16::try_from(value) else {
        return u16::MAX;
    };
    converted
}

/// `text` cut after the last grapheme that keeps it within `max_cells` terminal cells.
fn clip_to_cells(text: &str, max_cells: usize) -> &str {
    let mut used = 0usize;
    for (byte, grapheme) in text.grapheme_indices(true) {
        used = used.saturating_add(usize::from(grapheme.cell_width()));
        if used > max_cells {
            return &text[..byte];
        }
    }
    text
}

/// The editor's text as the visual rows `line_layout` computed, so painting, cursor placement
/// and clicks share one wrapping model. The prompt, or the continuation indent, leads the first
/// row of each stored line. A prompt as wide as the editor is clipped (and padded back to the
/// width the layout reserves) so the text stays visible.
fn visual_rows<'a>(
    editor: &'a Editor,
    indicator: &'a str,
    indicator_cells: usize,
    width: usize,
) -> Vec<Line<'a>> {
    debug_assert!(width > 0);
    let mut rows = Vec::with_capacity(editor.content().len());
    for (index, line) in editor.content().iter().enumerate() {
        let (prefix, prefix_cells) = if index == 0 {
            (indicator, indicator_cells)
        } else {
            (CONTINUATION_INDENT, CONTINUATION_INDENT_CELLS)
        };
        let layout = line_layout(line, width, prefix_cells);
        let reserved = usable_prefix_cells(width, prefix_cells);
        let shown = clip_to_cells(prefix, reserved);
        let padding = reserved.saturating_sub(usize::from(shown.cell_width()));

        rows.reserve(layout.rows());
        for row in 0..layout.rows() {
            let text = &line[layout.row_range(row, line.len())];
            if row > 0 {
                rows.push(Line::from(Span::raw(text)));
                continue;
            }
            let mut spans = vec![Span::raw(shown)];
            if padding > 0 {
                spans.push(Span::raw(" ".repeat(padding)));
            }
            spans.push(Span::raw(text));
            rows.push(Line::from(spans));
        }
    }
    debug_assert!(rows.len() >= editor.content().len());
    rows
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
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "tui.widget_render",
        component = "rat-editor",
        lines = u64::try_from(editor.lines.len()).unwrap_or(u64::MAX)
    )
    .entered();
    let inner_width = usize::from(area.width.saturating_sub(2)); // subtract left+right border
    let indicator_cells = usize::from(indicator.cell_width());
    debug_assert!(inner_width <= usize::from(area.width));
    let lines = if inner_width == 0 {
        Vec::new()
    } else {
        visual_rows(editor, indicator, indicator_cells, inner_width)
    };

    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(border_color))
        .title(title);

    // Every row already fits the inner width, so the paragraph must not wrap it again.
    let paragraph = Paragraph::new(lines).block(block);

    frame.render_widget(paragraph, area);

    // Place the cursor only when its wrapped position is inside the visible editor body.
    // The paragraph clips content outside `area`; the backend cursor must follow the same rule.
    let cursor = editor.visual_cursor_position(inner_width, indicator_cells);
    if let Some(position) = visible_cursor_position(area, cursor) {
        debug_assert!(position.0 < area.x.saturating_add(area.width));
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

    #[test]
    fn a_prompt_as_wide_as_the_editor_is_clipped_so_the_text_stays_visible() {
        let mut editor = Editor::new();
        editor.insert_str("ab");

        // Two inner cells: the two-cell prompt gives up one of them to the text.
        let terminal = painted(&editor, 4, 4, "> ");

        assert_eq!(inner_row(&terminal, 0), ">a");
        assert_eq!(inner_row(&terminal, 1), "b");
        assert_eq!(
            terminal.backend().cursor_position(),
            Position { x: 2, y: 2 }
        );
    }

    #[test]
    fn blanks_hanging_off_a_row_paint_nothing_and_the_next_word_starts_its_row() {
        let mut editor = Editor::new();
        editor.insert_str("ab        cd");

        let terminal = painted(&editor, 7, 5, "");

        assert_eq!(inner_row(&terminal, 0), "ab");
        assert_eq!(inner_row(&terminal, 1), "cd");
        assert_eq!(editor.visual_line_count(5, 0), 2);
        assert_eq!(
            terminal.backend().cursor_position(),
            Position { x: 3, y: 2 }
        );
    }

    fn painted(editor: &Editor, width: u16, height: u16, indicator: &str) -> Terminal<TestBackend> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                render_editor(
                    frame,
                    editor,
                    Rect::new(0, 0, width, height),
                    indicator,
                    Color::White,
                    "",
                );
            })
            .unwrap();
        terminal
    }

    /// Cell symbols between the borders on editor row `row`, without trailing blanks.
    fn inner_row(terminal: &Terminal<TestBackend>, row: u16) -> String {
        let buffer = terminal.backend().buffer();
        let text: String = (1..buffer.area.width - 1)
            .map(|x| buffer.cell((x, row + 1)).unwrap().symbol())
            .collect();
        text.trim_end().to_string()
    }

    #[test]
    fn word_wrapped_rows_row_count_and_cursor_agree_with_the_painted_text() {
        let mut editor = Editor::new();
        editor.insert_str("one two three four");

        let terminal = painted(&editor, 10, 6, "> ");

        let rows: Vec<String> = (0..4).map(|row| inner_row(&terminal, row)).collect();
        assert_eq!(rows, ["> one", "two", "three", "four"]);
        assert_eq!(editor.visual_line_count(8, 2), 4);
        // The cursor follows the last painted character: column 1 + 4 on editor row 3.
        assert_eq!(
            terminal.backend().cursor_position(),
            Position { x: 5, y: 4 }
        );
    }

    #[test]
    fn every_painted_character_is_what_a_click_on_it_selects() {
        let text = "alpha beta gamma delta epsilon zeta eta";
        // The k-th painted non-blank cell shows the k-th non-blank character of the text.
        let expected_bytes: Vec<usize> = text
            .char_indices()
            .filter(|(_, c)| !c.is_whitespace())
            .map(|(byte, _)| byte)
            .collect();

        for inner_width in 5..=16u16 {
            let mut editor = Editor::new();
            editor.insert_str(text);
            let terminal = painted(&editor, inner_width + 2, 14, "> ");
            let buffer = terminal.backend().buffer();

            let mut next = 0;
            for row in 0..12u16 {
                for col in 0..inner_width {
                    let symbol = buffer.cell((col + 1, row + 1)).unwrap().symbol();
                    // The prompt owns the first two cells of row 0; blanks carry no character.
                    if symbol == " " || (row == 0 && col < 2) {
                        continue;
                    }
                    editor.click_to_cursor(col, row, usize::from(inner_width), 2);
                    assert_eq!(
                        editor.cursor_col(),
                        expected_bytes[next],
                        "width {inner_width}: click on {symbol:?} at ({col}, {row})"
                    );
                    next += 1;
                }
            }
            assert_eq!(
                next,
                expected_bytes.len(),
                "width {inner_width}: text clipped"
            );
        }
    }
}
