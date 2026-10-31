//! Input handling, text editing, and cursor movement

use std::borrow::Cow;

use crate::Editor;
use crate::layout::{CONTINUATION_INDENT_CELLS, CellPosition, line_layout};

impl Editor {
    pub fn insert_char(&mut self, c: char) {
        if c == '\n' {
            let current = &self.lines[self.cursor_line];
            let remainder = current[self.cursor_col..].to_string();
            self.lines[self.cursor_line].truncate(self.cursor_col);
            self.lines.insert(self.cursor_line + 1, remainder);
            self.cursor_line += 1;
            self.cursor_col = 0;
        } else {
            self.lines[self.cursor_line].insert(self.cursor_col, c);
            self.cursor_col += c.len_utf8();
        }
        self.history_index = None;
    }

    /// Insert pasted text at the cursor without per-character edits.
    /// Carriage returns are ignored; line feeds create editor lines. A paste
    /// containing only ignored characters leaves history navigation unchanged.
    pub fn insert_str(&mut self, s: &str) {
        if s.bytes().all(|byte| byte == b'\r') {
            return;
        }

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

            self.cursor_line += added.len();
            self.cursor_col = last.len();
            self.lines.splice(line_idx + 1..line_idx + 1, added);
        } else {
            self.lines[line_idx].insert_str(self.cursor_col, &text);
            self.cursor_col += text.len();
        }
        self.history_index = None;
    }

    pub fn delete_back(&mut self) {
        if self.cursor_col > 0 {
            // Find the previous char boundary
            let line = &self.lines[self.cursor_line];
            let prev = line[..self.cursor_col]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.lines[self.cursor_line].remove(prev);
            self.cursor_col = prev;
        } else if self.cursor_line > 0 {
            let current = self.lines.remove(self.cursor_line);
            self.cursor_line -= 1;
            self.cursor_col = self.lines[self.cursor_line].len();
            self.lines[self.cursor_line].push_str(&current);
        }
        self.history_index = None;
    }

    pub fn delete_forward(&mut self) {
        if self.cursor_col < self.lines[self.cursor_line].len() {
            self.lines[self.cursor_line].remove(self.cursor_col);
        } else if self.cursor_line < self.lines.len() - 1 {
            let next = self.lines.remove(self.cursor_line + 1);
            self.lines[self.cursor_line].push_str(&next);
        }
        self.history_index = None;
    }

    /// Delete back to the preceding whitespace boundary. A separator before
    /// the deleted word remains; trailing whitespace is removed with that word.
    pub fn delete_word_back(&mut self) {
        let line = &self.lines[self.cursor_line];
        let before_cursor = &line[..self.cursor_col];

        // Find start of word
        let mut new_pos = self.cursor_col;
        let mut found_word = false;
        for (i, c) in before_cursor.char_indices().rev() {
            if c.is_whitespace() {
                if found_word {
                    new_pos = i + c.len_utf8();
                    break;
                }
            } else {
                found_word = true;
            }
            new_pos = i;
        }

        self.lines[self.cursor_line].replace_range(new_pos..self.cursor_col, "");
        self.cursor_col = new_pos;
        self.history_index = None;
    }

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            let line = &self.lines[self.cursor_line];
            self.cursor_col = line[..self.cursor_col]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
        } else if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.lines[self.cursor_line].len();
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor_col < self.lines[self.cursor_line].len() {
            let line = &self.lines[self.cursor_line];
            self.cursor_col = line[self.cursor_col..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor_col + i)
                .unwrap_or(line.len());
        } else if self.cursor_line < self.lines.len() - 1 {
            self.cursor_line += 1;
            self.cursor_col = 0;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor_col = 0;
    }

    pub fn move_end(&mut self) {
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

        let target_visual_row = rel_row as usize;
        let target_col = rel_col as usize;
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
                        row: target_visual_row - visual_row,
                        col: target_col,
                    },
                );
                return;
            }
            visual_row = visual_row.saturating_add(wrapped_rows);
        }

        // Click is past the last line — put cursor at the end
        self.cursor_line = self.lines.len() - 1;
        self.cursor_col = self.lines[self.cursor_line].len();
    }
}
