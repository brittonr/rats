//! Inline single-line text input widget.
//!
//! Unlike [`InputDialog`](crate::InputDialog) (which renders as a centered popup),
//! this widget renders within its given `Rect` — suitable for search boxes,
//! filter inputs, and other inline text fields.
//! The model stores UTF-8 byte cursor positions but moves and deletes whole
//! grapheme clusters. The renderer projects those positions to whole
//! graphemes and terminal-cell widths without changing model state.
//! Multi-match completion only extends the current text with complete
//! graphemes shared by every candidate; it never shortens or replaces it.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr;

pub type Completer = Box<dyn Fn(&str) -> Vec<String>>;

/// Pure data model for text input — no ratatui dependency.
///
/// Cursor positions are UTF-8 byte offsets. Navigation, Backspace, and Delete
/// act on extended grapheme clusters, including joined emoji and combining
/// sequences; inserting a scalar can join neighboring clusters.
pub struct TextInputModel {
    pub value: String,
    pub cursor_pos: usize,
    pub completer: Option<Completer>,
}

impl TextInputModel {
    pub fn new() -> Self {
        Self {
            value: String::new(),
            cursor_pos: 0,
            completer: None,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, v: &str) {
        self.value = v.to_string();
        self.cursor_pos = self.value.len();
    }

    pub fn type_char(&mut self, c: char) {
        // `value` and `cursor_pos` are public and may have been edited independently: insert at
        // the nearest valid boundary at or before the cursor instead of panicking in `insert`.
        let mut at = self.cursor_pos.min(self.value.len());
        while !self.value.is_char_boundary(at) {
            at -= 1;
        }
        self.value.insert(at, c);
        self.cursor_pos = at + c.len_utf8();
    }

    pub fn backspace(&mut self) {
        let Some((start, end)) = preceding_grapheme(&self.value, self.cursor_pos) else {
            return;
        };
        self.value.replace_range(start..end, "");
        self.cursor_pos = start;
    }

    pub fn delete(&mut self) {
        let Some((start, end)) = following_grapheme(&self.value, self.cursor_pos) else {
            return;
        };
        self.value.replace_range(start..end, "");
        self.cursor_pos = start;
    }

    pub fn move_left(&mut self) {
        self.cursor_pos = preceding_grapheme(&self.value, self.cursor_pos)
            .map(|(start, _)| start)
            .unwrap_or(0);
    }

    pub fn move_right(&mut self) {
        self.cursor_pos = following_grapheme(&self.value, self.cursor_pos)
            .map(|(_, end)| end)
            .unwrap_or(self.value.len());
    }

    pub fn move_home(&mut self) {
        self.cursor_pos = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor_pos = self.value.len();
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor_pos = 0;
    }

    /// Applies a unique completion or extends the input by a complete-grapheme
    /// prefix shared by multiple candidates. When that prefix does not extend
    /// the current value, both text and cursor stay unchanged. Returns the
    /// supplied candidates.
    pub fn complete(&mut self) -> Vec<String> {
        let Some(ref completer) = self.completer else {
            return Vec::new();
        };

        let matches = completer(&self.value);

        match matches.len() {
            0 => Vec::new(),
            1 => {
                // Single match: replace value and move cursor to end
                self.value = matches[0].clone();
                self.cursor_pos = self.value.len();
                matches
            }
            _ => {
                // Multiple matches: find longest common prefix
                let common_prefix = longest_common_prefix(&matches);
                if common_prefix.len() > self.value.len()
                    && common_prefix.starts_with(self.value.as_str())
                {
                    self.value = common_prefix;
                    self.cursor_pos = self.value.len();
                }
                matches
            }
        }
    }

    pub fn submit(&mut self) -> String {
        let val = std::mem::take(&mut self.value);
        self.cursor_pos = 0;
        val
    }
}

impl Default for TextInputModel {
    fn default() -> Self {
        Self::new()
    }
}

fn preceding_grapheme(value: &str, cursor: usize) -> Option<(usize, usize)> {
    value
        .grapheme_indices(true)
        .take_while(|(start, _)| *start < cursor)
        .last()
        .map(|(start, grapheme)| (start, start + grapheme.len()))
}

fn following_grapheme(value: &str, cursor: usize) -> Option<(usize, usize)> {
    value
        .grapheme_indices(true)
        .find(|(start, grapheme)| *start + grapheme.len() > cursor)
        .map(|(start, grapheme)| (start, start + grapheme.len()))
}

pub struct TextInput {
    pub model: TextInputModel,
    focused: bool,
    focused_border: Color,
    unfocused_border: Color,
    text_style: Style,
    cursor_style: Style,
    placeholder: String,
    placeholder_style: Style,
}

impl TextInput {
    pub fn new() -> Self {
        Self {
            model: TextInputModel::new(),
            focused: false,
            focused_border: Color::Cyan,
            unfocused_border: Color::DarkGray,
            text_style: Style::default().fg(Color::White),
            cursor_style: Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::SLOW_BLINK),
            placeholder: String::new(),
            placeholder_style: Style::default().fg(Color::DarkGray),
        }
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.model.set_value(&value.into());
        self
    }

