//! Command history and history navigation

use crate::{Editor, MAX_HISTORY, SavedDraft};

impl Editor {
    /// Recall older submitted input without discarding trailing blank lines.
    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.history_index.is_none() {
            self.saved_draft = Some(SavedDraft {
                lines: self.lines.clone(),
                cursor_line: self.cursor_line,
                cursor_col: self.cursor_col,
            });
            self.history_index = Some(self.history.len() - 1);
        } else if let Some(idx) = self.history_index
            && idx > 0
        {
            self.history_index = Some(idx - 1);
        }

        if let Some(idx) = self.history_index {
            let text = &self.history[idx];
            self.lines = text.split('\n').map(str::to_owned).collect();
            self.cursor_line = self.lines.len() - 1;
            self.cursor_col = self.lines[self.cursor_line].len();
        }
    }

    /// Navigate toward newer submissions, then restore the saved draft's text
    /// and cursor position.
    pub fn history_down(&mut self) {
        if let Some(idx) = self.history_index {
            if idx < self.history.len() - 1 {
                self.history_index = Some(idx + 1);
                let text = &self.history[idx + 1];
                self.lines = text.split('\n').map(str::to_owned).collect();
                self.cursor_line = self.lines.len() - 1;
                self.cursor_col = self.lines[self.cursor_line].len();
            } else {
                self.history_index = None;
                if let Some(saved) = self.saved_draft.take() {
                    self.lines = saved.lines;
                    self.cursor_line = saved.cursor_line;
                    self.cursor_col = saved.cursor_col;
                }
            }
        }
    }

    pub fn submit(&mut self) -> Option<String> {
        let text = self.lines.join("\n");
        if text.trim().is_empty() {
            return None;
        }
        self.history.push_back(text.clone());
        if self.history.len() > MAX_HISTORY {
            self.history.pop_front();
        }
        self.clear();
        Some(text)
    }
}
