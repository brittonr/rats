//! Terminal-cell layout shared by rendering and mouse input.
//!
//! `render_editor` paints exactly the rows computed here, so row counts, cursor placement and
//! clicks cannot drift from the painted text. Wrapping is greedy and word-aware:
//!
//! - a word that fits on a row of its own moves whole to the next row when the current row cannot
//!   hold it, unless only the prompt precedes it (the prompt row is never left empty);
//! - a longer word, and a wide grapheme that does not fit, wrap at the last cell of the row;
//! - blanks that do not fit hang past the edge of their row and paint nothing, so a continuation
//!   row never starts with the blanks that separated the words.
//!
//! Control characters are omitted, as ratatui omits them when painting.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

const ZERO_WIDTH_SPACE: &str = "\u{200b}";
const NO_BREAK_SPACE: &str = "\u{00a0}";

/// Indent shown before every line after the first, without altering stored text.
pub(crate) const CONTINUATION_INDENT: &str = "  ";
pub(crate) const CONTINUATION_INDENT_CELLS: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CellPosition {
    pub(crate) row: usize,
    pub(crate) col: usize,
}

/// How one logical line wraps at a given width.
pub(crate) struct LineLayout {
    width: usize,
    /// Cells the prompt (or continuation indent) occupies before the text on the first row.
    prefix_cells: usize,
    /// Byte offset at which each visual row after the first begins.
    row_starts: Vec<usize>,
}

/// Prompt cells that leave room for text on a row of `width` cells. A prompt as wide as the
/// editor is clipped so the text stays visible and editable.
pub(crate) fn usable_prefix_cells(width: usize, prefix_cells: usize) -> usize {
    prefix_cells.min(width.saturating_sub(1))
}

/// Graphemes ratatui paints: it omits control characters.
fn painted_graphemes(text: &str) -> impl Iterator<Item = (usize, &str)> + Clone {
    text.grapheme_indices(true)
        .filter(|(_, grapheme)| !grapheme.contains(char::is_control))
}

/// Blanks separate words and may hang past the end of a row. Matches ratatui's notion, in
/// which a no-break space belongs to its word and a zero-width space is a break opportunity.
fn is_blank(grapheme: &str) -> bool {
    grapheme == ZERO_WIDTH_SPACE
        || (grapheme.chars().all(char::is_whitespace) && grapheme != NO_BREAK_SPACE)
}

impl LineLayout {
    fn new(line: &str, width: usize, prefix_cells: usize) -> Self {
        debug_assert!(width > 0);
        let mut layout = Self {
            width,
            prefix_cells: usable_prefix_cells(width, prefix_cells),
            row_starts: Vec::new(),
        };
        let mut col = layout.prefix_cells;
        let mut graphemes = painted_graphemes(line).peekable();

        for _ in 0..=line.len() {
            let Some((start, grapheme)) = graphemes.next() else {
                break;
            };
            if is_blank(grapheme) {
                col = col.saturating_add(layout.blank_cells(col, grapheme));
                continue;
            }
            // `grapheme` begins a word; measure all of it before placing any of it.
            let word_cells = layout.cells(grapheme).saturating_add(
                graphemes
                    .clone()
                    .take_while(|(_, next)| !is_blank(next))
                    .map(|(_, next)| layout.cells(next))
                    .sum::<usize>(),
            );
            let is_row_occupied = col
                > if layout.row_starts.is_empty() {
                    layout.prefix_cells
                } else {
                    0
                };
            if is_row_occupied && col.saturating_add(word_cells) > width && word_cells <= width {
                layout.row_starts.push(start);
                col = 0;
            }
            col = layout.place(col, start, grapheme);
            while let Some((byte, next)) = graphemes.next_if(|(_, next)| !is_blank(next)) {
                col = layout.place(col, byte, next);
            }
        }
        debug_assert!(layout.rows() >= 1);
        layout
    }

    /// Cells `grapheme` covers, or none when it is wider than a whole row and never painted.
    fn cells(&self, grapheme: &str) -> usize {
        let cells = grapheme.width();
        if cells > self.width { 0 } else { cells }
    }

    /// Cells a blank covers at `col`: none once it no longer fits (it hangs past the row).
    fn blank_cells(&self, col: usize, blank: &str) -> usize {
        let cells = self.cells(blank);
        if col.saturating_add(cells) > self.width {
            0
        } else {
            cells
        }
    }

    /// Cells `grapheme` covers on the row it was placed on, starting at `col`.
    fn advance(&self, col: usize, grapheme: &str) -> usize {
        if is_blank(grapheme) {
            self.blank_cells(col, grapheme)
        } else {
            self.cells(grapheme)
        }
    }

    /// Place a non-blank grapheme at `col`, wrapping to a new row that starts at `byte` when it
    /// does not fit. Returns the column after it.
    fn place(&mut self, col: usize, byte: usize, grapheme: &str) -> usize {
        let cells = self.cells(grapheme);
        if cells == 0 {
            return col;
        }
        if col.saturating_add(cells) > self.width {
            self.row_starts.push(byte);
            return cells;
        }
        col.saturating_add(cells)
    }

