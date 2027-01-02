//! Multi-line input editor with history.
//! Returning from history restores the draft text and cursor position.
//!
//! Cursor columns are UTF-8 byte offsets; visual coordinates and clicks use
//! terminal display cells. Clicks inside a wide grapheme select its start.
//! Explicit byte offsets inside a character snap to its preceding boundary.

use std::collections::VecDeque;

mod history;
mod input;
mod layout;
mod render;

pub use render::render_editor;

const MAX_HISTORY: usize = 100;

#[derive(Debug, Clone)]
pub(crate) struct SavedDraft {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor_line: usize,
    pub(crate) cursor_col: usize,
}

#[derive(Debug, Clone, Default)]
pub(crate) enum HistoryCursor {
    #[default]
    Live,
    Browsing {
        index: usize,
        saved_draft: SavedDraft,
    },
}

pub(crate) fn clamp_column_to_char_boundary(line: &str, column: usize) -> usize {
    let mut column = column.min(line.len());
    while column > 0 && !line.is_char_boundary(column) {
        column = column.saturating_sub(1);
    }
    column
}

/// Multi-line text editor with cursor and history
#[derive(Debug, Clone)]
pub struct Editor {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor_line: usize,
    pub(crate) cursor_col: usize,
    pub(crate) history: VecDeque<String>,
    pub(crate) history_cursor: HistoryCursor,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_line: 0,
            cursor_col: 0,
            history: VecDeque::new(),
            history_cursor: HistoryCursor::Live,
        }
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn content(&self) -> &[String] {
        &self.lines
    }

    /// Mutable access to the line buffer.
    pub fn content_mut(&mut self) -> &mut Vec<String> {
        &mut self.lines
    }

    /// Current cursor line (0-indexed).
    pub fn cursor_line(&self) -> usize {
        self.cursor_line
    }

    /// Current cursor column (byte offset).
    pub fn cursor_col(&self) -> usize {
        self.cursor_col
    }

    /// Set cursor position, clamping to the buffer and snapping byte offsets
    /// inside UTF-8 characters to the preceding boundary.
    pub fn set_cursor(&mut self, line: usize, col: usize) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor_line = line.min(self.lines.len().saturating_sub(1));
        self.cursor_col = clamp_column_to_char_boundary(&self.lines[self.cursor_line], col);
    }

    /// The cached cursor moved inside the current line buffer, without mutating anything.
    ///
    /// [`Self::content_mut`] hands out the line buffer, so a caller can remove lines or shorten
    /// the current one while the cached cursor still points past it. Cursor-indexing operations
    /// repair the cache with [`Self::reconcile_cursor`] instead of panicking.
    pub(crate) fn reconciled_cursor(&self) -> (usize, usize) {
        let line = self.cursor_line.min(self.lines.len().saturating_sub(1));
        let column = self.lines.get(line).map_or(0, |text| {
            clamp_column_to_char_boundary(text, self.cursor_col)
        });
        (line, column)
    }

    /// Repairs the cached cursor after the caller edited the line buffer directly.
    pub(crate) fn reconcile_cursor(&mut self) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        let (line, column) = self.reconciled_cursor();
        self.cursor_line = line;
        self.cursor_col = column;
    }

    /// Check if the editor is empty (no meaningful content)
    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(|l| l.is_empty())
    }

    pub fn clear(&mut self) {
        self.lines = vec![String::new()];
        self.cursor_line = 0;
        self.cursor_col = 0;
        self.history_cursor = HistoryCursor::Live;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_editor_empty() {
        let editor = Editor::new();
        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 0);
        assert_eq!(editor.content()[0], "");
    }

    #[test]
    fn test_insert_char_single_line() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('i');
        assert_eq!(editor.content()[0], "hi");
        assert_eq!(editor.cursor_col, 2);
    }

    #[test]
    fn test_insert_newline() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('b');
        editor.insert_char('\n');
        editor.insert_char('c');

        assert_eq!(editor.line_count(), 2);
        assert_eq!(editor.content()[0], "ab");
        assert_eq!(editor.content()[1], "c");
        assert_eq!(editor.cursor_line, 1);
        assert_eq!(editor.cursor_col, 1);
    }

    #[test]
    fn paste_crlf_and_empty_lines_at_utf8_cursor_preserves_suffix() {
        let mut editor = Editor::new();
        editor.insert_str("αtail\nunchanged");
        editor.set_cursor(0, "α".len());

        editor.insert_str("Z\r\n中\r\n\r\né");
        assert_eq!(editor.content().join("\n"), "αZ\n中\n\nétail\nunchanged");
        assert_eq!((editor.cursor_line(), editor.cursor_col()), (3, "é".len()));

        editor.insert_char('!');
        assert_eq!(editor.content()[3], "é!tail");
    }

    #[test]
    fn paste_single_line_and_ignored_returns_preserve_history_draft() {
        let mut editor = Editor::new();
        editor.insert_str("saved");
        assert_eq!(editor.submit().as_deref(), Some("saved"));
        editor.insert_str("a中z");
        editor.set_cursor(0, 1);

        editor.insert_str("é\rx");
        assert_eq!(editor.content()[0], "aéx中z");
        assert_eq!(editor.cursor_col(), 4);

        editor.history_up();
        editor.insert_str("\r\r");
        editor.insert_str("");
        editor.history_down();
        assert_eq!(editor.content()[0], "aéx中z");
        assert_eq!(editor.cursor_col(), 4);
    }

    #[test]
    fn batch_paste_matches_character_edits_at_line_boundaries() {
        for (initial, line, column, paste) in [
            ("", 0, 0, ""),
            ("head", 0, 4, "\n"),
            ("left💡right", 0, 4, "Z\nQ"),
            ("a\nb", 1, 0, "\n"),
            ("αtail\nunchanged", 0, 2, "\r\n中\r\n\r\né"),
            ("prefix", 0, 2, "a\rb\r\nc\nd\r"),
            ("prefix", 0, 2, "\r\r"),
        ] {
            let mut editor = Editor::new();
            editor.insert_str(initial);
            editor.set_cursor(line, column);
            let mut reference = editor.clone();

            editor.insert_str(paste);
            for character in paste.chars().filter(|&c| c != '\r') {
                reference.insert_char(character);
            }

            assert_eq!(editor.content(), reference.content(), "paste {paste:?}");
            assert_eq!(
                (editor.cursor_line(), editor.cursor_col()),
                (reference.cursor_line(), reference.cursor_col()),
                "paste {paste:?}"
            );
        }
    }

    #[test]
    fn set_cursor_snaps_inside_utf8_character_before_edit() {
        let mut editor = Editor::new();
        editor.insert_str("é中");

        editor.set_cursor(0, 1);
        editor.insert_char('x');
        assert_eq!(editor.content()[0], "xé中");
        assert_eq!(editor.cursor_col(), 1);

        editor.set_cursor(0, 4);
        editor.delete_forward();
        assert_eq!(editor.content()[0], "xé");
        assert_eq!(editor.cursor_col(), 3);

        editor.set_cursor(usize::MAX, usize::MAX);
        assert_eq!(editor.cursor_line(), 0);
        assert_eq!(editor.cursor_col(), 3);
    }

    #[test]
    fn test_delete_back_single_line() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('b');
        editor.delete_back();

        assert_eq!(editor.content()[0], "a");
        assert_eq!(editor.cursor_col, 1);
    }

    #[test]
    fn test_delete_back_empty() {
        let mut editor = Editor::new();
        editor.delete_back(); // Shouldn't crash
        assert_eq!(editor.cursor_col, 0);
    }

    #[test]
    fn test_delete_back_join_lines() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');

        // Cursor at start of line 1
        editor.cursor_line = 1;
        editor.cursor_col = 0;
        editor.delete_back();

        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.content()[0], "ab");
        assert_eq!(editor.cursor_line, 0);
    }

    #[test]
    fn test_delete_forward() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('b');
        editor.insert_char('c');
        editor.cursor_col = 1; // Between 'a' and 'b'
        editor.delete_forward();

        assert_eq!(editor.content()[0], "ac");
        assert_eq!(editor.cursor_col, 1);
    }

    #[test]
    fn test_delete_forward_join_lines() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');

        // Move cursor to end of first line
        editor.cursor_line = 0;
        editor.cursor_col = 1;
        editor.delete_forward();

        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.content()[0], "ab");
    }

    #[test]
    fn test_move_left_right() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('b');
        editor.insert_char('c');

        assert_eq!(editor.cursor_col, 3);
        editor.move_left();
        assert_eq!(editor.cursor_col, 2);
        editor.move_left();
        assert_eq!(editor.cursor_col, 1);
        editor.move_right();
        assert_eq!(editor.cursor_col, 2);
    }

    #[test]
    fn test_move_left_across_lines() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');

        // At position 1 of line 1
        assert_eq!(editor.cursor_line, 1);
        assert_eq!(editor.cursor_col, 1);

        editor.move_left();
        editor.move_left(); // Should go to end of previous line

        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 1);
    }

    #[test]
    fn test_move_right_across_lines() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');

        editor.cursor_line = 0;
        editor.cursor_col = 1; // End of first line
        editor.move_right();

        assert_eq!(editor.cursor_line, 1);
        assert_eq!(editor.cursor_col, 0);
    }

    #[test]
    fn test_move_home_end() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('e');
        editor.insert_char('l');
        editor.insert_char('l');
        editor.insert_char('o');

        assert_eq!(editor.cursor_col, 5);

        editor.move_home();
        assert_eq!(editor.cursor_col, 0);

        editor.move_end();
        assert_eq!(editor.cursor_col, 5);
    }

    #[test]
    fn test_clear() {
        let mut editor = Editor::new();
        editor.insert_char('t');
        editor.insert_char('e');
        editor.insert_char('s');
        editor.insert_char('t');
        editor.clear();

        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.content()[0], "");
        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 0);
    }

    #[test]
    fn test_submit_returns_content() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('i');
        editor.insert_char('\n');
        editor.insert_char('t');
        editor.insert_char('h');
        editor.insert_char('e');
        editor.insert_char('r');
        editor.insert_char('e');

        let result = editor.submit();
        assert!(result.is_some());

        // Should be cleared after submit
        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.content()[0], "");
    }

    #[test]
    fn test_submit_empty_returns_none() {
        let mut editor = Editor::new();
        let result = editor.submit();
        assert!(result.is_none());
    }

    #[test]
    fn test_submit_whitespace_only_returns_none() {
        let mut editor = Editor::new();
        editor.insert_char(' ');
        editor.insert_char('\n');
        editor.insert_char(' ');

        let result = editor.submit();
        assert!(result.is_none());
    }

    #[test]
    fn test_history_up_down() {
        let mut editor = Editor::new();

        // Submit first entry
        editor.insert_char('f');
        editor.insert_char('i');
        editor.insert_char('r');
        editor.insert_char('s');
        editor.insert_char('t');
        editor.submit();

        // Submit second entry
        editor.insert_char('s');
        editor.insert_char('e');
        editor.insert_char('c');
        editor.insert_char('o');
        editor.insert_char('n');
        editor.insert_char('d');
        editor.submit();

        // Navigate history
        editor.history_up();
        assert_eq!(editor.content()[0], "second");

        editor.history_up();
        assert_eq!(editor.content()[0], "first");

        editor.history_down();
        assert_eq!(editor.content()[0], "second");

        editor.history_down();
        assert_eq!(editor.content()[0], ""); // Back to empty
    }

    #[test]
    fn test_history_saves_current_input() {
        let mut editor = Editor::new();
        editor.insert_char('s');
        editor.insert_char('a');
        editor.insert_char('v');
        editor.insert_char('e');
        editor.insert_char('d');
        editor.submit();

        editor.insert_char('c');
        editor.insert_char('u');
        editor.insert_char('r');
        editor.insert_char('r');
        editor.insert_char('e');
        editor.insert_char('n');
        editor.insert_char('t');

        // Go up then down should restore current input
        editor.history_up();
        editor.history_down();

        assert_eq!(editor.content()[0], "current");
    }

    #[test]
    fn history_navigation_preserves_submitted_trailing_blank_lines() {
        let mut editor = Editor::new();
        editor.insert_str("first\n");
        assert_eq!(editor.submit().as_deref(), Some("first\n"));
        editor.insert_str("second\n\n");
        assert_eq!(editor.submit().as_deref(), Some("second\n\n"));
        editor.insert_str("draft\n");

        editor.history_up();
        assert_eq!(editor.content().join("\n"), "second\n\n");
        assert_eq!(editor.cursor_line(), 2);
        assert_eq!(editor.cursor_col(), 0);

        editor.history_up();
        assert_eq!(editor.content().join("\n"), "first\n");
        assert_eq!(editor.cursor_line(), 1);

        editor.history_down();
        assert_eq!(editor.content().join("\n"), "second\n\n");
        assert_eq!(editor.cursor_line(), 2);

        editor.history_down();
        assert_eq!(editor.content().join("\n"), "draft\n");
        assert_eq!(editor.cursor_line(), 1);
    }

    #[test]
    fn history_navigation_restores_multiline_draft_cursor_before_edit() {
        let mut editor = Editor::new();
        editor.insert_str("older");
        assert_eq!(editor.submit().as_deref(), Some("older"));
        editor.insert_str("newer");
        assert_eq!(editor.submit().as_deref(), Some("newer"));
        editor.insert_str("αx\nβy");
        editor.set_cursor(0, "α".len());

        editor.history_up();
        editor.history_up();
        editor.history_down();
        editor.history_down();

        assert_eq!((editor.cursor_line(), editor.cursor_col()), (0, "α".len()));
        editor.insert_char('!');
        assert_eq!(editor.content().join("\n"), "α!x\nβy");
    }

    #[test]
    fn test_delete_word_back() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('e');
        editor.insert_char('l');
        editor.insert_char('l');
        editor.insert_char('o');
        editor.insert_char(' ');
        editor.insert_char('w');
        editor.insert_char('o');
        editor.insert_char('r');
        editor.insert_char('l');
        editor.insert_char('d');

        editor.delete_word_back();
        assert_eq!(editor.content()[0], "hello ");

        editor.delete_word_back();
        assert_eq!(editor.content()[0], "");
    }

    #[test]
    fn delete_word_back_preserves_multibyte_whitespace_boundary() {
        for separator in ["\u{00a0}", "\u{3000}"] {
            let mut editor = Editor::new();
            editor.insert_str(&format!("left{separator}right"));

            editor.delete_word_back();
            assert_eq!(editor.content()[0], format!("left{separator}"));
            assert_eq!(editor.cursor_col(), 4 + separator.len());

            editor.insert_char('x');
            assert_eq!(editor.content()[0], format!("left{separator}x"));
        }
    }

    #[test]
    fn test_history_max_size() {
        let mut editor = Editor::new();

        // Add more than MAX_HISTORY entries
        for _ in 0..150 {
            editor.insert_char('a');
            editor.submit();
        }

        assert!(editor.history.len() <= MAX_HISTORY);
    }

    #[test]
    fn test_visual_line_count_no_wrap() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('i');
        // "  hi" with indicator "> " = "> hi" = 4 chars, width 80 = 1 visual line
        assert_eq!(editor.visual_line_count(80, 2), 1);
    }

    #[test]
    fn test_visual_line_count_wraps() {
        let mut editor = Editor::new();
        // Type 20 chars on first line: "> " + 20 chars = 22 chars total
        for _ in 0..20 {
            editor.insert_char('a');
        }
        // Width 10: ceil(22/10) = 3 visual lines
        assert_eq!(editor.visual_line_count(10, 2), 3);
    }

    #[test]
    fn test_visual_line_count_multiline_wraps() {
        let mut editor = Editor::new();
        // Line 0: "> " + 8 chars = 10 chars -> 1 visual line at width 10
        for _ in 0..8 {
            editor.insert_char('a');
        }
        editor.insert_char('\n');
        // Line 1: "  " + 15 chars = 17 chars -> 2 visual lines at width 10
        for _ in 0..15 {
            editor.insert_char('b');
        }
        assert_eq!(editor.visual_line_count(10, 2), 3);
    }

    #[test]
    fn test_visual_cursor_position_no_wrap() {
        let mut editor = Editor::new();
        editor.insert_char('h');
        editor.insert_char('i');
        // Cursor at col 2, with indicator "> " = offset 4 in visual line
        let (cx, cy) = editor.visual_cursor_position(80, 2);
        assert_eq!(cx, 4);
        assert_eq!(cy, 0);
    }

    #[test]
    fn test_visual_cursor_position_wrapped() {
        let mut editor = Editor::new();
        // Type 12 chars: "> " + 12 = 14 chars. At width 10: row 0 has 10, row 1 has 4
        for _ in 0..12 {
            editor.insert_char('x');
        }
        let (cx, cy) = editor.visual_cursor_position(10, 2);
        assert_eq!(cy, 1);
        assert_eq!(cx, 4);
    }

    #[test]
    fn test_visual_cursor_position_second_line() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');
        editor.insert_char('c');
        // Line 0: "> a" = 3 chars -> 1 visual line at width 80
        // Line 1: "  bc" cursor at col 2 -> offset = 2 + 2 = 4
        let (cx, cy) = editor.visual_cursor_position(80, 2);
        assert_eq!(cy, 1);
        assert_eq!(cx, 4);
    }

    #[test]
    fn test_click_to_cursor_first_line() {
        let mut editor = Editor::new();
        // "hello" with indicator "> " → "> hello"
        for c in "hello".chars() {
            editor.insert_char(c);
        }
        // Click at column 4 of visual row 0 → past the ">" prefix (len 2), col 2 in text
        editor.click_to_cursor(4, 0, 80, 2);
        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 2); // "he|llo"
    }

    #[test]
    fn test_click_to_cursor_second_line() {
        let mut editor = Editor::new();
        for c in "abc".chars() {
            editor.insert_char(c);
        }
        editor.insert_char('\n');
        for c in "defgh".chars() {
            editor.insert_char(c);
        }
        // Line 0: "> abc" (1 visual line at width 80)
        // Line 1: "  defgh" (prefix "  " = 2)
        // Click visual row 1, col 5 → offset 5 - 2 = 3 → "def|gh"
        editor.click_to_cursor(5, 1, 80, 2);
        assert_eq!(editor.cursor_line, 1);
        assert_eq!(editor.cursor_col, 3);
    }

    #[test]
    fn test_click_to_cursor_past_end() {
        let mut editor = Editor::new();
        for c in "hi".chars() {
            editor.insert_char(c);
        }
        // Click way past the content → cursor should be at the end
        editor.click_to_cursor(50, 5, 80, 2);
        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 2);
    }

    #[test]
    fn test_click_to_cursor_wrapped_line() {
        let mut editor = Editor::new();
        // Type 15 chars: "> " + 15 = 17 chars. Width 10: row 0 = 10 chars, row 1 = 7 chars
        for _ in 0..15 {
            editor.insert_char('a');
        }
        // Click at visual row 1, col 3 → abs offset = 1*10 + 3 = 13, minus prefix 2 = 11
        editor.click_to_cursor(3, 1, 10, 2);
        assert_eq!(editor.cursor_line, 0);
        assert_eq!(editor.cursor_col, 11);
    }

    #[test]
    fn click_to_cursor_maps_display_cells_to_utf8_boundaries_across_wraps() {
        let mut editor = Editor::new();
        editor.insert_str("é中x");
        editor.click_to_cursor(5, 0, 10, 2);
        assert_eq!(editor.cursor_col(), "é中".len());
        editor.insert_char('!');
        assert_eq!(editor.content()[0], "é中!x");

        let mut wrapped = Editor::new();
        wrapped.insert_str("中中x");
        wrapped.click_to_cursor(0, 1, 4, 0);
        assert_eq!(wrapped.cursor_col(), "中中".len());
        wrapped.insert_char('!');
        assert_eq!(wrapped.content()[0], "中中!x");
    }

    #[test]
    fn click_inside_emoji_cluster_selects_a_grapheme_boundary() {
        let mut editor = Editor::new();
        editor.insert_str("👩‍💻x");
        editor.click_to_cursor(1, 0, 8, 0);
        assert_eq!(editor.cursor_col(), 0);
        editor.click_to_cursor(2, 0, 8, 0);
        assert_eq!(editor.cursor_col(), "👩‍💻".len());
        editor.insert_char('!');
        assert_eq!(editor.content()[0], "👩‍💻!x");
    }

    #[test]
    fn left_and_right_step_over_whole_grapheme_clusters() {
        let mut editor = Editor::new();
        editor.insert_str("👩‍💻xe\u{301}");
        editor.move_home();

        editor.move_right();
        assert_eq!(
            editor.cursor_col(),
            "👩‍💻".len(),
            "the emoji sequence is one step"
        );
        editor.insert_char('!');
        assert_eq!(editor.content()[0], "👩‍💻!xe\u{301}");

        editor.move_end();
        editor.move_left();
        assert_eq!(
            editor.cursor_col(),
            "👩‍💻!x".len(),
            "e plus its accent is one step"
        );
    }

    #[test]
    fn backspace_and_delete_remove_whole_grapheme_clusters() {
        let mut editor = Editor::new();
        editor.insert_str("a👩‍💻e\u{301}");

        editor.delete_back();
        assert_eq!(editor.content()[0], "a👩‍💻");
        editor.delete_back();
        assert_eq!(editor.content()[0], "a");

        editor.insert_str("e\u{301}b");
        editor.set_cursor(0, 1);
        editor.delete_forward();
        assert_eq!(editor.content()[0], "ab");
    }
}

