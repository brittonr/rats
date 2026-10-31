//! Markdown parser — converts markdown text into a block/inline AST.

/// Block-level markdown element.
///
/// `Block::OrderedList` also carries the number of its first item (`start`), which the renderer
/// puts on the list element.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading { level: u8, inlines: Vec<Inline> },
    Paragraph { inlines: Vec<Inline> },
    CodeBlock { language: Option<String>, code: String },
    Blockquote { blocks: Vec<Block> },
    UnorderedList { items: Vec<Vec<Inline>> },
    OrderedList { start: u32, items: Vec<Vec<Inline>> },
    HorizontalRule,
}

/// Inline markdown element.
#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    BoldItalic(Vec<Inline>),
    Code(String),
    Link { text: String, url: String },
    Image { alt: String, url: String },
}

/// Deepest nesting of block quotes. Quotes are parsed recursively and the resulting tree is
/// rendered and dropped recursively, so untrusted input must not choose the depth.
const MAX_BLOCKQUOTE_DEPTH: usize = 32;

/// Parse markdown text into a list of blocks.
pub fn parse_markdown(input: &str) -> Vec<Block> {
    parse_blocks(input, 0)
}

/// Parses `input`, which lies inside `quote_depth` levels of block quote.
fn parse_blocks(input: &str, quote_depth: usize) -> Vec<Block> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        // Blank line — skip.
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        // Horizontal rule.
        let trimmed = line.trim();
        if (trimmed.starts_with("---") || trimmed.starts_with("***") || trimmed.starts_with("___"))
            && trimmed.chars().all(|c| c == '-' || c == '*' || c == '_' || c == ' ')
            && trimmed.len() >= 3
        {
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        // Heading.
        if let Some(rest) = try_heading(line) {
            blocks.push(rest);
            i += 1;
            continue;
        }

        // Fenced code block.
        if let Some(fence) = fence_opening(trimmed) {
            let language = if fence.info.is_empty() {
                None
            } else {
                Some(fence.info.to_string())
            };
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() {
                if fence_closes(lines[i].trim(), fence.length) {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            blocks.push(Block::CodeBlock {
                language,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Blockquote.
        if trimmed.starts_with("> ") || trimmed == ">" {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let l = lines[i].trim();
                if let Some(quote_line) = l.strip_prefix("> ") {
                    quote_lines.push(quote_line);
                } else if l == ">" {
                    quote_lines.push("");
                } else {
                    break;
                }
                i += 1;
            }
            let quoted = quote_lines.join("\n");
            let inner = if quote_depth + 1 < MAX_BLOCKQUOTE_DEPTH {
                parse_blocks(&quoted, quote_depth + 1)
            } else {
                // At the bound the rest of the quote stays text.
                vec![Block::Paragraph {
                    inlines: parse_inlines(&quoted),
                }]
            };
            blocks.push(Block::Blockquote { blocks: inner });
            continue;
        }

        // Unordered list.
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            let mut items = Vec::new();
            while i < lines.len() {
                let l = lines[i].trim();
                if l.starts_with("- ") || l.starts_with("* ") || l.starts_with("+ ") {
                    items.push(parse_inlines(&l[2..]));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::UnorderedList { items });
            continue;
        }

        // Ordered list.
        if is_ordered_list_item(trimmed) {
            let (start, first_item) = strip_ordered_prefix(trimmed).expect("checked above");
            let mut items = vec![parse_inlines(first_item)];
            i += 1;
            loop {
                // Blank lines make a list loose; they do not end it while another item follows.
                let mut next = i;
                while next < lines.len() && lines[next].trim().is_empty() {
                    next += 1;
                }
                let Some((_, rest)) = lines.get(next).and_then(|line| strip_ordered_prefix(line.trim())) else {
                    i = next;
                    break;
                };
                items.push(parse_inlines(rest));
                i = next + 1;
            }
            blocks.push(Block::OrderedList { start, items });
            continue;
        }

        // Paragraph (collect contiguous non-blank, non-special lines).
        let mut para_text = String::new();
        while i < lines.len() {
            let l = lines[i];
            let lt = l.trim();
            if lt.is_empty()
                || try_heading(l).is_some()
                || fence_opening(lt).is_some()
                || lt.starts_with("> ")
                || lt.starts_with("- ")
                || lt.starts_with("* ")
                || lt.starts_with("+ ")
                || is_ordered_list_item(lt)
                || is_horizontal_rule(lt)
            {
                break;
            }
            if !para_text.is_empty() {
                para_text.push(' ');
            }
            para_text.push_str(l);
            i += 1;
        }
        if !para_text.is_empty() {
            blocks.push(Block::Paragraph {
                inlines: parse_inlines(&para_text),
            });
        }
    }

    blocks
}

fn try_heading(line: &str) -> Option<Block> {
    let trimmed = line.trim_start();
    let level = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&level) && trimmed.as_bytes().get(level) == Some(&b' ') {
        let text = &trimmed[level + 1..];
        Some(Block::Heading {
            level: level as u8,
            inlines: parse_inlines(text),
        })
    } else {
        None
    }
}

fn is_horizontal_rule(s: &str) -> bool {
    (s.starts_with("---") || s.starts_with("***") || s.starts_with("___"))
        && s.chars().all(|c| c == '-' || c == '*' || c == '_' || c == ' ')
        && s.len() >= 3
}

/// An opening code fence: at least three backticks whose info string holds no backtick.
struct Fence<'a> {
    length: usize,
    info: &'a str,
}

fn fence_opening(line: &str) -> Option<Fence<'_>> {
    let length = line.bytes().take_while(|&byte| byte == b'`').count();
    let info = line.get(length..)?.trim();
    // A backtick fence's info string may not contain a backtick: such a line is a paragraph.
    (length >= 3 && !info.contains('`')).then_some(Fence { length, info })
}

