//! Replays the renderer's output on a small terminal model to check *where* it lands.

use rat_inline::{InlineRenderer, InlineView, InlineWidget};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use std::iter::Peekable;
use std::str::Chars;
use unicode_width::UnicodeWidthChar;

/// Just enough of a terminal for the renderer's output: printable text with autowrap, `\n`
/// and `\r`, cursor moves (CUU, CUD, CUF, CUB, CHA, CUP), erase-below, and SGR and private
/// modes (ignored). A cell covered by a wide character is `'\0'`; overwriting either half of
/// a wide character blanks all of it, as terminals do.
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
        for cell in self.col..self.col + width {
            self.blank_wide_character_at(cell);
        }
        self.rows[self.row][self.col] = ch;
        for covered in 1..width {
            self.rows[self.row][self.col + covered] = '\0';
        }
        self.col += width;
    }

    /// Blanks the whole wide character that covers `cell`, if there is one.
    fn blank_wide_character_at(&mut self, cell: usize) {
        let row = &mut self.rows[self.row];
        let mut start = cell;
        while start > 0 && row[start] == '\0' {
            start -= 1;
        }
        let mut end = start + 1;
        while end < row.len() && row[end] == '\0' {
            end += 1;
        }
        if end - start > 1 {
            row[start..end].fill(' ');
        }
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

/// A leaf that paints fixed rows, one string per row, clipped to the area.
struct Rows(Vec<String>);

impl InlineWidget for Rows {
    fn height(&self, _width: u16) -> u16 {
        u16::try_from(self.0.len()).expect("small test content")
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        for (offset, row) in (0..area.height).zip(&self.0) {
            buf.set_stringn(
                area.x,
                area.y + offset,
                row,
                usize::from(area.width),
                Style::default(),
            );
        }
    }
}

/// Deterministic xorshift generator: the sequences below are tables, not flaky randomness.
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

/// Pieces that mix narrow, wide and blank cells, so rows change in the middle of wide characters.
const PIECES: [&str; 12] = [
    "a", "bc", "def", "x y", "中", "界x", "😀", " ", "  ", "-", "Q", "hello",
];

fn random_row(sequence: &mut Sequence, width: usize) -> String {
    let mut row = String::new();
    let target = sequence.below(width + 1);
    while unicode_width::UnicodeWidthStr::width(row.as_str()) < target {
        let piece = PIECES[sequence.below(PIECES.len())];
        let used = unicode_width::UnicodeWidthStr::width(row.as_str());
        if used + unicode_width::UnicodeWidthStr::width(piece) > width {
            break;
        }
        row.push_str(piece);
    }
    row
}

#[test]
fn random_frame_sequences_land_exactly_where_the_content_is() {
    const SCREEN_WIDTH: usize = 24;
    for seed in 1..=300 {
        let mut sequence = Sequence::new(seed);
        let mut width = 6 + sequence.below(18);
        let start = sequence.below(8);
        let mut screen = Screen::new(SCREEN_WIDTH, 60, start);
        for row in 0..start {
            screen.put_line(row, &format!("H{row}"));
        }
        let mut renderer = InlineRenderer::new(u16::try_from(width).expect("small"));
        let mut region_start = start;
        let mut claimed = 0;

        for frame in 0..10 {
            if sequence.below(6) == 0 {
                let resized = 6 + sequence.below(18);
                if resized != width {
                    // A new width starts a new region below the old output.
                    renderer.set_width(u16::try_from(resized).expect("small"));
                    width = resized;
                    region_start += claimed;
                    claimed = 0;
                }
            }
            let nodes: Vec<Vec<String>> = (0..sequence.below(4))
                .map(|_| {
                    (0..1 + sequence.below(3))
                        .map(|_| random_row(&mut sequence, width))
                        .collect()
                })
                .collect();
            let expected: Vec<String> = nodes
                .iter()
                .flatten()
                .map(|row| row.trim_end().to_string())
                .collect();
            renderer.rebuild(nodes.iter().fold(InlineView::new(), |view, rows| {
                view.push(Rows(rows.clone()))
            }));
            screen.feed(&renderer.render());

            let context = format!("seed {seed} frame {frame} width {width}");
            for row in 0..start {
                assert_eq!(screen.line(row), format!("H{row}"), "{context}: history");
            }
            for (offset, line) in expected.iter().enumerate() {
                let row = region_start + offset;
                assert_eq!(&screen.line(row), line, "{context}: row {row}");
            }
            // Whatever the previous frame left below the new content is erased.
            for row in region_start + expected.len()..=region_start + claimed.max(expected.len()) {
                assert_eq!(screen.line(row), "", "{context}: stale row {row}");
            }
            if !(expected.is_empty() && claimed == 0) {
                assert_eq!(
                    (screen.row, screen.col),
                    (region_start + expected.len(), 0),
                    "{context}: cursor"
                );
            }
            claimed = expected.len();
        }
    }
}

#[test]
fn random_commit_flows_keep_the_whole_document_contiguous() {
    use std::cell::RefCell;
    use std::rc::Rc;

    const SCREEN_HEIGHT: usize = 24;
    for seed in 1..=300 {
        let mut sequence = Sequence::new(seed);
        let mut screen = Screen::new(24, SCREEN_HEIGHT, sequence.below(6));
        let mut renderer = InlineRenderer::new(24);
        let committed: Rc<RefCell<Vec<String>>> = Rc::default();
        let sink = Rc::clone(&committed);
        renderer.on_commit(move |key| sink.borrow_mut().push(key.0.clone()));
        let viewport = u16::try_from(4 + sequence.below(8)).expect("small");
        let mut nodes: Vec<(String, Vec<String>)> = Vec::new();
        let mut live_from = 0;

        for step in 0..14 {
            for _ in 0..sequence.below(3) {
                let rows = (0..1 + sequence.below(3))
                    .map(|_| random_row(&mut sequence, 20))
                    .collect();
                nodes.push((format!("n{}", nodes.len()), rows));
            }
            renderer.rebuild(
                nodes[live_from..]
                    .iter()
                    .fold(InlineView::new(), |view, (key, rows)| {
                        view.keyed(key.clone(), Rows(rows.clone()))
                    }),
            );
            screen.feed(&renderer.render());

            // The document is every node, committed or live, in order, ending just above the
            // parked cursor: committing never moves, duplicates or drops printed rows.
            let document: Vec<String> = nodes
                .iter()
                .flat_map(|(_, rows)| rows.iter().map(|row| row.trim_end().to_string()))
                .collect();
            let parked = screen.row;
            for back in 1..=document.len().min(parked) {
                assert_eq!(
                    screen.line(parked - back),
                    document[document.len() - back],
                    "seed {seed} step {step}: {back} rows above the cursor"
                );
            }
            for row in parked..(parked + 3).min(SCREEN_HEIGHT) {
                assert_eq!(
                    screen.line(row),
                    "",
                    "seed {seed} step {step}: below the cursor"
                );
            }

            renderer.process_commits(viewport);
            live_from += committed.borrow_mut().drain(..).count();
        }
    }
}