#[cfg(test)]
mod cursor_reconciliation_tests {
    use super::*;

    #[test]
    fn a_shrunken_line_buffer_does_not_panic_editing() {
        let mut editor = Editor::new();
        editor.insert_char('a');
        editor.insert_char('\n');
        editor.insert_char('b');

        // Public mutable access may leave the cached cursor past the buffer.
        editor.content_mut().clear();
        editor.content_mut().push("kept".to_string());
        editor.insert_char('c');

        assert_eq!(editor.cursor_line(), 0);
        assert_eq!(editor.content()[0].len(), 5);
        assert!(editor.cursor_col() <= editor.content()[0].len());
    }

    #[test]
    fn an_empty_line_buffer_still_accepts_typing_and_places_no_cursor() {
        let mut editor = Editor::new();
        editor.content_mut().clear();

        // An empty buffer has no row to place the cursor on; the next edit restores a line.
        assert_eq!(editor.visual_cursor_position(10, 2), (0, 0));
        editor.insert_char('a');

        assert_eq!(editor.content(), ["a"]);
        assert_eq!(editor.cursor_col(), 1);
    }

    #[test]
    fn set_cursor_on_emptied_line_buffer_recovers_without_panicking() {
        let mut editor = Editor::new();
        editor.content_mut().clear();

        editor.set_cursor(4, 12);

        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.cursor_line(), 0);
        assert_eq!(editor.cursor_col(), 0);
        assert_eq!(editor.content(), [""]);
    }

    #[test]
    fn editing_during_history_browse_returns_to_live_and_drops_saved_draft() {
        let mut editor = Editor::new();
        editor.insert_str("first");
        assert_eq!(editor.submit().as_deref(), Some("first"));
        editor.insert_str("draft");

        editor.history_up();
        assert!(matches!(
            editor.history_cursor,
            HistoryCursor::Browsing { index: 0, .. }
        ));

        editor.insert_char('!');
        assert!(matches!(editor.history_cursor, HistoryCursor::Live));
        assert_eq!(editor.content(), ["first!"]);

        // Moving down in Live mode is a no-op and does not resurrect the old draft.
        editor.history_down();
        assert!(matches!(editor.history_cursor, HistoryCursor::Live));
        assert_eq!(editor.content(), ["first!"]);
    }
}
