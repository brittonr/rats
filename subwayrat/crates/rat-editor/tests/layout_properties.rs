//! Seeded property tests: the editor's painted text, its click mapping and its cursor position
//! come from one layout, so they must agree for any text, width and prompt.

use rat_editor::{Editor, render_editor};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Deterministic xorshift generator: the cases below are tables, not flaky randomness.
struct Sequence(u64);

impl Sequence {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let value = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        usize::try_from(value % u64::try_from(bound).expect("small bound")).expect("fits")
    }
}

/// Words, blanks, wide and combining characters, control characters and unbreakable runs.
const FRAGMENTS: [&str; 36] = [
    "a",
    "b",
    "c",
    "x",
    "yz",
    "hello",
    "world",
    "wrapping",
    "q",
    "Z9",
    " ",
    " ",
    " ",
    "  ",
    "   ",
    "\t",
    "-",
    "_",
    ".",
    ",",
    "中",
    "界",
    "日本",
    "😀",
    "👩\u{200d}💻",
    "e\u{301}",
    "n\u{303}",
    "\u{200b}",
    "\u{a0}",
    "\u{1}",
    "\u{7f}",
    "ﬁ",
    "한",
    "ｱ",
    "averyveryverylongwordthatcannotfit",
    "https://example.com/some/long/path",
];

const PROMPTS: [&str; 7] = ["", "> ", "❯ ", "中 ", ">", ">>>>>> ", "ab"];

fn random_line(sequence: &mut Sequence) -> String {
    (0..sequence.below(14))
        .map(|_| FRAGMENTS[sequence.below(FRAGMENTS.len())])
        .collect()
}

fn cells(text: &str) -> usize {
    text.width()
}

/// Blanks paint nothing; ratatui counts a zero-width space as one and a no-break space as not.
fn is_blank(grapheme: &str) -> bool {
    grapheme == "\u{200b}" || (grapheme.chars().all(char::is_whitespace) && grapheme != "\u{a0}")
}

/// What the lines paint, in reading order: control characters and graphemes wider than the
/// row are skipped, blanks are not visible.
fn expected_graphemes(lines: &[String], width: usize) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.graphemes(true))
        .filter(|grapheme| {
            !grapheme.contains(char::is_control) && !is_blank(grapheme) && cells(grapheme) <= width
        })
        .map(str::to_string)
        .collect()
}

/// The visible prompt graphemes: the prompt is clipped to one cell less than the width.
fn visible_prompt_graphemes(prompt: &str, width: usize) -> Vec<String> {
    let usable = cells(prompt).min(width.saturating_sub(1));
    let mut used = 0;
    let mut kept = Vec::new();
    for grapheme in prompt.graphemes(true) {
        used += cells(grapheme);
        if used > usable {
            break;
        }
        if !grapheme.chars().all(char::is_whitespace) {
            kept.push(grapheme.to_string());
        }
    }
    kept
}

/// Painted non-blank symbols inside the border, in reading order.
fn painted_symbols(buffer: &Buffer, area: Rect) -> Vec<String> {
    let mut painted = Vec::new();
    for y in 1..area.height - 1 {
        let mut x = 1;
        while x < area.width - 1 {
            let symbol = buffer[(x, y)].symbol().to_string();
            let advance = u16::try_from(cells(&symbol).max(1)).expect("small");
            if symbol == "\u{a0}" || !symbol.trim().is_empty() {
                painted.push(symbol);
            }
            x += advance;
        }
    }
    painted
}

/// Renders `editor` and returns the painted buffer and the bordered area it filled.
fn paint(editor: &Editor, width: usize, prompt: &str) -> (Buffer, Rect) {
    let rows = editor.visual_line_count(width, cells(prompt)) + 4;
    let area = Rect::new(
        0,
        0,
        u16::try_from(width + 2).expect("small"),
        u16::try_from(rows.min(400)).expect("bounded"),
    );
    let mut terminal = Terminal::new(TestBackend::new(area.width, area.height)).expect("backend");
    terminal
        .draw(|frame| render_editor(frame, editor, area, prompt, Color::White, ""))
        .expect("draw");
    (terminal.backend().buffer().clone(), area)
}

fn check_painted_text(editor: &Editor, width: usize, prompt: &str) {
    let (buffer, area) = paint(editor, width, prompt);
    let mut expected = visible_prompt_graphemes(prompt, width);
    expected.extend(expected_graphemes(editor.content(), width));
    assert_eq!(painted_symbols(&buffer, area), expected, "painted text");
}

