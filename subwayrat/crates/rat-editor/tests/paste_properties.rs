use rat_editor::Editor;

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
const CHARS: &[char] = &['a', 'b', ' ', '中', 'é', '\u{301}', '\n', 'z'];

fn random_text(rng: &mut Rng, max: usize) -> String {
    (0..rng.below(max))
        .map(|_| CHARS[rng.below(CHARS.len())])
        .collect()
}

fn set_cursor(editor: &mut Editor, line: usize, col: usize) {
    editor.set_cursor(line, col);
}

#[test]
fn pasting_matches_typing_the_same_characters() {
    let mut failures = Vec::new();
    for seed in 1..=400u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let base = random_text(&mut rng, 12);
        let paste = random_text(&mut rng, 8);
        let mut typed = Editor::new();
        typed.content_mut().clear();
        typed
            .content_mut()
            .extend(base.split('\n').map(str::to_string));
        let line = rng.below(typed.line_count());
        let mut col = rng.below(typed.content()[line].len() + 1);
        while !typed.content()[line].is_char_boundary(col) {
            col -= 1;
        }
        set_cursor(&mut typed, line, col);

        let mut pasted = Editor::new();
        pasted.content_mut().clear();
        pasted.content_mut().extend(typed.content().iter().cloned());
        set_cursor(&mut pasted, line, col);

        for c in paste.chars() {
            typed.insert_char(c);
        }
        pasted.insert_str(&paste);

        if typed.content() != pasted.content()
            || typed.cursor_line() != pasted.cursor_line()
            || typed.cursor_col() != pasted.cursor_col()
        {
            failures.push(format!(
                "seed {seed}: base {base:?} at {line}:{col} paste {paste:?} -> typed {:?} {}:{} vs pasted {:?} {}:{}",
                typed.content(), typed.cursor_line(), typed.cursor_col(), pasted.content(), pasted.cursor_line(), pasted.cursor_col()
            ));
        }
    }
    assert!(failures.is_empty());
}
