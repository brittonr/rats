//! Replays the renderer's output on a small terminal model to check *where* it lands.

use rat_inline::{InlineRenderer, InlineView};
use std::iter::Peekable;
use std::str::Chars;
use unicode_width::UnicodeWidthChar;

/// Just enough of a terminal for the renderer's output: printable text with autowrap, `\n`
/// and `\r`, cursor moves (CUU, CUD, CUF, CUB, CHA, CUP), erase-below, and SGR and private
/// modes (ignored). A cell covered by a wide character is `'\0'`.
struct Screen {
    width: usize,
    rows: Vec<Vec<char>>,
    row: usize,
    col: usize,
}

impl Screen {
    fn new(width: usize, height: usize, cursor_row: usize) -> Self {
        Self {
            width,
            rows: vec![vec![' '; width]; height],
            row: cursor_row,
            col: 0,
        }
    }

    /// Puts `text` on `row` without moving the cursor (content that was already there).
    fn put_line(&mut self, row: usize, text: &str) {
        for (col, ch) in text.chars().enumerate() {
            self.rows[row][col] = ch;
        }
    }

    fn feed(&mut self, bytes: &[u8]) {
        let text = String::from_utf8(bytes.to_vec()).expect("the renderer writes UTF-8");
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '\x1b' => self.escape(&mut chars),
                '\n' => self.line_feed(),
                '\r' => self.col = 0,
                _ => self.print(ch),
            }
        }
    }

    fn escape(&mut self, chars: &mut Peekable<Chars<'_>>) {
        assert_eq!(chars.next(), Some('['), "only CSI sequences are expected");
        let mut params = String::new();
        let final_byte = loop {
            let ch = chars.next().expect("a complete escape sequence");
            if ch.is_ascii_digit() || ch == ';' || ch == '?' {
                params.push(ch);
            } else {
                break ch;
            }
        };
        if params.starts_with('?') {
            return; // private modes: synchronized output
        }
        let numbers: Vec<usize> = params
            .split(';')
            .map(|part| part.parse().unwrap_or(0))
            .collect();
        let count = numbers[0].max(1);
        let last_row = self.rows.len() - 1;
        match final_byte {
            'm' => {}
            'A' => self.row = self.row.saturating_sub(count),
            'B' => self.row = (self.row + count).min(last_row),
            'C' => self.col = (self.col + count).min(self.width - 1),
            'D' => self.col = self.col.saturating_sub(count),
            'G' => self.col = (count - 1).min(self.width - 1),
            'H' => {
                self.row = (numbers[0].max(1) - 1).min(last_row);
                self.col = (numbers.get(1).copied().unwrap_or(1).max(1) - 1).min(self.width - 1);
            }
            'J' => {
                for col in self.col..self.width {
                    self.rows[self.row][col] = ' ';
                }
                for row in self.row + 1..=last_row {
                    self.rows[row] = vec![' '; self.width];
                }
            }
            other => panic!("unexpected escape sequence final byte {other:?} ({params:?})"),
        }
    }

    fn line_feed(&mut self) {
        if self.row + 1 == self.rows.len() {
            self.rows.remove(0);
            self.rows.push(vec![' '; self.width]);
        } else {
            self.row += 1;
        }
    }

    fn print(&mut self, ch: char) {
        let width = ch.width().unwrap_or(1).max(1);
        if self.col + width > self.width {
            self.col = 0;
            self.line_feed();
        }
        self.rows[self.row][self.col] = ch;
        for covered in 1..width {
            self.rows[self.row][self.col + covered] = '\0';
        }
        self.col += width;
    }

    /// The visible text of `row`, without trailing blanks.
    fn line(&self, row: usize) -> String {
        let text: String = self.rows[row].iter().filter(|ch| **ch != '\0').collect();
        text.trim_end().to_string()
    }
}

#[test]
fn rows_land_under_the_starting_line_not_at_the_top_of_the_screen() {
    // The region starts at row 12, below a prompt, with older output at the top.
    let mut screen = Screen::new(10, 30, 12);
    screen.put_line(0, "history");
    screen.put_line(11, "$ prompt");
    let mut renderer = InlineRenderer::new(10);
    renderer.rebuild(InlineView::new().text("ab").text("cd"));

    screen.feed(&renderer.render());

    assert_eq!(screen.line(0), "history");
    assert_eq!(screen.line(11), "$ prompt");
    assert_eq!(screen.line(12), "ab");
    assert_eq!(screen.line(13), "cd");
    // Parked one row below the region, where the next frame's growth starts from.
    assert_eq!((screen.row, screen.col), (14, 0));

    // An incremental frame changes only its own cell, in place.
    renderer.rebuild(InlineView::new().text("ab").text("cX"));
    screen.feed(&renderer.render());
    assert_eq!(
        (screen.line(12), screen.line(13)),
        ("ab".into(), "cX".into())
    );
    assert_eq!((screen.row, screen.col), (14, 0));

    // Growth appends under the region.
    renderer.rebuild(InlineView::new().text("ab").text("cX").text("ef"));
    screen.feed(&renderer.render());
    assert_eq!(screen.line(14), "ef");
    assert_eq!(screen.line(0), "history");
    assert_eq!((screen.row, screen.col), (15, 0));
}

