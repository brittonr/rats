//! Stateful differential property tests for `rat-editor::Editor` against a
//! simple flat-`String` + byte-offset reference oracle.

use std::collections::VecDeque;

use proptest::prelude::*;
use rat_editor::Editor;
use unicode_segmentation::UnicodeSegmentation;

const ORACLE_MAX_HISTORY: usize = 100;

/// Simple flat-`String` reference model of the multi-line editor.
///
/// The buffer is stored as a single flat `String` with `'\n'` separating lines,
/// and the cursor is a single UTF-8 byte offset into that flat string.
#[derive(Debug, Clone)]
struct FlatStringOracle {
    text: String,
    cursor: usize,
    history: VecDeque<String>,
    history_index: Option<usize>,
    saved_draft: Option<(String, usize)>,
}

impl FlatStringOracle {
    fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            history: VecDeque::new(),
            history_index: None,
            saved_draft: None,
        }
    }

    fn current_line_bounds(&self) -> (usize, usize) {
        let start = self.text[..self.cursor]
            .rfind('\n')
            .map_or(0, |pos| pos + 1);
        let end = self.text[self.cursor..]
            .find('\n')
            .map_or(self.text.len(), |rel| self.cursor + rel);
        (start, end)
    }

    fn line_and_col(&self) -> (usize, usize) {
        let line = self.text[..self.cursor]
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        let (line_start, _) = self.current_line_bounds();
        (line, self.cursor - line_start)
    }

    fn insert_char(&mut self, ch: char) {
        self.text.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
        self.history_index = None;
    }

    fn insert_str(&mut self, s: &str) {
        if s.bytes().all(|b| b == b'\r') {
            return;
        }
        let cleaned = s.replace('\r', "");
        self.text.insert_str(self.cursor, &cleaned);
        self.cursor += cleaned.len();
        self.history_index = None;
    }

    fn delete_back(&mut self) {
        let (line_start, _) = self.current_line_bounds();
        if self.cursor > line_start {
            let prev = self.text[line_start..self.cursor]
                .grapheme_indices(true)
                .next_back()
                .map_or(line_start, |(rel, _)| line_start + rel);
            self.text.replace_range(prev..self.cursor, "");
            self.cursor = prev;
        } else if self.cursor > 0 {
            // Remove the preceding '\n' to join with the previous line.
            debug_assert_eq!(self.text.as_bytes()[self.cursor - 1], b'\n');
            self.text.remove(self.cursor - 1);
            self.cursor -= 1;
        }
        self.history_index = None;
    }

    fn delete_forward(&mut self) {
        let (_, line_end) = self.current_line_bounds();
        if self.cursor < line_end {
            let next_len = self.text[self.cursor..line_end]
                .graphemes(true)
                .next()
                .map_or(0, str::len);
            self.text
                .replace_range(self.cursor..self.cursor + next_len, "");
        } else if self.cursor < self.text.len() {
            // Remove the trailing '\n' to join with the next line.
            debug_assert_eq!(self.text.as_bytes()[self.cursor], b'\n');
            self.text.remove(self.cursor);
        }
        self.history_index = None;
    }

    fn move_left(&mut self) {
        let (line_start, _) = self.current_line_bounds();
        if self.cursor > line_start {
            self.cursor = self.text[line_start..self.cursor]
                .grapheme_indices(true)
                .next_back()
                .map_or(line_start, |(rel, _)| line_start + rel);
        } else if self.cursor > 0 {
            self.cursor -= 1; // Step across '\n' to end of previous line.
        }
    }

    fn move_right(&mut self) {
        let (_, line_end) = self.current_line_bounds();
        if self.cursor < line_end {
            let next_len = self.text[self.cursor..line_end]
                .graphemes(true)
                .next()
                .map_or(0, str::len);
            self.cursor += next_len;
        } else if self.cursor < self.text.len() {
            self.cursor += 1; // Step across '\n' to start of next line.
        }
    }

    fn move_home(&mut self) {
        let (line_start, _) = self.current_line_bounds();
        self.cursor = line_start;
    }

    fn move_end(&mut self) {
        let (_, line_end) = self.current_line_bounds();
        self.cursor = line_end;
    }

    fn set_cursor(&mut self, line: usize, col: usize) {
        let lines: Vec<&str> = self.text.split('\n').collect();
        let target_line = line.min(lines.len().saturating_sub(1));
        let mut line_start = 0usize;
        for l in &lines[..target_line] {
            line_start += l.len() + 1;
        }
        let line_text = lines[target_line];
        let mut snapped = col.min(line_text.len());
        while snapped > 0 && !line_text.is_char_boundary(snapped) {
            snapped -= 1;
        }
        self.cursor = line_start + snapped;
    }

    fn submit(&mut self) -> Option<String> {
        if self.text.trim().is_empty() {
            return None;
        }
        let submitted = self.text.clone();
        self.history.push_back(submitted.clone());
        if self.history.len() > ORACLE_MAX_HISTORY {
            self.history.pop_front();
        }
        self.clear();
        Some(submitted)
    }

    fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.history_index = None;
        self.saved_draft = None;
    }

    fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.history_index.is_none() {
            self.saved_draft = Some((self.text.clone(), self.cursor));
            self.history_index = Some(self.history.len() - 1);
        } else if let Some(idx) = self.history_index
            && idx > 0
        {
            self.history_index = Some(idx - 1);
        }
        if let Some(idx) = self.history_index {
            self.text = self.history[idx].clone();
            self.cursor = self.text.len();
        }
    }

    fn history_down(&mut self) {
        if let Some(idx) = self.history_index {
            if idx < self.history.len() - 1 {
                self.history_index = Some(idx + 1);
                self.text = self.history[idx + 1].clone();
                self.cursor = self.text.len();
            } else {
                self.history_index = None;
                if let Some((saved_text, saved_cursor)) = self.saved_draft.take() {
                    self.text = saved_text;
                    self.cursor = saved_cursor;
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
enum EditorOp {
    InsertChar(char),
    InsertStr(String),
    DeleteBack,
    DeleteForward,
    MoveLeft,
    MoveRight,
    MoveHome,
    MoveEnd,
    SetCursor(usize, usize),
    Submit,
    HistoryUp,
    HistoryDown,
    Clear,
}

fn char_strategy() -> impl Strategy<Value = char> {
    prop_oneof![
        Just('\n'),
        Just(' '),
        Just('a'),
        Just('Z'),
        Just('0'),
        Just('é'),
        Just('α'),
        Just('中'),
        Just('日'),
        Just('🚀'),
        Just('\u{0301}'), // combining acute accent
        Just('\u{200d}'), // ZWJ
        Just('👩'),
        Just('💻'),
    ]
}

fn paste_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("\r\r".to_string()),
        Just("hello\r\nworld".to_string()),
        Just("α\n中\n🚀".to_string()),
        Just("e\u{0301}👩‍💻\n".to_string()),
        prop::collection::vec(prop_oneof![char_strategy(), Just('\r')], 0..10)
            .prop_map(|cs| cs.into_iter().collect::<String>()),
    ]
}

fn op_strategy() -> impl Strategy<Value = EditorOp> {
    prop_oneof![
        6 => char_strategy().prop_map(EditorOp::InsertChar),
        2 => paste_strategy().prop_map(EditorOp::InsertStr),
        3 => Just(EditorOp::DeleteBack),
        3 => Just(EditorOp::DeleteForward),
        3 => Just(EditorOp::MoveLeft),
        3 => Just(EditorOp::MoveRight),
        1 => Just(EditorOp::MoveHome),
        1 => Just(EditorOp::MoveEnd),
        2 => (0usize..8, 0usize..32).prop_map(|(l, c)| EditorOp::SetCursor(l, c)),
        2 => Just(EditorOp::Submit),
        2 => Just(EditorOp::HistoryUp),
        2 => Just(EditorOp::HistoryDown),
        1 => Just(EditorOp::Clear),
    ]
}

fn assert_editor_invariants(editor: &Editor, oracle: &FlatStringOracle) {
    assert!(editor.line_count() >= 1, "editor always has >= 1 line");
    assert_eq!(editor.content().join("\n"), oracle.text);
    assert_eq!(editor.line_count(), oracle.text.split('\n').count());
    assert_eq!(
        editor.is_empty(),
        editor.content().iter().all(String::is_empty)
    );

    let line = editor.cursor_line();
    let col = editor.cursor_col();
    assert!(line < editor.line_count(), "cursor_line out of bounds");
    let line_str = &editor.content()[line];
    assert!(col <= line_str.len(), "cursor_col past end of line");
    assert!(
        line_str.is_char_boundary(col),
        "cursor_col {col} is not a UTF-8 char boundary in {line_str:?}"
    );
    assert_eq!((line, col), oracle.line_and_col());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn stateful_editor_matches_flat_string_oracle(
        ops in prop::collection::vec(op_strategy(), 1..80),
    ) {
        let mut editor = Editor::new();
        let mut oracle = FlatStringOracle::new();

        assert_editor_invariants(&editor, &oracle);

        for op in ops {
            match op {
                EditorOp::InsertChar(c) => {
                    editor.insert_char(c);
                    oracle.insert_char(c);
                }
                EditorOp::InsertStr(s) => {
                    editor.insert_str(&s);
                    oracle.insert_str(&s);
                }
                EditorOp::DeleteBack => {
                    editor.delete_back();
                    oracle.delete_back();
                }
                EditorOp::DeleteForward => {
                    editor.delete_forward();
                    oracle.delete_forward();
                }
                EditorOp::MoveLeft => {
                    editor.move_left();
                    oracle.move_left();
                }
                EditorOp::MoveRight => {
                    editor.move_right();
                    oracle.move_right();
                }
                EditorOp::MoveHome => {
                    editor.move_home();
                    oracle.move_home();
                }
                EditorOp::MoveEnd => {
                    editor.move_end();
                    oracle.move_end();
                }
                EditorOp::SetCursor(l, c) => {
                    editor.set_cursor(l, c);
                    oracle.set_cursor(l, c);
                }
                EditorOp::Submit => {
                    let e_sub = editor.submit();
                    let o_sub = oracle.submit();
                    prop_assert_eq!(e_sub, o_sub);
                }
                EditorOp::HistoryUp => {
                    editor.history_up();
                    oracle.history_up();
                }
                EditorOp::HistoryDown => {
                    editor.history_down();
                    oracle.history_down();
                }
                EditorOp::Clear => {
                    editor.clear();
                    oracle.clear();
                }
            }
            assert_editor_invariants(&editor, &oracle);
        }
    }

    /// Layout, visual cursor, and mouse clicks never panic and always land on valid UTF-8 char boundaries.
    #[test]
    fn layout_visual_cursor_and_clicks_stay_in_bounds_on_arbitrary_unicode(
        text in prop::collection::vec(char_strategy(), 0..64).prop_map(|cs| cs.into_iter().collect::<String>()),
        width in 0usize..24,
        indicator_len in 0usize..6,
        click_col in 0u16..30,
        click_row in 0u16..20,
    ) {
        let mut editor = Editor::new();
        editor.insert_str(&text);

        let visual_lines = editor.visual_line_count(width, indicator_len);
        prop_assert!(visual_lines >= editor.line_count());

        let (cx, cy) = editor.visual_cursor_position(width, indicator_len);
        if width > 0 {
            prop_assert!(usize::from(cx) < width);
            prop_assert!(usize::from(cy) <= visual_lines);
        }

        editor.click_to_cursor(click_col, click_row, width, indicator_len);
        let line = editor.cursor_line();
        let col = editor.cursor_col();
        prop_assert!(line < editor.line_count());
        prop_assert!(col <= editor.content()[line].len());
        prop_assert!(editor.content()[line].is_char_boundary(col));
    }

    /// `delete_word_back` never panics, always leaves cursor on a UTF-8 char boundary,
    /// and never increases line length.
    #[test]
    fn delete_word_back_preserves_char_boundaries_and_shrinks_or_keeps_length(
        text in prop::collection::vec(
            prop_oneof![
                char_strategy(),
                Just('\u{00a0}'),
                Just('\u{3000}'),
                Just('\t'),
            ],
            0..40,
        )
        .prop_map(|cs| cs.into_iter().collect::<String>()),
        col in 0usize..64,
    ) {
        let mut editor = Editor::new();
        editor.insert_str(&text);
        let line_idx = editor.cursor_line();
        editor.set_cursor(line_idx, col);
        let before_len = editor.content()[editor.cursor_line()].len();

        editor.delete_word_back();

        let after_line = &editor.content()[editor.cursor_line()];
        prop_assert!(after_line.len() <= before_len);
        prop_assert!(editor.cursor_col() <= after_line.len());
        prop_assert!(after_line.is_char_boundary(editor.cursor_col()));
    }
}
