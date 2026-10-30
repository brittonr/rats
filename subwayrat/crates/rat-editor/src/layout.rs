//! Terminal-cell positions shared by rendering and mouse input.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CellPosition {
    pub(crate) row: usize,
    pub(crate) col: usize,
}

pub(crate) struct LineLayout {
    width: usize,
    pub(crate) position: CellPosition,
    pub(crate) rows: usize,
}

impl LineLayout {
    fn new(width: usize, prefix_cells: usize) -> Self {
        debug_assert!(width > 0);
        Self {
            width,
            position: CellPosition {
                row: prefix_cells / width,
                col: prefix_cells % width,
            },
            rows: prefix_cells.div_ceil(width).max(1),
        }
    }

    fn append(&mut self, grapheme: &str) {
        // Ratatui's Span::styled_graphemes also omits control characters.
        if grapheme.contains(char::is_control) {
            return;
        }
        let cells = grapheme.width();
        if cells > self.width {
            return;
        }
        if cells > self.width - self.position.col {
            self.position.row = self.position.row.saturating_add(1);
            self.position.col = 0;
        }
        self.position.col += cells;
        if cells > 0 {
            self.rows = self.rows.max(self.position.row.saturating_add(1));
        }
        if self.position.col == self.width {
            self.position.row = self.position.row.saturating_add(1);
            self.position.col = 0;
        }
    }
}

pub(crate) fn line_layout(line: &str, width: usize, prefix_cells: usize) -> LineLayout {
    let mut layout = LineLayout::new(width, prefix_cells);
    for grapheme in line.graphemes(true) {
        layout.append(grapheme);
    }
    layout
}

pub(crate) fn byte_at_cell(
    line: &str,
    width: usize,
    prefix_cells: usize,
    target: CellPosition,
) -> usize {
    let mut layout = LineLayout::new(width, prefix_cells);
    if target < layout.position {
        return 0;
    }
    for (byte, grapheme) in line.grapheme_indices(true) {
        layout.append(grapheme);
        if target < layout.position {
            return byte;
        }
    }
    line.len()
}
