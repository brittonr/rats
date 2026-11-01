use rat_markdown::{MarkdownStyle, PlainHighlighter, render_markdown};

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

const FRAGMENTS: &[&str] = &[
    "#",
    "## ",
    "###",
    "- ",
    "* ",
    "1. ",
    "> ",
    "```",
    "~~~",
    "```rust",
    "---",
    "***",
    "|",
    "| a | b |",
    "|---|---|",
    "**bold**",
    "*it*",
    "`code`",
    "[link](http://x)",
    "![img](p.png)",
    "<div>",
    "&amp;",
    "\\",
    "  ",
    "\t",
    "    ",
    "é",
    "中",
    "😀",
    "\u{301}",
    "a",
    "text",
    "_",
    "__",
    "~~",
    "$x$",
    "$$",
    "[^1]: note",
    "[^1]",
    "- [ ] task",
    "- [x] done",
    "1)",
    "   > nested",
    "<!-- c -->",
    "\\*escaped\\*",
    "a  \nb",
];

#[test]
fn rendering_adversarial_markdown_does_not_panic() {
    for seed in 1..=2000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut text = String::new();
        for _ in 0..rng.below(30) {
            text.push_str(FRAGMENTS[rng.below(FRAGMENTS.len())]);
            if rng.below(3) != 0 {
                text.push('\n');
            }
        }
        let style = MarkdownStyle::from_base(ratatui::style::Style::default());
        let rendered =
            std::panic::catch_unwind(|| render_markdown(&text, &style, &PlainHighlighter));
        if rendered.is_err() {
            panic!("seed {seed}");
        }
    }
}
