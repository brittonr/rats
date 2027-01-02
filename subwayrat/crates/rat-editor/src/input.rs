//! Input handling, text editing, and cursor movement

use std::borrow::Cow;

use unicode_segmentation::UnicodeSegmentation;

use crate::layout::{CONTINUATION_INDENT_CELLS, CellPosition, line_layout};
use crate::{Editor, HistoryCursor};

/// Start of the grapheme cluster that ends at `cursor`, if the cursor is not at the line start.
fn previous_grapheme_start(line: &str, cursor: usize) -> Option<usize> {
    line[..cursor]
        .grapheme_indices(true)
        .next_back()
        .map(|(start, _)| start)
}

/// End of the grapheme cluster that starts at `cursor`, if the cursor is not at the line end.
fn next_grapheme_end(line: &str, cursor: usize) -> Option<usize> {
    line[cursor..]
        .graphemes(true)
        .next()
        .map(|grapheme| cursor.saturating_add(grapheme.len()))
}

impl Editor {
    pub fn insert_char(&mut self, c: char) {
        self.reconcile_cursor();
        if c == '\n' {
            let current = &self.lines[self.cursor_line];
            let remainder = current[self.cursor_col..].to_string();
            self.lines[self.cursor_line].truncate(self.cursor_col);
            let next_line = self.cursor_line.saturating_add(1);
            self.lines.insert(next_line, remainder);
            self.cursor_line = next_line;
            self.cursor_col = 0;
        } else {
            self.lines[self.cursor_line].insert(self.cursor_col, c);
            self.cursor_col = self.cursor_col.saturating_add(c.len_utf8());
        }
        self.history_cursor = HistoryCursor::Live;
    }

    /// Insert pasted text at the cursor without per-character edits.
    /// Carriage returns are ignored; line feeds create editor lines. A paste
    /// containing only ignored characters leaves history navigation unchanged.
    pub fn insert_str(&mut self, s: &str) {
        if s.bytes().all(|byte| byte == b'\r') {
            return;
        }
        self.reconcile_cursor();
        debug_assert!(self.cursor_line < self.lines.len());

        // Skip carriage returns without copying the common CR-free paste.
        let text = if s.contains('\r') {
            Cow::Owned(s.replace('\r', ""))
        } else {
            Cow::Borrowed(s)
        };

        let line_idx = self.cursor_line;
        if let Some((before_last, last)) = text.rsplit_once('\n') {
            let suffix = self.lines[line_idx].split_off(self.cursor_col);
            let mut added = if let Some((first, middle)) = before_last.split_once('\n') {
                self.lines[line_idx].push_str(first);
                middle.split('\n').map(str::to_owned).collect::<Vec<_>>()
            } else {
                self.lines[line_idx].push_str(before_last);
                Vec::new()
            };
            let mut final_line = suffix;
            final_line.insert_str(0, last);
            added.push(final_line);

            self.cursor_line = self.cursor_line.saturating_add(added.len());
            self.cursor_col = last.len();
            let insert_at = line_idx.saturating_add(1);
            self.lines.splice(insert_at..insert_at, added);
        } else {
            self.lines[line_idx].insert_str(self.cursor_col, &text);
            self.cursor_col = self.cursor_col.saturating_add(text.len());
        }
        self.history_cursor = HistoryCursor::Live;
        debug_assert!(self.cursor_line < self.lines.len());
    }

    pub fn delete_back(&mut self) {
        self.reconcile_cursor();
        let line = &self.lines[self.cursor_line];
        if let Some(prev) = previous_grapheme_start(line, self.cursor_col) {
            self.lines[self.cursor_line].replace_range(prev..self.cursor_col, "");
            self.cursor_col = prev;
        } else if self.cursor_line > 0 {
            let current = self.lines.remove(self.cursor_line);
            self.cursor_line = self.cursor_line.saturating_sub(1);
            self.cursor_col = self.lines[self.cursor_line].len();
            self.lines[self.cursor_line].push_str(&current);
        }
        self.history_cursor = HistoryCursor::Live;
    }