    pub fn with_placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
        self
    }

    pub fn with_focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    pub fn with_focused_border(mut self, c: Color) -> Self {
        self.focused_border = c;
        self
    }

    pub fn with_unfocused_border(mut self, c: Color) -> Self {
        self.unfocused_border = c;
        self
    }

    pub fn with_text_style(mut self, s: Style) -> Self {
        self.text_style = s;
        self
    }

    pub fn with_completer(mut self, c: Completer) -> Self {
        self.model.completer = Some(c);
        self
    }

    // -- focus management --

    pub fn focus(&mut self) {
        self.focused = true;
    }

    pub fn blur(&mut self) {
        self.focused = false;
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    // -- delegation methods --

    pub fn value(&self) -> &str {
        self.model.value()
    }

    pub fn set_value(&mut self, v: &str) {
        self.model.set_value(v);
    }

    pub fn type_char(&mut self, c: char) {
        self.model.type_char(c);
    }

    pub fn backspace(&mut self) {
        self.model.backspace();
    }

    pub fn delete(&mut self) {
        self.model.delete();
    }

    pub fn move_left(&mut self) {
        self.model.move_left();
    }

    pub fn move_right(&mut self) {
        self.model.move_right();
    }

    pub fn move_home(&mut self) {
        self.model.move_home();
    }

    pub fn move_end(&mut self) {
        self.model.move_end();
    }

    pub fn clear(&mut self) {
        self.model.clear();
    }

    pub fn complete(&mut self) -> Vec<String> {
        self.model.complete()
    }

    pub fn submit(&mut self) -> String {
        self.model.submit()
    }

    // -- rendering --

    /// Render a grapheme-aligned viewport around the byte-based model cursor.
    ///
    /// A focused cursor keeps one visible cell even when its next grapheme is
    /// wider than the field; an unfocused field uses the full width for text.
    pub fn render(&self, frame: &mut Frame, area: Rect, block: Option<Block>) {
        let border_color = if self.focused {
            self.focused_border
        } else {
            self.unfocused_border
        };

        let block = block.unwrap_or_else(|| {
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
        });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let visible_width = usize::from(inner.width);

        // Empty + unfocused → placeholder
        if self.model.value.is_empty() && !self.focused {
            let shown = visible_cell_prefix(&self.placeholder, visible_width);
            let line = Line::from(Span::styled(shown, self.placeholder_style));
            frame.render_widget(Paragraph::new(line), inner);
            return;
        }

        let value = self.model.value.as_str();
        let (cursor_start, cursor_end, cursor_grapheme) = value
            .grapheme_indices(true)
            .find(|(start, grapheme)| *start + grapheme.len() > self.model.cursor_pos)
            .map_or((value.len(), value.len(), " "), |(start, grapheme)| {
                (start, start + grapheme.len(), grapheme)
            });

        let (cursor, cursor_width) = if self.focused {
            let width = UnicodeWidthStr::width(cursor_grapheme);
            if width == 0 || width > visible_width {
                (" ", 1)
            } else {
                (cursor_grapheme, width)
            }
        } else {
            ("", 0)
        };

        let (before, before_width) =
            visible_cell_suffix(&value[..cursor_start], visible_width - cursor_width);
        let after_start = if self.focused {
            cursor_end
        } else {
            cursor_start
        };
        let after = visible_cell_prefix(
            &value[after_start..],
            visible_width - before_width - cursor_width,
        );

        if self.focused {
            let spans = vec![
                Span::styled(before, self.text_style),
                Span::styled(cursor, self.cursor_style),
                Span::styled(after, self.text_style),
            ];
            frame.render_widget(Paragraph::new(Line::from(spans)), inner);
        } else {
            let shown = &value[cursor_start - before.len()..after_start + after.len()];
            let line = Line::from(Span::styled(shown, self.text_style));
            frame.render_widget(Paragraph::new(line), inner);
        }
    }
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new()
    }
}

