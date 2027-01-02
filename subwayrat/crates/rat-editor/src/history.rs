//! Command history and history navigation

use crate::{Editor, HistoryCursor, MAX_HISTORY, SavedDraft};

impl Editor {
    fn load_history_entry(&mut self, index: usize) {
        debug_assert!(index < self.history.len());
        let text = &self.history[index];
        self.lines = text.split('\n').map(str::to_owned).collect();
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor_line = self.lines.len().saturating_sub(1);
        self.cursor_col = self.lines[self.cursor_line].len();
        debug_assert!(!self.lines.is_empty());
    }

    /// Recall older submitted input without discarding trailing blank lines.
    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        self.reconcile_cursor();
        debug_assert!(!self.history.is_empty());
        let next_index = match &mut self.history_cursor {
            HistoryCursor::Live => {
                let index = self.history.len().saturating_sub(1);
                let saved_draft = SavedDraft {
                    lines: self.lines.clone(),
                    cursor_line: self.cursor_line,
                    cursor_col: self.cursor_col,
                };
                self.history_cursor = HistoryCursor::Browsing { index, saved_draft };
                index
            }
            HistoryCursor::Browsing { index, .. } => {
                *index = index.saturating_sub(1);
                *index
            }
        };
        debug_assert!(next_index < self.history.len());
        self.load_history_entry(next_index);
    }

    /// Navigate toward newer submissions, then restore the saved draft's text
    /// and cursor position.
    pub fn history_down(&mut self) {
        match std::mem::replace(&mut self.history_cursor, HistoryCursor::Live) {
            HistoryCursor::Live => {}
            HistoryCursor::Browsing { index, saved_draft } => {
                let last_index = self.history.len().saturating_sub(1);
                if index < last_index {
                    let next_index = index.saturating_add(1);
                    self.history_cursor = HistoryCursor::Browsing {
                        index: next_index,
                        saved_draft,
                    };
                    self.load_history_entry(next_index);
                } else {
                    self.lines = saved_draft.lines;
                    self.cursor_line = saved_draft.cursor_line;
                    self.cursor_col = saved_draft.cursor_col;
                    self.reconcile_cursor();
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