    /// Visual rows the line occupies: at least one, even for an empty line.
    pub(crate) fn rows(&self) -> usize {
        self.row_starts.len().saturating_add(1)
    }

    /// Byte range of the text on visual `row`, which must be below [`Self::rows`].
    pub(crate) fn row_range(&self, row: usize, line_len: usize) -> Range<usize> {
        let start = row
            .checked_sub(1)
            .map_or(0, |previous| self.row_starts[previous]);
        let end = self.row_starts.get(row).copied().unwrap_or(line_len);
        start..end
    }

    /// Where the cursor at `byte` (a char boundary of `line`) is drawn. A cursor after the last
    /// cell of a row is drawn at the start of the next row, where the next character would go.
    pub(crate) fn cursor(&self, line: &str, byte: usize) -> CellPosition {
        let row = self.row_starts.partition_point(|&start| start <= byte);
        let start = self.row_range(row, line.len()).start;
        let mut col = if row == 0 { self.prefix_cells } else { 0 };
        for (_, grapheme) in painted_graphemes(&line[start..byte]) {
            col = col.saturating_add(self.advance(col, grapheme));
        }
        if col >= self.width {
            CellPosition {
                row: row.saturating_add(1),
                col: 0,
            }
        } else {
            CellPosition { row, col }
        }
    }

    /// Byte offset selected by a click on `target`: the start of the grapheme covering that cell,
    /// the start of the next row (or the end of the line) for a click past the row's text, and
    /// the start of the text for a click on the prompt.
    pub(crate) fn byte_at(&self, line: &str, target: CellPosition) -> usize {
        debug_assert!(self.width > 0);
        if target.row >= self.rows() {
            return line.len();
        }
        let range = self.row_range(target.row, line.len());
        let mut col = if target.row == 0 {
            self.prefix_cells
        } else {
            0
        };
        if target.col < col {
            return 0;
        }
        for (offset, grapheme) in painted_graphemes(&line[range.clone()]) {
            let cells = self.advance(col, grapheme);
            if target.col < col.saturating_add(cells) {
                let selected = range.start.saturating_add(offset);
                debug_assert!(selected <= line.len());
                return selected;
            }
            col = col.saturating_add(cells);
        }
        debug_assert!(range.end <= line.len());
        range.end
    }
}

pub(crate) fn line_layout(line: &str, width: usize, prefix_cells: usize) -> LineLayout {
    LineLayout::new(line, width, prefix_cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows_of(line: &str, width: usize, prefix: usize) -> Vec<&str> {
        let layout = line_layout(line, width, prefix);
        (0..layout.rows())
            .map(|row| &line[layout.row_range(row, line.len())])
            .collect()
    }

    #[test]
    fn words_move_whole_and_longer_words_wrap_at_the_edge() {
        assert_eq!(rows_of("one two three", 8, 0), ["one two ", "three"]);
        // "abcdefghij" cannot fit any row, so it fills the rest of the first one.
        assert_eq!(rows_of("x abcdefghij", 5, 0), ["x abc", "defgh", "ij"]);
        // The prompt counts toward the first row.
        assert_eq!(rows_of("one two", 6, 2), ["one ", "two"]);
    }

    #[test]
    fn blanks_that_do_not_fit_hang_with_their_row() {
        assert_eq!(rows_of("ab        cd", 5, 0), ["ab        ", "cd"]);
    }

    #[test]
    fn a_cursor_after_the_last_cell_of_a_row_is_drawn_where_the_next_character_goes() {
        let line = "abcd efgh";
        let layout = line_layout(line, 4, 0);
        assert_eq!(rows_of(line, 4, 0), ["abcd ", "efgh"]);

        let at = |byte| {
            let position = layout.cursor(line, byte);
            (position.row, position.col)
        };
        assert_eq!(at(3), (0, 3));
        assert_eq!(at(4), (1, 0), "after the full row, on its hanging blank");
        assert_eq!(at(5), (1, 0));
        assert_eq!(at(9), (2, 0), "after a full last row");
    }

    #[test]
    fn clicks_select_the_character_under_them_and_edges_snap_to_row_boundaries() {
        let line = "abcd efgh";
        let layout = line_layout(line, 4, 2);
        assert_eq!(rows_of(line, 4, 2), ["ab", "cd ", "efgh"]);

        let click = |row, col| layout.byte_at(line, CellPosition { row, col });
        assert_eq!(click(0, 1), 0, "the prompt selects the start of the text");
        assert_eq!(click(0, 3), 1);
        assert_eq!(click(1, 1), 3);
        assert_eq!(
            click(1, 3),
            5,
            "past the row's text selects the next row's start"
        );
        assert_eq!(click(2, 3), 8);
        assert_eq!(click(7, 0), line.len(), "below the text selects its end");
    }

    #[test]
    fn a_prompt_as_wide_as_the_row_is_clipped_to_leave_a_cell_for_text() {
        assert_eq!(usable_prefix_cells(5, 2), 2);
        assert_eq!(usable_prefix_cells(2, 2), 1);
        assert_eq!(usable_prefix_cells(1, 4), 0);
        assert_eq!(rows_of("ab", 2, 2), ["a", "b"]);
    }
}