#[test]
fn a_wide_character_does_not_push_the_rest_of_its_row_to_the_right() {
    let mut screen = Screen::new(4, 30, 5);
    let mut renderer = InlineRenderer::new(4);
    renderer.rebuild(InlineView::new().text("界a"));

    screen.feed(&renderer.render());

    // The blank cell the buffer keeps after a two-column character must not be written.
    assert_eq!(screen.line(5), "界a");
    assert_eq!(screen.line(6), "", "nothing wrapped onto the next row");

    // A later change after the wide character still lands in its own column.
    renderer.rebuild(InlineView::new().text("界b"));
    screen.feed(&renderer.render());
    assert_eq!(screen.line(5), "界b");
    assert_eq!(screen.line(6), "");
}

#[test]
fn shrinking_content_erases_the_rows_it_no_longer_uses() {
    let mut screen = Screen::new(10, 30, 12);
    let mut renderer = InlineRenderer::new(10);
    renderer.rebuild(InlineView::new().text("one").text("two").text("three"));
    screen.feed(&renderer.render());
    assert_eq!(screen.line(14), "three");

    renderer.rebuild(InlineView::new().text("one"));
    screen.feed(&renderer.render());

    assert_eq!(screen.line(12), "one");
    assert_eq!(screen.line(13), "", "vacated row");
    assert_eq!(screen.line(14), "", "vacated row");
    assert_eq!(
        (screen.row, screen.col),
        (13, 0),
        "parked below the remaining row"
    );

    // The region grows again from where it now ends.
    renderer.rebuild(InlineView::new().text("one").text("TWO"));
    screen.feed(&renderer.render());
    assert_eq!(screen.line(13), "TWO");
    assert_eq!((screen.row, screen.col), (14, 0));

    // Content that disappears altogether takes its rows with it.
    renderer.rebuild(InlineView::new());
    screen.feed(&renderer.render());
    assert_eq!(
        (screen.line(12), screen.line(13)),
        (String::new(), String::new())
    );
    assert_eq!((screen.row, screen.col), (12, 0));
}

#[test]
fn a_width_change_redraws_the_whole_frame() {
    let mut screen = Screen::new(50, 30, 5);
    let mut renderer = InlineRenderer::new(40);
    renderer.rebuild(InlineView::new().text("Hello"));
    screen.feed(&renderer.render());
    assert_eq!(screen.line(5), "Hello");

    // The terminal was resized wider: the next frame is a full redraw in a new region below
    // the old output (the terminal re-wrapped that), not a diff against the 40-column frame.
    renderer.set_width(50);
    renderer.rebuild(InlineView::new().text("Hello"));
    screen.feed(&renderer.render());

    assert_eq!(screen.line(6), "Hello");
    assert_eq!((screen.row, screen.col), (7, 0));
}

#[test]
fn committed_nodes_stay_on_screen_and_the_live_region_continues_below_them() {
    let mut screen = Screen::new(10, 40, 0);
    let mut renderer = InlineRenderer::new(10);
    let names: Vec<String> = (0..21).map(|number| format!("n{number}")).collect();
    let view_of = |range: std::ops::Range<usize>| {
        names[range]
            .iter()
            .fold(InlineView::new(), |view, name| view.text(name.as_str()))
    };
    renderer.rebuild(view_of(0..20));
    screen.feed(&renderer.render());

    // Everything above the last five rows is committed: it stays as printed history and the
    // region it came from is no longer the renderer's to redraw.
    renderer.process_commits(5);
    assert_eq!(renderer.node_count(), 5);

    // The survivors plus one new line: the new row goes below them, history is untouched.
    renderer.rebuild(view_of(15..21));
    screen.feed(&renderer.render());

    for row in 0..21 {
        assert_eq!(screen.line(row), format!("n{row}"), "row {row}");
    }
    assert_eq!((screen.row, screen.col), (21, 0));
}
