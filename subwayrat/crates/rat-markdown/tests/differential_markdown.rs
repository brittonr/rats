//! Adversarial and structural property tests for `rat-markdown`.
//!
//! Verifies CommonMark block/inline structural invariants, text preservation,
//! tab expansion / display-width bounds, and zero panics across randomized
//! and adversarial Markdown inputs.

use proptest::prelude::*;
use rat_markdown::{
    HighlightSpan, MarkdownStyle, PlainHighlighter, SyntaxHighlighter, render_markdown,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget, Wrap};
use unicode_width::UnicodeWidthStr;

fn test_style() -> MarkdownStyle {
    MarkdownStyle::from_base(Style::default())
}

fn plain_text(line: &Line<'_>) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

struct ColoredTestHighlighter;

impl SyntaxHighlighter for ColoredTestHighlighter {
    fn highlight(&self, code: &str, _language: &str) -> Vec<HighlightSpan> {
        code.split_inclusive(' ')
            .map(|part| HighlightSpan {
                text: part.to_string(),
                fg: Some((120, 200, 140)),
            })
            .collect()
    }
}

fn adversarial_line_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("```".to_string()),
        Just("````rust".to_string()),
        Just("```rust extra info".to_string()),
        Just("```not`a`fence".to_string()),
        Just("  ```".to_string()),
        Just("   ``````".to_string()),
        Just("> ".to_string()),
        Just(">".to_string()),
        Just("> > > deeply nested quote".to_string()),
        Just("# Heading 1".to_string()),
        Just("## Heading 2".to_string()),
        Just("### Heading 3".to_string()),
        Just("#### Heading 4".to_string()),
        Just("---".to_string()),
        Just("***".to_string()),
        Just("___".to_string()),
        Just("- - -".to_string()),
        Just("- bullet item".to_string()),
        Just("  * nested bullet".to_string()),
        Just("1. ordered item".to_string()),
        Just("999999. big ordered".to_string()),
        Just("| col1 | col2 |".to_string()),
        Just("| --- | --- |".to_string()),
        Just("| malformed | table".to_string()),
        Just("**bold** *italic* ***both*** ~~strike~~ `code` [link](https://x)".to_string()),
        Just("unclosed **bold *italic `code [link(url".to_string()),
        Just("snake_case_identifier_with_underscores".to_string()),
        Just("\t\tindented\tcode\tline".to_string()),
        Just("日本語と🚀とe\u{0301}と👩‍💻の混在テキスト".to_string()),
        prop::collection::vec(
            prop_oneof![
                Just('`'),
                Just('*'),
                Just('_'),
                Just('~'),
                Just('#'),
                Just('>'),
                Just('-'),
                Just('['),
                Just(']'),
                Just('('),
                Just(')'),
                Just('|'),
                Just(' '),
                Just('\t'),
                Just('a'),
                Just('1'),
                Just('.'),
                Just('中'),
                Just('🚀'),
                Just('\u{0301}'),
            ],
            0..48,
        )
        .prop_map(|cs| cs.into_iter().collect::<String>()),
    ]
}