fn visible_cell_prefix(text: &str, width: usize) -> &str {
    let mut end = 0;
    let mut used = 0;
    for (start, grapheme) in text.grapheme_indices(true) {
        let cells = UnicodeWidthStr::width(grapheme);
        if cells > width - used {
            break;
        }
        used += cells;
        end = start + grapheme.len();
    }
    &text[..end]
}

fn visible_cell_suffix(text: &str, width: usize) -> (&str, usize) {
    let mut start = text.len();
    let mut used = 0;
    for (index, grapheme) in text.grapheme_indices(true).rev() {
        let cells = UnicodeWidthStr::width(grapheme);
        if cells > width - used {
            break;
        }
        used += cells;
        start = index;
    }
    (&text[start..], used)
}

fn longest_common_prefix(strings: &[String]) -> String {
    let Some(first) = strings.first() else {
        return String::new();
    };
    let mut end = first.len();
    for candidate in strings.iter().skip(1) {
        let mut common = 0;
        for (left, right) in first[..end].graphemes(true).zip(candidate.graphemes(true)) {
            if left != right {
                break;
            }
            common += left.len();
        }
        end = common;
        if end == 0 {
            break;
        }
    }
    first[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    #[test]
    fn type_char_inserts_at_cursor() {
        let mut input = TextInput::new();
        input.type_char('a');
        input.type_char('b');
        input.type_char('c');
        assert_eq!(input.value(), "abc");
        assert_eq!(input.model.cursor_pos, 3);
    }

    #[test]
    fn type_char_mid_string() {
        let mut input = TextInput::new().with_value("ac");
        input.move_home();
        input.move_right(); // after 'a'
        input.type_char('b');
        assert_eq!(input.value(), "abc");
        assert_eq!(input.model.cursor_pos, 2);
    }

    #[test]
    fn typing_with_a_cursor_left_stale_by_direct_edits_does_not_panic() {
        // `value` and `cursor_pos` are public; every other operation tolerates a stale cursor.
        let mut past_the_end = TextInput::new().with_value("ab");
        past_the_end.model.value = "a".to_string();
        past_the_end.type_char('x');
        assert_eq!(past_the_end.value(), "ax");
        assert_eq!(past_the_end.model.cursor_pos, 2);

        // A byte offset inside "é" snaps back to the character's start.
        let mut inside_a_character = TextInput::new();
        inside_a_character.model.value = "héllo".to_string();
        inside_a_character.model.cursor_pos = 2;
        inside_a_character.type_char('x');
        assert_eq!(inside_a_character.value(), "hxéllo");
        assert_eq!(inside_a_character.model.cursor_pos, 2);
    }

    #[test]
    fn backspace_deletes_before_cursor() {
        let mut input = TextInput::new().with_value("abc");
        input.backspace();
        assert_eq!(input.value(), "ab");
        assert_eq!(input.model.cursor_pos, 2);
    }

    #[test]
    fn backspace_at_start_is_noop() {
        let mut input = TextInput::new().with_value("abc");
        input.move_home();
        input.backspace();
        assert_eq!(input.value(), "abc");
        assert_eq!(input.model.cursor_pos, 0);
    }

    #[test]
    fn delete_removes_at_cursor() {
        let mut input = TextInput::new().with_value("abc");
        input.move_home();
        input.delete();
        assert_eq!(input.value(), "bc");
        assert_eq!(input.model.cursor_pos, 0);
    }

    #[test]
    fn delete_at_end_is_noop() {
        let mut input = TextInput::new().with_value("abc");
        input.delete();
        assert_eq!(input.value(), "abc");
    }

    #[test]
    fn cursor_movement() {
        let mut input = TextInput::new().with_value("hello");
        assert_eq!(input.model.cursor_pos, 5);

        input.move_home();
        assert_eq!(input.model.cursor_pos, 0);

        input.move_right();
        assert_eq!(input.model.cursor_pos, 1);

        input.move_end();
        assert_eq!(input.model.cursor_pos, 5);

        input.move_left();
        assert_eq!(input.model.cursor_pos, 4);
    }

    #[test]
    fn move_left_at_start_stays() {
        let mut input = TextInput::new().with_value("x");
        input.move_home();
        input.move_left();
        assert_eq!(input.model.cursor_pos, 0);
    }

    #[test]
    fn move_right_at_end_stays() {
        let mut input = TextInput::new().with_value("x");
        input.move_right();
        assert_eq!(input.model.cursor_pos, 1);
    }

    #[test]
    fn submit_clears_and_returns() {
        let mut input = TextInput::new().with_value("query");
        let val = input.submit();
        assert_eq!(val, "query");
        assert_eq!(input.value(), "");
        assert_eq!(input.model.cursor_pos, 0);
    }

    #[test]
    fn clear_empties() {
        let mut input = TextInput::new().with_value("stuff");
        input.clear();
        assert_eq!(input.value(), "");
        assert_eq!(input.model.cursor_pos, 0);
    }

    #[test]
    fn set_value_puts_cursor_at_end() {
        let mut input = TextInput::new();
        input.set_value("hi");
        assert_eq!(input.value(), "hi");
        assert_eq!(input.model.cursor_pos, 2);
    }

    #[test]
    fn focus_and_blur() {
        let mut input = TextInput::new();
        assert!(!input.is_focused());
        input.focus();
        assert!(input.is_focused());
        input.blur();
        assert!(!input.is_focused());
    }

    #[test]
    fn placeholder_preserved() {
        let input = TextInput::new().with_placeholder("Search...");
        assert_eq!(input.placeholder, "Search...");
    }

    #[test]
    fn multibyte_chars() {
        let mut input = TextInput::new().with_value("café");
        // "café" = 5 bytes (é is 2 bytes)
        assert_eq!(input.model.cursor_pos, 5);

        input.backspace(); // remove 'é'
        assert_eq!(input.value(), "caf");
        assert_eq!(input.model.cursor_pos, 3);

        input.type_char('é');
        assert_eq!(input.value(), "café");
        assert_eq!(input.model.cursor_pos, 5);
    }

    #[test]
    fn delete_multibyte_mid() {
        let mut input = TextInput::new().with_value("aéb");
        input.move_home();
        input.move_right(); // past 'a', cursor at byte 1
        input.delete(); // remove 'é'
        assert_eq!(input.value(), "ab");
        assert_eq!(input.model.cursor_pos, 1);
    }

    #[test]
    fn navigation_and_deletion_keep_composed_graphemes_whole() {
        for grapheme in ["e\u{301}", "👩‍💻"] {
            let value = format!("a{grapheme}b");
            let mut input = TextInput::new().with_value(value.clone());
            input.move_home();
            input.move_right();
            assert_eq!(input.model.cursor_pos, 1);

            input.move_right();
            assert_eq!(input.model.cursor_pos, 1 + grapheme.len(), "{grapheme}");
            input.move_left();
            assert_eq!(input.model.cursor_pos, 1, "{grapheme}");

            input.move_right();
            input.backspace();
            assert_eq!(input.value(), "ab", "{grapheme}");
            assert_eq!(input.model.cursor_pos, 1);

            input.set_value(&value);
            input.move_home();
            input.move_right();
            input.delete();
            assert_eq!(input.value(), "ab", "{grapheme}");
            assert_eq!(input.model.cursor_pos, 1);
        }
    }

    #[test]
    fn insertion_that_joins_graphemes_keeps_backspace_atomic() {
        let mut input = TextInput::new().with_value("a👩💻b");
        input.move_home();
        input.move_right();
        input.move_right();
        input.type_char('\u{200d}');
        assert_eq!(input.value(), "a👩‍💻b");
        assert_eq!(input.model.cursor_pos, "a👩‍".len());

        input.backspace();

        assert_eq!(input.value(), "ab");
        assert_eq!(input.model.cursor_pos, 1);
    }

    #[test]
    fn rendered_cursor_advances_over_combining_grapheme_in_one_step() {
        let mut input = TextInput::new().with_value("e\u{301}a").with_focused(true);
        input.move_home();
        input.move_right();
        assert_eq!(input.model.cursor_pos, "e\u{301}".len());

        let buffer = render_text_input(&input);
        assert_eq!(buffer[(2, 1)].symbol(), "a");
        assert!(buffer[(2, 1)].modifier.contains(Modifier::SLOW_BLINK));
    }

    #[test]
    fn focused_cursor_stays_visible_after_wide_glyph_in_narrow_field() {
        let mut input = TextInput::new().with_value("界a").with_focused(true);
        input.move_home();
        input.move_right();
        assert_eq!(input.model.cursor_pos, "界".len());

        let buffer = render_text_input(&input);
        assert_eq!(buffer[(1, 1)].symbol(), "a");
        assert!(buffer[(1, 1)].modifier.contains(Modifier::SLOW_BLINK));

        input.set_value("界");
        let buffer = render_text_input(&input);
        assert!(buffer[(1, 1)].modifier.contains(Modifier::SLOW_BLINK));

        input.blur();
        let buffer = render_text_input(&input);
        assert_eq!(buffer[(1, 1)].symbol(), "界");
    }

    #[test]
    fn unfocused_combining_grapheme_and_ascii_both_fit_two_cells() {
        let input = TextInput::new().with_value("e\u{301}a");

        let buffer = render_text_input(&input);

        assert!(buffer[(1, 1)].symbol().starts_with('e'));
        assert_eq!(buffer[(2, 1)].symbol(), "a");
    }

    fn render_text_input(input: &TextInput) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(4, 3)).unwrap();
        terminal
            .draw(|frame| input.render(frame, frame.area(), None))
            .unwrap();
        terminal.backend().buffer().clone()
    }

    #[test]
    fn builder_chain() {
        let input = TextInput::new()
            .with_value("init")
            .with_placeholder("hint")
            .with_focused(true)
            .with_focused_border(Color::Green)
            .with_unfocused_border(Color::Red)
            .with_text_style(Style::default().fg(Color::Yellow));

        assert_eq!(input.value(), "init");
        assert!(input.is_focused());
        assert_eq!(input.placeholder, "hint");
        assert_eq!(input.focused_border, Color::Green);
        assert_eq!(input.unfocused_border, Color::Red);
    }

    #[test]
    fn complete_no_completer_returns_empty() {
        let mut input = TextInput::new().with_value("test");
        let matches = input.complete();
        assert!(matches.is_empty());
        assert_eq!(input.value(), "test");
    }

    #[test]
    fn complete_no_matches_returns_empty() {
        let mut input = TextInput::new()
            .with_value("xyz")
            .with_completer(Box::new(|_| vec![]));
        let matches = input.complete();
        assert!(matches.is_empty());
        assert_eq!(input.value(), "xyz");
    }

    #[test]
    fn complete_single_match_replaces_value() {
        let mut input = TextInput::new()
            .with_value("he")
            .with_completer(Box::new(|s| {
                if s.starts_with("he") {
                    vec!["hello".to_string()]
                } else {
                    vec![]
                }
            }));
        let matches = input.complete();
        assert_eq!(matches, vec!["hello"]);
        assert_eq!(input.value(), "hello");
        assert_eq!(input.model.cursor_pos, 5);
    }

    #[test]
    fn complete_multiple_matches_common_prefix() {
        let mut input = TextInput::new()
            .with_value("te")
            .with_completer(Box::new(|s| {
                if s.starts_with("te") {
                    vec![
                        "test".to_string(),
                        "testing".to_string(),
                        "temp".to_string(),
                    ]
                } else {
                    vec![]
                }
            }));
        let matches = input.complete();
        assert_eq!(matches, vec!["test", "testing", "temp"]);
        assert_eq!(input.value(), "te"); // common prefix is just "te"
    }

    #[test]
    fn complete_multiple_matches_longer_prefix() {
        let mut input = TextInput::new()
            .with_value("test")
            .with_completer(Box::new(|s| {
                if s.starts_with("test") {
                    vec!["testing".to_string(), "tester".to_string()]
                } else {
                    vec![]
                }
            }));
        let matches = input.complete();
        assert_eq!(matches, vec!["testing", "tester"]);
        assert_eq!(input.value(), "test"); // common prefix is still just "test"
    }

    #[test]
    fn multiple_completions_preserve_text_and_cursor_without_a_shared_extension() {
        for (typed, first, second) in [("teeth", "team", "test"), ("x", "alpha", "alpine")] {
            let mut input = TextInput::new()
                .with_value(typed)
                .with_completer(Box::new(move |_| vec![first.into(), second.into()]));
            input.move_left();
            let cursor = input.model.cursor_pos;

            input.complete();

            assert_eq!(input.value(), typed, "candidates: {first:?}, {second:?}");
            assert_eq!(input.model.cursor_pos, cursor);
        }
    }

    #[test]
    fn multiple_completions_never_insert_a_partial_grapheme() {
        for (first, second) in [
            ("e\u{301}clair", "e\u{302}cole"),
            ("👩‍💻 coding", "👩‍🔬 research"),
        ] {
            let mut input = TextInput::new().with_completer(Box::new(move |_| {
                vec![first.to_string(), second.to_string()]
            }));
            input.complete();
            assert_eq!(input.value(), "", "candidates: {first:?}, {second:?}");
            assert_eq!(input.model.cursor_pos, 0);
        }

        let mut input = TextInput::new()
            .with_value("e\u{301}")
            .with_completer(Box::new(|_| {
                vec!["e\u{301}clair".into(), "e\u{301}cole".into()]
            }));
        input.complete();
        assert_eq!(input.value(), "e\u{301}c");
        assert_eq!(input.model.cursor_pos, "e\u{301}c".len());
    }

    #[test]
    fn longest_common_prefix_empty() {
        assert_eq!(longest_common_prefix(&[]), "");
    }

    #[test]
    fn longest_common_prefix_single() {
        assert_eq!(longest_common_prefix(&["hello".to_string()]), "hello");
    }

    #[test]
    fn longest_common_prefix_multiple() {
        assert_eq!(
            longest_common_prefix(&[
                "test".to_string(),
                "testing".to_string(),
                "tester".to_string()
            ]),
            "test"
        );
    }

    #[test]
    fn longest_common_prefix_no_common() {
        assert_eq!(
            longest_common_prefix(&["abc".to_string(), "def".to_string()]),
            ""
        );
    }
}