/// A closing fence is a run of at least as many backticks as the opener, and nothing else.
fn fence_closes(line: &str, length: usize) -> bool {
    line.len() >= length && line.bytes().all(|byte| byte == b'`')
}

fn is_ordered_list_item(s: &str) -> bool {
    strip_ordered_prefix(s).is_some()
}

/// Splits `"3. text"` into its number and `"text"`; a marker is one to nine digits.
fn strip_ordered_prefix(s: &str) -> Option<(u32, &str)> {
    let dot_pos = s.find(". ")?;
    let prefix = &s[..dot_pos];
    if prefix.chars().all(|c| c.is_ascii_digit()) && !prefix.is_empty() {
        Some((prefix.parse().ok()?, &s[dot_pos + 2..]))
    } else {
        None
    }
}

/// Parse inline markdown elements from a text fragment.
pub fn parse_inlines(input: &str) -> Vec<Inline> {
    let mut result = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut buf = String::new();

    while i < chars.len() {
        // A backslash escapes ASCII punctuation, so `\*` stays a literal asterisk.
        if chars[i] == '\\'
            && let Some(&escaped) = chars.get(i + 1)
            && escaped.is_ascii_punctuation()
        {
            buf.push(escaped);
            i += 2;
            continue;
        }

        // Image: ![alt](url)
        if chars[i] == '!'
            && i + 1 < chars.len()
            && chars[i + 1] == '['
            && let Some((alt, url, end)) = try_link_or_image(&chars, i + 1)
        {
            flush_text(&mut buf, &mut result);
            result.push(Inline::Image { alt, url });
            i = end;
            continue;
        }

        // Link: [text](url)
        if chars[i] == '['
            && let Some((text, url, end)) = try_link_or_image(&chars, i)
        {
            flush_text(&mut buf, &mut result);
            result.push(Inline::Link { text, url });
            i = end;
            continue;
        }

        // Inline code: `...`
        if chars[i] == '`'
            && let Some((code, end)) = try_backtick(&chars, i)
        {
            flush_text(&mut buf, &mut result);
            result.push(Inline::Code(code));
            i = end;
            continue;
        }

        // Bold-italic: ***...*** or ___...___
        if i + 2 < chars.len()
            && chars[i] == chars[i + 1]
            && chars[i] == chars[i + 2]
            && (chars[i] == '*' || chars[i] == '_')
            && can_open_emphasis(&chars, i, 3)
        {
            let marker = chars[i];
            if let Some((inner, end)) = try_delimited(&chars, i + 3, marker, 3) {
                flush_text(&mut buf, &mut result);
                result.push(Inline::BoldItalic(parse_inlines(&inner)));
                i = end;
                continue;
            }
        }

        // Bold: **...** or __...__
        if i + 1 < chars.len()
            && chars[i] == chars[i + 1]
            && (chars[i] == '*' || chars[i] == '_')
            && can_open_emphasis(&chars, i, 2)
        {
            let marker = chars[i];
            if let Some((inner, end)) = try_delimited(&chars, i + 2, marker, 2) {
                flush_text(&mut buf, &mut result);
                result.push(Inline::Bold(parse_inlines(&inner)));
                i = end;
                continue;
            }
        }

        // Italic: *...* or _..._
        if (chars[i] == '*' || chars[i] == '_') && can_open_emphasis(&chars, i, 1) {
            let marker = chars[i];
            if let Some((inner, end)) = try_delimited(&chars, i + 1, marker, 1) {
                flush_text(&mut buf, &mut result);
                result.push(Inline::Italic(parse_inlines(&inner)));
                i = end;
                continue;
            }
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush_text(&mut buf, &mut result);
    result
}

fn flush_text(buf: &mut String, result: &mut Vec<Inline>) {
    if !buf.is_empty() {
        result.push(Inline::Text(buf.clone()));
        buf.clear();
    }
}

/// A delimiter opens emphasis only when text follows it: `2 * 3` keeps its asterisks. Underscore
/// emphasis must also start at a word boundary, so `snake_case_name` stays plain text.
fn can_open_emphasis(chars: &[char], index: usize, count: usize) -> bool {
    let text_follows = chars.get(index + count).is_some_and(|next| !next.is_whitespace());
    text_follows && (chars[index] != '_' || index == 0 || !chars[index - 1].is_alphanumeric())
}

/// A delimiter closes emphasis only after text, only as a run of exactly `count` markers (so the
/// inner `**` of `*a **b** c*` cannot close the outer `*`), and for `_` not before a word.
fn can_close_emphasis(chars: &[char], index: usize, marker: char, count: usize) -> bool {
    let text_precedes = index > 0 && !chars[index - 1].is_whitespace();
    let run_length = chars[index..].iter().take_while(|character| **character == marker).count();
    let starts_run = index == 0 || chars[index - 1] != marker;
    text_precedes
        && starts_run
        && run_length == count
        && (marker != '_' || !chars.get(index + count).is_some_and(|next| next.is_alphanumeric()))
}

/// Try to parse `count` repetitions of `marker` as a closing delimiter,
/// starting at `start` in `chars`. Returns (inner text, index after closing delimiter).
fn try_delimited(chars: &[char], start: usize, marker: char, count: usize) -> Option<(String, usize)> {
    let mut j = start;
    while j + count <= chars.len() {
        let all_match = (0..count).all(|k| chars[j + k] == marker);
        if all_match && can_close_emphasis(chars, j, marker, count) {
            let inner: String = chars[start..j].iter().collect();
            if !inner.is_empty() {
                return Some((inner, j + count));
            }
        }
        j += 1;
    }
    None
}

fn try_backtick(chars: &[char], start: usize) -> Option<(String, usize)> {
    let length = chars[start..].iter().take_while(|character| **character == '`').count();
    let mut j = start + length;
    while j < chars.len() {
        if chars[j] == '`' {
            let run = chars[j..].iter().take_while(|character| **character == '`').count();
            if run == length {
                let code: String = chars[start + length..j].iter().collect();
                // A single space on both sides only separates the content from the delimiters.
                let code = code
                    .strip_prefix(' ')
                    .and_then(|inner| inner.strip_suffix(' '))
                    .filter(|inner| !inner.is_empty())
                    .map_or(code.clone(), str::to_string);
                return Some((code, j + run));
            }
            j += run;
            continue;
        }
        j += 1;
    }
    None
}

fn try_link_or_image(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    // start should point at '['
    if chars[start] != '[' {
        return None;
    }
    let mut j = start + 1;
    // Find closing ]
    while j < chars.len() && chars[j] != ']' {
        j += 1;
    }
    if j >= chars.len() {
        return None;
    }
    let text: String = chars[start + 1..j].iter().collect();
    j += 1; // skip ]
    if j >= chars.len() || chars[j] != '(' {
        return None;
    }
    j += 1; // skip (
    let url_start = j;
    while j < chars.len() && chars[j] != ')' {
        j += 1;
    }
    if j >= chars.len() {
        return None;
    }
    let url: String = chars[url_start..j].iter().collect();
    Some((text, url, j + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_levels() {
        let blocks = parse_markdown("# H1\n## H2\n### H3");
        assert_eq!(blocks.len(), 3);
        match &blocks[0] {
            Block::Heading { level, .. } => assert_eq!(*level, 1),
            _ => panic!("expected heading"),
        }
    }

    #[test]
    fn code_block() {
        let blocks = parse_markdown("```rust\nfn main() {}\n```");
        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::CodeBlock { language, code } => {
                assert_eq!(language.as_deref(), Some("rust"));
                assert_eq!(code, "fn main() {}");
            }
            _ => panic!("expected code block"),
        }
    }

    #[test]
    fn a_backtick_in_the_info_string_is_not_a_fence() {
        // CommonMark: a backtick fence's info string may not contain a backtick, so this line
        // starts a paragraph with a code span instead of swallowing the rest of the document.
        let blocks = parse_markdown("```ls -la```\n\nThen check the output.");

        assert_eq!(blocks.len(), 2, "{blocks:?}");
        match &blocks[0] {
            Block::Paragraph { inlines } => {
                assert!(matches!(inlines.first(), Some(Inline::Code(code)) if code == "ls -la"));
            }
            other => panic!("expected a paragraph, got {other:?}"),
        }
        assert!(matches!(&blocks[1], Block::Paragraph { .. }), "{blocks:?}");
    }

    #[test]
    fn a_longer_fence_holds_inner_fences() {
        let blocks = parse_markdown("````md\n```rust\nfn main() {}\n```\n````");

        assert_eq!(blocks.len(), 1, "{blocks:?}");
        match &blocks[0] {
            Block::CodeBlock { language, code } => {
                assert_eq!(language.as_deref(), Some("md"));
                assert_eq!(code, "```rust\nfn main() {}\n```");
            }
            other => panic!("expected a code block, got {other:?}"),
        }
    }

    #[test]
    fn bold_italic_inline() {
        let inlines = parse_inlines("hello **bold** and *italic*");
        assert_eq!(inlines.len(), 4);
        assert!(matches!(&inlines[1], Inline::Bold(..)));
        assert!(matches!(&inlines[3], Inline::Italic(..)));
    }

    #[test]
    fn underscores_inside_words_are_not_emphasis() {
        let text = "call snake_case_name or MAX_VALUE_LIMIT now";

        assert_eq!(parse_inlines(text), vec![Inline::Text(text.to_string())]);
        // Emphasis at word boundaries still works.
        let inlines = parse_inlines("an _italic_ word and __bold__ too");
        assert!(matches!(&inlines[1], Inline::Italic(..)));
        assert!(matches!(&inlines[3], Inline::Bold(..)));
    }

    #[test]
    fn a_delimiter_next_to_whitespace_is_literal() {
        let text = "2 * 3 * 4";

        assert_eq!(parse_inlines(text), vec![Inline::Text(text.to_string())]);
        assert_eq!(parse_inlines("a _ b _ c"), vec![Inline::Text("a _ b _ c".to_string())]);
    }

    #[test]
    fn bold_inside_italic_keeps_both() {
        assert_eq!(
            parse_inlines("*a **b** c*"),
            vec![Inline::Italic(vec![
                Inline::Text("a ".to_string()),
                Inline::Bold(vec![Inline::Text("b".to_string())]),
                Inline::Text(" c".to_string()),
            ])]
        );
    }

    #[test]
    fn a_backslash_escapes_punctuation() {
        assert_eq!(parse_inlines("\\*not emphasis\\*"), vec![Inline::Text("*not emphasis*".to_string())]);
    }

    #[test]
    fn inline_code() {
        let inlines = parse_inlines("use `foo::bar` here");
        assert_eq!(inlines.len(), 3);
        assert!(matches!(&inlines[1], Inline::Code(s) if s == "foo::bar"));
    }

    #[test]
    fn link() {
        let inlines = parse_inlines("see [docs](https://example.com) ok");
        assert!(matches!(&inlines[1], Inline::Link { text, url } if text == "docs" && url == "https://example.com"));
    }

    #[test]
    fn image() {
        let inlines = parse_inlines("![alt](img.png)");
        assert!(matches!(&inlines[0], Inline::Image { alt, url } if alt == "alt" && url == "img.png"));
    }

    #[test]
    fn unordered_list() {
        let blocks = parse_markdown("- one\n- two\n- three");
        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::UnorderedList { items } => assert_eq!(items.len(), 3),
            _ => panic!("expected list"),
        }
    }

    #[test]
    fn ordered_list() {
        let blocks = parse_markdown("1. first\n2. second");
        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::OrderedList { start, items } => {
                assert_eq!(*start, 1);
                assert_eq!(items.len(), 2);
            }
            _ => panic!("expected ordered list"),
        }
    }

    #[test]
    fn an_ordered_list_keeps_its_first_number() {
        let blocks = parse_markdown("3. third\n4. fourth");

        match blocks.as_slice() {
            [Block::OrderedList { start, items }] => {
                assert_eq!(*start, 3);
                assert_eq!(items.len(), 2);
            }
            other => panic!("expected one ordered list, got {other:?}"),
        }
    }

    #[test]
    fn blank_lines_between_items_do_not_restart_the_list() {
        let blocks = parse_markdown("1. Install\n\n2. Configure\n\n3. Run");

        match blocks.as_slice() {
            [Block::OrderedList { start, items }] => {
                assert_eq!(*start, 1);
                assert_eq!(items.len(), 3, "{items:?}");
            }
            other => panic!("expected one ordered list, got {other:?}"),
        }
    }

    #[test]
    fn blockquote() {
        let blocks = parse_markdown("> quoted text");
        assert_eq!(blocks.len(), 1);
        assert!(matches!(&blocks[0], Block::Blockquote { .. }));
    }

    #[test]
    fn deeply_nested_blockquotes_stop_nesting_instead_of_overflowing_the_stack() {
        let blocks = parse_markdown(&format!("{}deep", "> ".repeat(100_000)));

        let mut depth = 0;
        let mut level = &blocks;
        while let Some(Block::Blockquote { blocks: inner }) = level.first() {
            depth += 1;
            level = inner;
        }
        assert_eq!(depth, MAX_BLOCKQUOTE_DEPTH);
        // What lies beyond the bound stays as text in the innermost quote.
        assert!(matches!(level.first(), Some(Block::Paragraph { .. })));
    }

    #[test]
    fn blockquotes_within_the_bound_still_nest() {
        let blocks = parse_markdown("> > inner");

        let Some(Block::Blockquote { blocks: outer }) = blocks.first() else {
            panic!("expected a quote");
        };
        assert!(matches!(outer.first(), Some(Block::Blockquote { .. })));
    }

    #[test]
    fn horizontal_rule() {
        let blocks = parse_markdown("---");
        assert_eq!(blocks.len(), 1);
        assert!(matches!(&blocks[0], Block::HorizontalRule));
    }

    #[test]
    fn paragraph() {
        let blocks = parse_markdown("hello world");
        assert_eq!(blocks.len(), 1);
        assert!(matches!(&blocks[0], Block::Paragraph { .. }));
    }
}