    pub fn delete_forward(&mut self) {
        self.reconcile_cursor();
        let line = &self.lines[self.cursor_line];
        if let Some(end) = next_grapheme_end(line, self.cursor_col) {
            self.lines[self.cursor_line].replace_range(self.cursor_col..end, "");
        } else if self.cursor_line < self.lines.len().saturating_sub(1) {
            let next = self.lines.remove(self.cursor_line.saturating_add(1));
            self.lines[self.cursor_line].push_str(&next);
        }
        self.history_cursor = HistoryCursor::Live;
    }

    /// Delete back to the preceding whitespace boundary. A separator before
    /// the deleted word remains; trailing whitespace is removed with that word.
    pub fn delete_word_back(&mut self) {
        self.reconcile_cursor();
        debug_assert!(self.cursor_line < self.lines.len());
        let line = &self.lines[self.cursor_line];
        let before_cursor = &line[..self.cursor_col];

        // Find start of word
        let mut new_pos = self.cursor_col;
        let mut has_word = false;
        for (i, c) in before_cursor.char_indices().rev() {
            if c.is_whitespace() {
                if has_word {
                    new_pos = i.saturating_add(c.len_utf8());
                    break;
                }
            } else {
                has_word = true;
            }
            new_pos = i;
        }

        self.lines[self.cursor_line].replace_range(new_pos..self.cursor_col, "");
        self.cursor_col = new_pos;
        self.history_cursor = HistoryCursor::Live;
        debug_assert!(self.cursor_col <= self.lines[self.cursor_line].len());
    }

    pub fn move_left(&mut self) {
        self.reconcile_cursor();
        let line = &self.lines[self.cursor_line];
        if let Some(prev) = previous_grapheme_start(line, self.cursor_col) {
            self.cursor_col = prev;
        } else if self.cursor_line > 0 {
            self.cursor_line = self.cursor_line.saturating_sub(1);
            self.cursor_col = self.lines[self.cursor_line].len();
        }
    }

    pub fn move_right(&mut self) {
        self.reconcile_cursor();
        let line = &self.lines[self.cursor_line];
        if let Some(end) = next_grapheme_end(line, self.cursor_col) {
            self.cursor_col = end;
        } else if self.cursor_line < self.lines.len().saturating_sub(1) {
            self.cursor_line = self.cursor_line.saturating_add(1);
            self.cursor_col = 0;
        }
    }

    pub fn move_home(&mut self) {
        self.reconcile_cursor();
        self.cursor_col = 0;
    }

    pub fn move_end(&mut self) {
        self.reconcile_cursor();
        self.cursor_col = self.lines[self.cursor_line].len();
    }

    /// Move the cursor to the position corresponding to a mouse click
    /// inside the editor's inner area. `rel_col` and `rel_row` are relative
    /// to the inner area (after removing borders). `inner_width` is the
    /// available terminal-cell width and `indicator_len` is the prompt
    /// prefix's terminal-cell width on the first line.
    /// A click inside a wide grapheme selects its starting byte offset.
    pub fn click_to_cursor(
        &mut self,
        rel_col: u16,
        rel_row: u16,
        inner_width: usize,
        indicator_len: usize,
    ) {
        if inner_width == 0 {
            return;
        }
        self.reconcile_cursor();
        debug_assert!(!self.lines.is_empty());

        let target_visual_row = usize::from(rel_row);
        let target_col = usize::from(rel_col);
        let mut visual_row: usize = 0;

        for (line_idx, line) in self.lines.iter().enumerate() {
            let prefix_len = if line_idx == 0 {
                indicator_len
            } else {
                CONTINUATION_INDENT_CELLS
            };
            let layout = line_layout(line, inner_width, prefix_len);
            let wrapped_rows = layout.rows();

            if target_visual_row.saturating_sub(visual_row) < wrapped_rows {
                self.cursor_line = line_idx;
                self.cursor_col = layout.byte_at(
                    line,
                    CellPosition {
                        row: target_visual_row.saturating_sub(visual_row),
                        col: target_col,
                    },
                );
                debug_assert!(self.cursor_col <= line.len());
                return;
            }
            visual_row = visual_row.saturating_add(wrapped_rows);
        }

        // Click is past the last line — put cursor at the end
        self.cursor_line = self.lines.len().saturating_sub(1);
        self.cursor_col = self.lines[self.cursor_line].len();
        debug_assert!(self.cursor_line < self.lines.len());
    }
}