fn check_clicks(editor: &mut Editor, width: usize, prompt: &str) {
    let (buffer, area) = paint(editor, width, prompt);
    let indicator = cells(prompt);
    let prompt_cells = indicator.min(width.saturating_sub(1));
    for y in 1..area.height - 1 {
        let mut x = 1;
        while x < area.width - 1 {
            let symbol = buffer[(x, y)].symbol().to_string();
            let advance = u16::try_from(cells(&symbol).max(1)).expect("small");
            let on_prompt = y == 1 && usize::from(x - 1) < prompt_cells;
            if !symbol.trim().is_empty() && !on_prompt {
                editor.click_to_cursor(x - 1, y - 1, width, indicator);
                let line = &editor.content()[editor.cursor_line()];
                assert!(
                    line[editor.cursor_col()..].starts_with(symbol.as_str()),
                    "a click on {symbol:?} at ({}, {}) landed elsewhere",
                    x - 1,
                    y - 1
                );
            }
            x += advance;
        }
    }
}

fn check_cursor_positions(editor: &mut Editor, width: usize, prompt: &str) {
    let (buffer, _) = paint(editor, width, prompt);
    let indicator = cells(prompt);
    for line_index in 0..editor.content().len() {
        let line = editor.content()[line_index].clone();
        for (byte, grapheme) in line.grapheme_indices(true) {
            editor.set_cursor(line_index, byte);
            let (column, row) = editor.visual_cursor_position(width, indicator);
            let invisible = is_blank(grapheme)
                || grapheme.contains(char::is_control)
                || cells(grapheme) > width;
            if !invisible {
                assert_eq!(
                    buffer[(column + 1, row + 1)].symbol(),
                    grapheme,
                    "the cursor before {grapheme:?} (line {line_index}, byte {byte}) is elsewhere"
                );
            }
        }
    }
}

#[test]
fn painted_text_clicks_and_cursor_agree_for_random_text() {
    for seed in 1..=400 {
        let mut sequence = Sequence::new(seed);
        let text = (0..1 + sequence.below(3))
            .map(|_| random_line(&mut sequence))
            .collect::<Vec<_>>()
            .join("\n");
        let width = 1 + sequence.below(30);
        let prompt = PROMPTS[sequence.below(PROMPTS.len())];
        let mut editor = Editor::new();
        editor.insert_str(&text);

        let context = format!("seed {seed}, width {width}, prompt {prompt:?}, text {text:?}");
        let checks: [fn(&mut Editor, usize, &str); 3] = [
            |e, w, p| check_painted_text(e, w, p),
            check_clicks,
            check_cursor_positions,
        ];
        for check in checks {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                check(&mut editor, width, prompt);
            }));
            if let Err(payload) = outcome {
                let message = payload
                    .downcast_ref::<String>()
                    .map_or("panic", String::as_str);
                panic!("{context}: {message}");
            }
        }
    }
}

#[test]
fn random_edit_sequences_keep_the_cursor_on_a_character_boundary() {
    for seed in 1..=300 {
        let mut sequence = Sequence::new(seed);
        let mut editor = Editor::new();
        for step in 0..60 {
            match sequence.below(16) {
                0 => editor.insert_char(
                    ['a', 'é', '中', '😀', ' ', '\u{301}', '\u{200d}', '\n'][sequence.below(8)],
                ),
                1 => editor.insert_str(&random_line(&mut sequence)),
                2 => editor.delete_back(),
                3 => editor.delete_forward(),
                4 => editor.delete_word_back(),
                5 => editor.move_left(),
                6 => editor.move_right(),
                7 => editor.move_home(),
                8 => editor.move_end(),
                9 => editor.set_cursor(sequence.below(4), sequence.below(30)),
                10 => {
                    let (x, y) = (sequence.below(40), sequence.below(12));
                    let (width, indicator) = (sequence.below(20), sequence.below(8));
                    editor.click_to_cursor(
                        u16::try_from(x).expect("small"),
                        u16::try_from(y).expect("small"),
                        width,
                        indicator,
                    );
                }
                11 => {
                    let (width, indicator) = (sequence.below(20), sequence.below(8));
                    let _ = editor.visual_cursor_position(width, indicator);
                    let _ = editor.visual_line_count(width, indicator);
                }
                12 => {
                    let _ = editor.submit();
                }
                13 => editor.history_up(),
                14 => editor.history_down(),
                _ => editor.clear(),
            }
            let line = editor.cursor_line();
            assert!(
                line < editor.content().len(),
                "seed {seed} step {step}: line {line}"
            );
            let text = &editor.content()[line];
            let column = editor.cursor_col();
            assert!(
                column <= text.len() && text.is_char_boundary(column),
                "seed {seed} step {step}: byte {column} of {text:?}"
            );
        }
    }
}