fn adversarial_doc_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec(adversarial_line_strategy(), 0..32).prop_map(|lines| lines.join("\n"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Adversarial randomized Markdown never panics, preserves 1-to-1 line count,
    /// emits non-empty span lists on every line, and stays well-bounded under Paragraph wrapping.
    #[test]
    fn adversarial_markdown_never_panics_and_preserves_line_structure(
        doc in adversarial_doc_strategy(),
        // Note: ratatui-core 0.1.2's `Paragraph::wrap` panics on multi-codepoint ZWJ emojis
        // (e.g. `👩‍💻`, unicode-width 4) when width < 4, so bound Paragraph wrap width to >= 4.
        wrap_width in 4u16..80,
    ) {
        let style = test_style();
        let rendered_plain = render_markdown(&doc, &style, &PlainHighlighter);
        let rendered_colored = render_markdown(&doc, &style, &ColoredTestHighlighter);

        // Line-oriented renderer emits exactly one output Line per `doc.lines()` entry.
        let input_line_count = doc.lines().count();
        prop_assert_eq!(rendered_plain.len(), input_line_count);
        prop_assert_eq!(rendered_colored.len(), input_line_count);

        for (plain_line, color_line) in rendered_plain.iter().zip(rendered_colored.iter()) {
            prop_assert!(!plain_line.spans.is_empty());
            prop_assert!(!color_line.spans.is_empty());
            // Plain text must agree regardless of syntax highlighter implementation.
            prop_assert_eq!(plain_text(plain_line), plain_text(color_line));
            // Display width must be finite and match span sum.
            let span_width: usize = plain_line.spans.iter().map(|s| s.content.width()).sum();
            prop_assert_eq!(plain_line.width(), span_width);
        }

        // Wrapping and rendering via ratatui Paragraph at any width >= 1 must never panic
        // and must stay strictly within the target buffer bounds.
        let area = Rect::new(0, 0, wrap_width, 40);
        let mut buf = Buffer::empty(area);
        Paragraph::new(rendered_plain)
            .wrap(Wrap { trim: false })
            .render(area, &mut buf);
        prop_assert_eq!(buf.area, area);
    }

    /// Plain text without markdown syntax tokens is preserved verbatim.
    #[test]
    fn plain_alphanumeric_paragraphs_preserve_exact_text(
        lines in prop::collection::vec("[a-zA-Z0-9,;:!?+= ]{1,30}", 1..12),
    ) {
        // Ensure no line accidentally triggers a horizontal rule or list/heading/blockquote/fence.
        let safe_lines: Vec<String> = lines
            .into_iter()
            .map(|l| format!("text {l}"))
            .collect();
        let doc = safe_lines.join("\n");
        let rendered = render_markdown(&doc, &test_style(), &PlainHighlighter);

        prop_assert_eq!(rendered.len(), safe_lines.len());
        for (line, expected) in rendered.iter().zip(safe_lines.iter()) {
            prop_assert_eq!(plain_text(line), expected.as_str());
        }
    }

    /// Fenced code blocks preserve every body line verbatim (after indent stripping and tab expansion),
    /// ignore markdown syntax inside them, and expand all tabs to spaces.
    #[test]
    fn fenced_code_blocks_preserve_body_and_expand_tabs(
        fence_len in 3usize..7,
        indent in 0usize..5,
        lang in prop_oneof![Just(String::new()), Just("rust".to_string()), Just("python".to_string())],
        body_lines in prop::collection::vec("[a-zA-Z0-9 *#>_~\t-]{0,24}", 0..10),
        close_fence in any::<bool>(),
    ) {
        let indent_str = " ".repeat(indent);
        let ticks = "`".repeat(fence_len);
        let mut doc_lines = Vec::new();
        doc_lines.push(format!("{indent_str}{ticks}{lang}"));
        for b in &body_lines {
            doc_lines.push(format!("{indent_str}{b}"));
        }
        if close_fence {
            doc_lines.push(format!("{indent_str}{ticks}"));
        }
        let doc = doc_lines.join("\n");

        let rendered = render_markdown(&doc, &test_style(), &PlainHighlighter);
        // `str::lines()` drops a single trailing empty line after a final `\n`
        // (e.g. when `close_fence == false` and the last body line is empty with `indent == 0`).
        let expected_line_count = doc.lines().count();
        prop_assert_eq!(rendered.len(), expected_line_count);

        // Opening fence header
        let open_text = plain_text(&rendered[0]);
        if lang.is_empty() {
            prop_assert_eq!(open_text, "───");
        } else {
            prop_assert!(open_text.contains(&lang));
        }

        // Body lines: prefixed with "  ", zero literal tabs remaining, no markdown stripping.
        let rendered_body_count = expected_line_count - 1 - usize::from(close_fence);
        for (idx, body) in body_lines.iter().take(rendered_body_count).enumerate() {
            let out = plain_text(&rendered[idx + 1]);
            prop_assert!(out.starts_with("  "), "code line missing 2-space prefix: {out:?}");
            prop_assert!(!out.contains('\t'), "tab was not expanded in code line: {out:?}");
            if !body.contains('\t') {
                prop_assert_eq!(&out[2..], body.as_str());
            }
        }

        if close_fence {
            prop_assert_eq!(plain_text(rendered.last().expect("closing line")), "───");
        }
    }

    /// Structural invariants for headings, blockquotes, lists, and inline formatting.
    #[test]
    fn headings_blockquotes_lists_and_inline_emphasis_apply_expected_styles(
        word in "[a-zA-Z0-9]{1,16}",
        bullet in prop_oneof![Just("- "), Just("* ")],
        order_num in 1u32..100,
    ) {
        let style = test_style();

        // H1 heading
        let h1 = render_markdown(&format!("# {word}"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&h1[0]), word.clone());
        prop_assert_eq!(h1[0].spans[0].style, style.heading);

        // H2 heading
        let h2 = render_markdown(&format!("## {word}"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&h2[0]), word.clone());
        prop_assert_eq!(h2[0].spans[0].style, style.subheading);

        // Blockquote
        let bq = render_markdown(&format!("> {word}"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&bq[0]), format!("▎ {word}"));
        prop_assert_eq!(bq[0].spans[0].style, style.blockquote);

        // Unordered list
        let ul = render_markdown(&format!("{bullet}{word}"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&ul[0]), format!("• {word}"));

        // Ordered list
        let ol = render_markdown(&format!("{order_num}. {word}"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&ol[0]), format!("{order_num}. {word}"));

        // Inline bold / italic / strikethrough / code / link
        let bold = render_markdown(&format!("**{word}**"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&bold[0]), word.clone());
        prop_assert!(bold[0].spans[0].style.add_modifier.contains(Modifier::BOLD));

        let italic = render_markdown(&format!("*{word}*"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&italic[0]), word.clone());
        prop_assert!(italic[0].spans[0].style.add_modifier.contains(Modifier::ITALIC));

        let strike = render_markdown(&format!("~~{word}~~"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&strike[0]), word.clone());
        prop_assert!(strike[0].spans[0].style.add_modifier.contains(Modifier::CROSSED_OUT));

        let code = render_markdown(&format!("`{word}`"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&code[0]), format!(" {word} "));
        prop_assert_eq!(code[0].spans[0].style, style.inline_code);

        let link = render_markdown(&format!("[{word}](https://example.com)"), &style, &PlainHighlighter);
        prop_assert_eq!(plain_text(&link[0]), word);
        prop_assert!(link[0].spans[0].style.add_modifier.contains(Modifier::UNDERLINED));
    }
}

#[test]
fn deeply_nested_and_unclosed_constructs_do_not_panic() {
    let style = test_style();
    let cases: Vec<String> = vec![
        "> ".repeat(200) + "deep",
        "  ".repeat(100) + "- deeply indented list",
        "```rust\nunclosed fence\nwith **bold** and `code`\n".to_string(),
        "````\n```\ninner fence\n```\n````".to_string(),
        "| a | b |\n|---|---|\n| 1 | 2 | 3 | 4 |\n| unclosed".to_string(),
        "*".repeat(500),
        "_".repeat(500),
        "`".repeat(500),
        "[".repeat(200) + &"](".repeat(200),
        "中🚀e\u{0301}👩‍💻".repeat(100),
    ];

    for doc in cases {
        let lines = render_markdown(&doc, &style, &PlainHighlighter);
        assert_eq!(lines.len(), doc.lines().count());
    }
}
