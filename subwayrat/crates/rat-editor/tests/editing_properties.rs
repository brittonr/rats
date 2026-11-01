use rat_editor::Editor;
use unicode_segmentation::UnicodeSegmentation;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
const CHARS: &[char] = &['a', 'b', ' ', '中', 'é', '\u{301}', '\t', 'z', '\u{a0}'];
const OPS: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];

fn random_text(rng: &mut Rng, max: usize) -> String {
    (0..rng.below(max))
        .map(|_| CHARS[rng.below(CHARS.len())])
        .collect()
}

struct Model {
    lines: Vec<String>,
    line: usize,
    col: usize,
}

impl Model {
    fn insert_char(&mut self, c: char) {
        if c == '\n' {
            let remainder = self.lines[self.line].split_off(self.col);
            self.lines.insert(self.line + 1, remainder);
            self.line += 1;
            self.col = 0;
        } else {
            self.lines[self.line].insert(self.col, c);
            self.col += c.len_utf8();
        }
    }

    fn insert_str(&mut self, text: &str) {
        let mut rest = text;
        while let Some(position) = rest.find('\n') {
            let (head, tail) = rest.split_at(position);
            for c in head.chars() {
                self.insert_char(c);
            }
            self.insert_char('\n');
            rest = &tail[1..];
        }
        for c in rest.chars() {
            self.insert_char(c);
        }
    }

    fn delete_back(&mut self) {
        let start = self.lines[self.line][..self.col]
            .grapheme_indices(true)
            .next_back()
            .map(|(start, _)| start);
        if let Some(start) = start {
            self.lines[self.line].replace_range(start..self.col, "");
            self.col = start;
        } else if self.line > 0 {
            let joined = self.lines.remove(self.line);
            self.line -= 1;
            self.col = self.lines[self.line].len();
            self.lines[self.line].push_str(&joined);
        }
    }

    fn delete_forward(&mut self) {
        let end = self.lines[self.line][self.col..]
            .graphemes(true)
            .next()
            .map(|grapheme| self.col + grapheme.len());
        if let Some(end) = end {
            self.lines[self.line].replace_range(self.col..end, "");
        } else if self.line + 1 < self.lines.len() {
            let joined = self.lines.remove(self.line + 1);
            self.lines[self.line].push_str(&joined);
        }
    }

    fn delete_word_back(&mut self) {
        let before = &self.lines[self.line][..self.col];
        let trimmed = before.trim_end_matches(char::is_whitespace);
        let start = if trimmed.is_empty() {
            0
        } else {
            match trimmed.rfind(char::is_whitespace) {
                Some(position) => position + trimmed[position..].chars().next().unwrap().len_utf8(),
                None => 0,
            }
        };
        self.lines[self.line].replace_range(start..self.col, "");
        self.col = start;
    }

    fn move_left(&mut self) {
        let start = self.lines[self.line][..self.col]
            .grapheme_indices(true)
            .next_back()
            .map(|(start, _)| start);
        if let Some(start) = start {
            self.col = start;
        } else if self.line > 0 {
            self.line -= 1;
            self.col = self.lines[self.line].len();
        }
    }

    fn move_right(&mut self) {
        let end = self.lines[self.line][self.col..]
            .graphemes(true)
            .next()
            .map(|grapheme| self.col + grapheme.len());
        if let Some(end) = end {
            self.col = end;
        } else if self.line + 1 < self.lines.len() {
            self.line += 1;
            self.col = 0;
        }
    }
}

#[test]
fn editing_operations_match_an_independent_line_and_cursor_model() {
    let mut failures = Vec::new();
    for seed in 1..=400u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let base = random_text(&mut rng, 14);
        let mut editor = Editor::new();
        editor.content_mut().clear();
        editor
            .content_mut()
            .extend(base.split('\n').map(str::to_string));
        let mut model = Model {
            lines: editor.content().to_vec(),
            line: 0,
            col: 0,
        };
        let mut history = Vec::new();

        for step in 0..40 {
            let op = OPS[rng.below(OPS.len())];
            let before = (
                editor.content().to_vec(),
                editor.cursor_line(),
                editor.cursor_col(),
            );
            match op {
                0 => {
                    let c = CHARS[rng.below(CHARS.len())];
                    editor.insert_char(c);
                    model.insert_char(c);
                    history.push(format!("insert_char({c:?})"));
                }
                1 => {
                    let c = '\n';
                    editor.insert_char(c);
                    model.insert_char(c);
                    history.push("insert_char('\\n')".into());
                }
                2 => {
                    let text = random_text(&mut rng, 6);
                    editor.insert_str(&text);
                    model.insert_str(&text);
                    history.push(format!("insert_str({text:?})"));
                }
                3 => {
                    editor.delete_back();
                    model.delete_back();
                    history.push("delete_back".into());
                }
                4 => {
                    editor.delete_forward();
                    model.delete_forward();
                    history.push("delete_forward".into());
                }
                5 => {
                    editor.delete_word_back();
                    model.delete_word_back();
                    history.push("delete_word_back".into());
                }
                6 => {
                    editor.move_left();
                    model.move_left();
                    history.push("move_left".into());
                }
                7 => {
                    editor.move_right();
                    model.move_right();
                    history.push("move_right".into());
                }
                _ => {
                    if rng.below(2) == 0 {
                        editor.move_home();
                        model.col = 0;
                        history.push("move_home".into());
                    } else {
                        editor.move_end();
                        model.col = editor.content()[editor.cursor_line()].len();
                        history.push("move_end".into());
                    }
                }
            }
            if editor.content() != model.lines.as_slice()
                || editor.cursor_line() != model.line
                || editor.cursor_col() != model.col
            {
                failures.push(format!(
                    "seed {seed} step {step} after {:?}: editor {:?} {}:{} model {:?} {}:{}; before {before:?}; ops {history:?}",
                    history.last().unwrap(),
                    editor.content(),
                    editor.cursor_line(),
                    editor.cursor_col(),
                    model.lines,
                    model.line,
                    model.col
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty());
}
