//! Inline markdown rendering for chat messages
//!
//! Converts markdown text into styled ratatui `Span`s for display inside
//! conversation blocks. Supports code blocks (with language labels),
//! headings, bullet/numbered lists, bold, italic, bold-italic, inline code,
//! links, blockquotes, and horizontal rules.

use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::text::Span;

#[cfg(feature = "typst")]
mod typst;

#[cfg(feature = "typst")]
pub use typst::{TypstFence, TypstFenceOptions, TypstFenceRenderer, TypstMarkdown};

// ── Syntax highlighting abstraction ──────────────────────────────────────────

/// A highlighted span of text with optional foreground color.
#[derive(Debug, Clone)]
pub struct HighlightSpan {
    /// The text content.
    pub text: String,
    /// Optional foreground color as (r, g, b).
    pub fg: Option<(u8, u8, u8)>,
}

/// Trait for syntax highlighting providers.
pub trait SyntaxHighlighter: Send + Sync {
    /// Highlight a line of code in the given language.
    fn highlight(&self, code: &str, language: &str) -> Vec<HighlightSpan>;
}

/// No-op highlighter that returns unstyled text.
pub struct PlainHighlighter;

impl SyntaxHighlighter for PlainHighlighter {
    fn highlight(&self, code: &str, _language: &str) -> Vec<HighlightSpan> {
        vec![HighlightSpan {
            text: code.to_string(),
            fg: None,
        }]
    }
}

// ── Markdown style ───────────────────────────────────────────────────────────

/// Colors/styles used by the markdown renderer.
#[derive(Debug, Clone)]
pub struct MarkdownStyle {
    /// Base text style (passed by caller — usually `assistant_msg` color)
    pub base: Style,
    /// Fenced code block content
    pub code_block: Style,
    /// Code block language label / fence line
    pub code_fence: Style,
    /// Inline `code`
    pub inline_code: Style,
    /// **bold**
    pub bold: Style,
    /// *italic*
    pub italic: Style,
    /// ***bold italic***
    pub bold_italic: Style,
    /// # Heading
    pub heading: Style,
    /// ## Subheading
    pub subheading: Style,
    /// List bullet / number
    pub list_marker: Style,
    /// > blockquote
    pub blockquote: Style,
    /// Horizontal rule
    pub hrule: Style,
}

impl MarkdownStyle {
    /// Build a markdown style from a base (text) style with default colors.
    /// Useful for tests or contexts where no Theme is available.
    pub fn from_base(base: Style) -> Self {
        Self {
            base,
            code_block: Style::new().fg(Color::Rgb(180, 220, 140)),
            code_fence: Style::new().fg(Color::Rgb(100, 100, 100)),
            inline_code: Style::new()
                .fg(Color::Rgb(230, 190, 80))
                .bg(Color::Rgb(45, 45, 45)),
            bold: base.add_modifier(Modifier::BOLD),
            italic: base.add_modifier(Modifier::ITALIC),
            bold_italic: base.add_modifier(Modifier::BOLD | Modifier::ITALIC),
            heading: base.add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            subheading: base.add_modifier(Modifier::BOLD),
            list_marker: Style::new().fg(Color::Rgb(100, 100, 100)),
            blockquote: Style::new()
                .fg(Color::Rgb(160, 160, 160))
                .add_modifier(Modifier::ITALIC),
            hrule: Style::new().fg(Color::Rgb(80, 80, 80)),
        }
    }
}

// ── Block-level rendering helpers ────────────────────────────────────────────

/// An open fenced code block: how its opening fence was written, which decides what closes it
/// and how much indentation its lines lose.
struct OpenFence {
    /// Leading spaces of the opening fence (a fence inside a list item is indented).
    indent: usize,
    /// Number of backticks in the opening fence (at least three).
    run: usize,
    /// First word of the info string.
    lang: String,
}

/// Try to render a code fence line (opening or closing ```).
/// Returns Some(Line) if this is a fence, updating the open-fence state.
///
/// An opening fence is indented spaces, a run of at least three backticks and an info string
/// without backticks; the language is the info string's first word. Only a line holding a run
/// of at least as many backticks and nothing else closes it, so a longer outer fence can contain
/// shorter fences and "```text" inside a block is code.
fn try_render_code_fence(
    line: &str,
    fence: &mut Option<OpenFence>,
    style: &MarkdownStyle,
) -> Option<Line<'static>> {
    let indent = leading_spaces(line);
    debug_assert!(indent <= line.len());
    let after_indent = &line[indent..];
    let run = after_indent.chars().take_while(|&c| c == '`').count();
    if run < 3 {
        return None;
    }
    debug_assert!(run <= after_indent.len());
    let rest = &after_indent[run..];

    match fence {
        None => {
            if rest.contains('`') {
                // Backticks in the "info string" make this inline code, not a fence.
                return None;
            }
            let lang = rest.split_whitespace().next().unwrap_or("").to_string();
            let label = if lang.is_empty() {
                "───".to_string()
            } else {
                format!("─── {} ", lang)
            };
            *fence = Some(OpenFence { indent, run, lang });
            Some(Line::from(Span::styled(label, style.code_fence)))
        }
        Some(open) => {
            if run < open.run || !rest.trim().is_empty() {
                return None;
            }
            *fence = None;
            Some(Line::from(Span::styled("───", style.code_fence)))
        }
    }
}

/// A fenced block whose content is collected before rendering.
struct InterceptedFence {
    start_line: usize,
    indent: usize,
    run: usize,
    language: String,
    source: String,
}

/// Optional hook for a fenced language that needs the whole block.
///
/// The default markdown path streams fences line by line. Feature-backed fence
/// renderers (today: typst) need the complete body before they can compile it.
trait FenceSink {
    fn intercept(&mut self, language: &str) -> bool;

    fn render(
        &mut self,
        start_line: usize,
        language: &str,
        source: &str,
        style: &MarkdownStyle,
    ) -> Option<Vec<Line<'static>>>;
}

struct NoFenceSink;

impl FenceSink for NoFenceSink {
    fn intercept(&mut self, _language: &str) -> bool {
        false
    }

    fn render(
        &mut self,
        _start_line: usize,
        _language: &str,
        _source: &str,
        _style: &MarkdownStyle,
    ) -> Option<Vec<Line<'static>>> {
        None
    }
}

/// Whether `line` closes a fence opened with `run` backticks.
fn is_closing_fence(line: &str, run: usize) -> bool {
    let indent = leading_spaces(line);
    let after_indent = &line[indent..];
    let count = after_indent.chars().take_while(|&c| c == '`').count();
    count >= run && after_indent[count..].trim().is_empty()
}

/// Renders a collected fence as text, matching the streaming path's labels and
/// indentation.
fn push_fence_source(
    lines: &mut Vec<Line<'static>>,
    language: &str,
    source: &str,
    style: &MarkdownStyle,
    highlighter: &dyn SyntaxHighlighter,
    closed: bool,
) {
    let label = if language.is_empty() {
        "───".to_string()
    } else {
        format!("─── {language} ")
    };
    lines.push(Line::from(Span::styled(label, style.code_fence)));
    for source_line in source.lines() {
        lines.push(render_code_block_line(
            source_line,
            language,
            style,
            highlighter,
        ));
    }
    if closed {
        lines.push(Line::from(Span::styled("───", style.code_fence)));
    }
}

/// `line` without up to `indent` leading spaces (the opening fence's indentation).
fn strip_fence_indent(line: &str, indent: usize) -> &str {
    &line[leading_spaces(line).min(indent)..]
}

/// Columns between tab stops in code lines.
const CODE_TAB_WIDTH: usize = 4;

/// `line` with every tab replaced by spaces up to the next tab stop. ratatui drops control
/// characters when it paints, so a literal tab would take its indentation with it (Go, Makefiles).
fn expand_tabs(line: &str) -> String {
    let mut expanded = String::with_capacity(line.len());
    let mut column: usize = 0;
    for ch in line.chars() {
        if ch == '\t' {
            let spaces = CODE_TAB_WIDTH.saturating_sub(column % CODE_TAB_WIDTH);
            expanded.extend(std::iter::repeat_n(' ', spaces));
            column = column.saturating_add(spaces);
        } else {
            expanded.push(ch);
            column = column.saturating_add(unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0));
        }
    }
    expanded
}

/// Render a line of code inside a code block (with optional syntax highlighting).
fn render_code_block_line(
    raw_line: &str,
    code_lang: &str,
    style: &MarkdownStyle,
    highlighter: &dyn SyntaxHighlighter,
) -> Line<'static> {
    let expanded = expand_tabs(raw_line);
    debug_assert!(!expanded.contains('\t'));
    debug_assert!(expanded.len() >= raw_line.len());
    let line = expanded.as_str();
    if !code_lang.is_empty() {
        // Syntax-highlighted code line
        let mut spans: Vec<Span<'static>> = vec![Span::raw("  ".to_string())];
        let hl_spans: Vec<Span<'static>> = highlighter
            .highlight(line, code_lang)
            .into_iter()
            .map(|s| {
                let style = match s.fg {
                    Some((r, g, b)) => Style::new().fg(Color::Rgb(r, g, b)),
                    None => Style::new(),
                };
                Span::styled(s.text, style)
            })
            .collect();
        if hl_spans
            .iter()
            .all(|s| matches!(s.style.fg, None | Some(Color::Reset)))
        {
            // Highlighter didn't produce colors — fall back to code_block style
            spans.push(Span::styled(line.to_string(), style.code_block));
        } else {
            spans.extend(hl_spans);
        }
        Line::from(spans)
    } else {
        Line::from(Span::styled(format!("  {}", line), style.code_block))
    }
}

/// Try to render a horizontal rule (---, ***, ___).
fn try_render_horizontal_rule(line: &str, style: &MarkdownStyle) -> Option<Line<'static>> {
    let trimmed = line.trim();
    if trimmed.len() >= 3
        && (trimmed.chars().all(|c| c == '-' || c == ' ')
            || trimmed.chars().all(|c| c == '*' || c == ' ')
            || trimmed.chars().all(|c| c == '_' || c == ' '))
        && trimmed.chars().filter(|c| !c.is_whitespace()).count() >= 3
    {
        Some(Line::from(Span::styled("────────────", style.hrule)))
    } else {
        None
    }
}

/// Try to render a heading (# H1, ## H2, ### H3, etc.).
fn try_render_heading(line: &str, style: &MarkdownStyle) -> Option<Line<'static>> {
    if let Some(content) = line.strip_prefix("# ") {
        Some(Line::from(Span::styled(
            content.trim().to_string(),
            style.heading,
        )))
    } else if let Some(content) = line.strip_prefix("## ") {
        Some(Line::from(Span::styled(
            content.trim().to_string(),
            style.subheading,
        )))
    } else if line.starts_with("### ") || line.starts_with("#### ") {
        let content = line.trim_start_matches('#').trim();
        Some(Line::from(Span::styled(
            content.to_string(),
            style.subheading,
        )))
    } else {
        None
    }
}

/// Try to render a blockquote (> text).
fn try_render_blockquote(line: &str, style: &MarkdownStyle) -> Option<Line<'static>> {
    if let Some(rest) = line.strip_prefix("> ") {
        let mut spans = vec![Span::styled("▎ ", style.blockquote)];
        spans.extend(render_inline_spans(rest, style));
        Some(Line::from(spans))
    } else if line == ">" {
        Some(Line::from(Span::styled("▎", style.blockquote)))
    } else {
        None
    }
}

/// Try to render a list item (unordered: `- ` or `* `, ordered: `1. `).
fn try_render_list_item(line: &str, style: &MarkdownStyle) -> Option<Line<'static>> {
    let indent = leading_spaces(line);
    debug_assert!(indent <= line.len());

    // Try unordered list first
    if let Some(content) = strip_list_bullet(line) {
        let indent_str = " ".repeat(indent);
        debug_assert_eq!(indent_str.len(), indent);
        let mut spans = vec![Span::raw(indent_str), Span::styled("• ", style.list_marker)];
        spans.extend(render_inline_spans(content, style));
        return Some(Line::from(spans));
    }

    // Try ordered list
    if let Some((num, content)) = strip_ordered_list(line) {
        let indent_str = " ".repeat(indent);
        debug_assert_eq!(indent_str.len(), indent);
        let mut spans = vec![
            Span::raw(indent_str),
            Span::styled(format!("{}. ", num), style.list_marker),
        ];
        spans.extend(render_inline_spans(content, style));
        return Some(Line::from(spans));
    }

    None
}

/// Render markdown text into a list of ratatui Lines.
///
/// Each returned `Line` corresponds to one visual line of output.
/// The caller is responsible for adding any border prefix (e.g. `"│ "`)
/// before each line.
pub fn render_markdown(
    text: &str,
    style: &MarkdownStyle,
    highlighter: &dyn SyntaxHighlighter,
) -> Vec<Line<'static>> {
    render_markdown_with_sink(text, style, highlighter, &mut NoFenceSink)
}

fn render_markdown_with_sink(
    text: &str,
    style: &MarkdownStyle,
    highlighter: &dyn SyntaxHighlighter,
    sink: &mut impl FenceSink,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(text.lines().count());
    let mut fence: Option<OpenFence> = None;
    let mut intercepted: Option<InterceptedFence> = None;

    for raw_line in text.lines() {
        // ── Intercepted fenced block ─────────────────
        if let Some(mut block) = intercepted.take() {
            debug_assert!(fence.is_some());
            debug_assert!(block.run >= 3);
            if is_closing_fence(raw_line, block.run) {
                let rendered = sink.render(block.start_line, &block.language, &block.source, style);
                match rendered {
                    Some(rendered) => {
                        lines.reserve(rendered.len());
                        lines.extend(rendered);
                    }
                    None => push_fence_source(
                        &mut lines,
                        &block.language,
                        &block.source,
                        style,
                        highlighter,
                        true,
                    ),
                }
                fence = None;
            } else {
                block
                    .source
                    .push_str(strip_fence_indent(raw_line, block.indent));
                block.source.push('\n');
                intercepted = Some(block);
            }
            continue;
        }

        // ── Code fences ──────────────────────────────
        let was_open = fence.is_some();
        if let Some(fence_line) = try_render_code_fence(raw_line, &mut fence, style) {
            if !was_open
                && let Some(open) = &fence
                && sink.intercept(&open.lang)
            {
                intercepted = Some(InterceptedFence {
                    start_line: lines.len(),
                    indent: open.indent,
                    run: open.run,
                    language: open.lang.clone(),
                    source: String::new(),
                });
                continue;
            }
            lines.push(fence_line);
            continue;
        }

        if let Some(open) = &fence {
            lines.push(render_code_block_line(
                strip_fence_indent(raw_line, open.indent),
                &open.lang,
                style,
                highlighter,
            ));
            continue;
        }

        // ── Horizontal rules ─────────────────────────
        if let Some(hrule) = try_render_horizontal_rule(raw_line, style) {
            lines.push(hrule);
            continue;
        }

        // ── Headings ─────────────────────────────────
        if let Some(heading) = try_render_heading(raw_line, style) {
            lines.push(heading);
            continue;
        }

        // ── Blockquotes ──────────────────────────────
        if let Some(blockquote) = try_render_blockquote(raw_line, style) {
            lines.push(blockquote);
            continue;
        }

        // ── Lists ────────────────────────────────────
        if let Some(list_item) = try_render_list_item(raw_line, style) {
            lines.push(list_item);
            continue;
        }

        // ── Regular paragraph text ───────────────────
        let spans = render_inline_spans(raw_line, style);
        lines.push(Line::from(spans));
    }

    if let Some(block) = intercepted {
        debug_assert!(block.start_line <= lines.len());
        let rendered = sink.render(block.start_line, &block.language, &block.source, style);
        match rendered {
            Some(rendered) => {
                lines.reserve(rendered.len());
                lines.extend(rendered);
            }
            None => push_fence_source(
                &mut lines,
                &block.language,
                &block.source,
                style,
                highlighter,
                false,
            ),
        }
    }

    lines
}

/// Count leading space characters.
fn leading_spaces(s: &str) -> usize {
    s.len().saturating_sub(s.trim_start_matches(' ').len())
}

/// Strip an unordered list bullet (`- ` or `* `) allowing leading whitespace.
/// Returns the content after the bullet, or `None`.
fn strip_list_bullet(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches(' ');
    if let Some(rest) = trimmed.strip_prefix("- ") {
        Some(rest)
    } else {
        trimmed.strip_prefix("* ")
    }
}

/// Strip an ordered list marker (`1. `, `2. `, etc.) allowing leading whitespace.
/// Returns `(number, content)` or `None`.
fn strip_ordered_list(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start_matches(' ');
    let dot_pos = trimmed.find(". ")?;
    let num_part = &trimmed[..dot_pos];
    if num_part.chars().all(|c| c.is_ascii_digit()) && !num_part.is_empty() {
        Some((num_part, &trimmed[dot_pos.saturating_add(2)..]))
    } else {
        None
    }
}

/// Render inline markdown into a Vec of Spans.
///
/// Handles: `code`, ***bold italic***, **bold**, __bold__, *italic*, _italic_,
/// ~~strikethrough~~, and [links](url).
/// Processes markers from left to right, using a simple state machine.
fn render_inline_spans(text: &str, style: &MarkdownStyle) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut buf = String::new();

    while i < len {
        // Try inline code first
        if let Some(new_i) = try_render_inline_code(&chars, i, &mut buf, &mut spans, style) {
            debug_assert!(new_i > i);
            debug_assert!(new_i <= len);
            i = new_i;
            continue;
        }

        // Try emphasis/formatting (strikethrough, bold, italic)
        if let Some(new_i) = try_render_emphasis(&chars, i, &mut buf, &mut spans, style) {
            debug_assert!(new_i > i);
            debug_assert!(new_i <= len);
            i = new_i;
            continue;
        }

        // Try links
        if let Some(new_i) = try_render_link(&chars, i, &mut buf, &mut spans, style) {
            debug_assert!(new_i > i);
            debug_assert!(new_i <= len);
            i = new_i;
            continue;
        }

        // Regular character
        buf.push(chars[i]);
        i = i.saturating_add(1);
    }

    // Flush remaining text
    flush_buf(&mut buf, &mut spans, style.base);
    debug_assert!(buf.is_empty());

    // If empty input, return at least one empty span so the line exists
    if spans.is_empty() {
        spans.push(Span::raw(String::new()));
    }
    debug_assert!(!spans.is_empty());

    spans
}

// ── Inline rendering helpers ─────────────────────────────────────────────────

/// Flush the accumulated plain-text buffer into a styled span.
fn flush_buf(buf: &mut String, spans: &mut Vec<Span<'static>>, sty: Style) {
    if !buf.is_empty() {
        spans.push(Span::styled(std::mem::take(buf), sty));
    }
}

/// Find the closing delimiter starting at position `from` in `chars`.
/// Returns the index of the first char of the closing delimiter, or `None`.
fn find_closing(chars: &[char], from: usize, delim: &[char]) -> Option<usize> {
    let dlen = delim.len();
    if dlen == 0 {
        return None;
    }
    let slice = chars.get(from..)?;
    slice
        .windows(dlen)
        .position(|window| window == delim)
        .map(|offset| from.saturating_add(offset))
}

/// Try to render inline code (`code`).
/// Returns the new position if successful, None otherwise.
fn try_render_inline_code(
    chars: &[char],
    i: usize,
    buf: &mut String,
    spans: &mut Vec<Span<'static>>,
    style: &MarkdownStyle,
) -> Option<usize> {
    if chars[i] != '`' {
        return None;
    }

    flush_buf(buf, spans, style.base);
    let mut pos = i.saturating_add(1);
    let start = pos;
    while pos < chars.len() && chars[pos] != '`' {
        pos = pos.saturating_add(1);
    }
    let code: String = chars[start..pos].iter().collect();
    spans.push(Span::styled(format!(" {} ", code), style.inline_code));
    if pos < chars.len() {
        pos = pos.saturating_add(1); // Skip closing backtick
    }
    Some(pos)
}

/// Match a paired delimiter at `i` and return `(inner_text, next_index)` if closed.
fn match_delimited_span(chars: &[char], i: usize, delim: &[char]) -> Option<(String, usize)> {
    let rest = chars.get(i..)?;
    if !rest.starts_with(delim) {
        return None;
    }
    let content_start = i.checked_add(delim.len())?;
    let close = find_closing(chars, content_start, delim)?;
    let inner: String = chars[content_start..close].iter().collect();
    let next_index = close.checked_add(delim.len())?;
    Some((inner, next_index))
}

/// Try to render emphasis markers (strikethrough, bold-italic, bold, italic).
/// Returns the new position if successful, None otherwise.
fn try_render_emphasis(
    chars: &[char],
    i: usize,
    buf: &mut String,
    spans: &mut Vec<Span<'static>>,
    style: &MarkdownStyle,
) -> Option<usize> {
    debug_assert!(i < chars.len());
    let next_index = i.saturating_add(1);

    let multi_delims: &[(&[char], Style)] = &[
        (&['~', '~'], style.base.add_modifier(Modifier::CROSSED_OUT)),
        (&['*', '*', '*'], style.bold_italic),
        (&['_', '_', '_'], style.bold_italic),
        (&['*', '*'], style.bold),
        (&['_', '_'], style.bold),
    ];
    for &(delim, em_style) in multi_delims {
        if let Some((inner, end)) = match_delimited_span(chars, i, delim) {
            flush_buf(buf, spans, style.base);
            spans.push(Span::styled(inner, em_style));
            debug_assert!(end > i);
            return Some(end);
        }
    }

    // ── Italic (*text* or _text_) ────────────────
    if chars[i] == '*'
        && chars.get(next_index) != Some(&'*')
        && let Some(close) = find_closing(chars, next_index, &['*'])
    {
        flush_buf(buf, spans, style.base);
        let inner: String = chars[next_index..close].iter().collect();
        spans.push(Span::styled(inner, style.italic));
        return Some(close.saturating_add(1));
    }
    if chars[i] == '_'
        && chars.get(next_index) != Some(&'_')
        && let Some(close) = find_closing(chars, next_index, &['_'])
    {
        // Only treat as italic if the underscore is at a word boundary
        // (not in the middle of a_word_like_this)
        let is_at_start = i == 0 || !chars[i.saturating_sub(1)].is_alphanumeric();
        let is_at_end = chars
            .get(close.saturating_add(1))
            .is_none_or(|ch| !ch.is_alphanumeric());
        if is_at_start && is_at_end {
            flush_buf(buf, spans, style.base);
            let inner: String = chars[next_index..close].iter().collect();
            spans.push(Span::styled(inner, style.italic));
            let end = close.saturating_add(1);
            debug_assert!(end <= chars.len());
            return Some(end);
        }
    }

    None
}

/// Try to render a markdown link ([text](url)).
/// Returns the new position if successful, None otherwise.
fn try_render_link(
    chars: &[char],
    i: usize,
    buf: &mut String,
    spans: &mut Vec<Span<'static>>,
    style: &MarkdownStyle,
) -> Option<usize> {
    debug_assert!(i < chars.len());
    if chars[i] != '[' {
        return None;
    }

    let len = chars.len();
    let bracket_start = i.saturating_add(1);
    let mut j = bracket_start;
    while j < len && chars[j] != ']' {
        j = j.saturating_add(1);
    }
    let open_paren = j.saturating_add(1);
    if open_paren < len && chars[j] == ']' && chars[open_paren] == '(' {
        let link_text: String = chars[bracket_start..j].iter().collect();
        let paren_start = j.saturating_add(2);
        let mut k = paren_start;
        while k < len && chars[k] != ')' {
            k = k.saturating_add(1);
        }
        if k < len {
            flush_buf(buf, spans, style.base);
            spans.push(Span::styled(
                link_text,
                style.base.add_modifier(Modifier::UNDERLINED),
            ));
            let end = k.saturating_add(1);
            debug_assert!(end <= len);
            return Some(end);
        }
    }

    // Not a valid link
    None
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn test_style() -> MarkdownStyle {
        MarkdownStyle::from_base(Style::default())
    }

    /// Helper: render markdown and return plain text lines (no styles).
    fn plain_lines(text: &str) -> Vec<String> {
        let style = test_style();
        render_markdown(text, &style, &PlainHighlighter)
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect()
    }

    /// Helper: render inline spans and return the text content of each span.
    fn inline_texts(text: &str) -> Vec<String> {
        let style = test_style();
        render_inline_spans(text, &style)
            .iter()
            .map(|s| s.content.to_string())
            .collect()
    }

    // ── Block-level tests ────────────────────────────

    #[test]
    fn plain_text_passthrough() {
        let lines = plain_lines("Hello, world!");
        assert_eq!(lines, vec!["Hello, world!"]);
    }

    #[test]
    fn multiple_lines() {
        let lines = plain_lines("Line one\nLine two\nLine three");
        assert_eq!(lines, vec!["Line one", "Line two", "Line three"]);
    }

    #[test]
    fn heading_h1() {
        let lines = plain_lines("# Big Title");
        assert_eq!(lines, vec!["Big Title"]);
    }

    #[test]
    fn heading_h2_h3() {
        let lines = plain_lines("## Section\n### Subsection");
        assert_eq!(lines, vec!["Section", "Subsection"]);
    }

    #[test]
    fn code_block() {
        let input = "before\n```rust\nfn main() {}\n```\nafter";
        let lines = plain_lines(input);
        assert_eq!(
            lines,
            vec!["before", "─── rust ", "  fn main() {}", "───", "after"]
        );
    }

    #[test]
    fn code_block_no_lang() {
        let input = "```\nsome code\n```";
        let lines = plain_lines(input);
        assert_eq!(lines, vec!["───", "  some code", "───"]);
    }

    #[test]
    fn unordered_list() {
        let lines = plain_lines("- first\n- second\n* third");
        assert_eq!(lines, vec!["• first", "• second", "• third"]);
    }

    #[test]
    fn ordered_list() {
        let lines = plain_lines("1. alpha\n2. beta\n3. gamma");
        assert_eq!(lines, vec!["1. alpha", "2. beta", "3. gamma"]);
    }

    #[test]
    fn blockquote() {
        let lines = plain_lines("> quoted text");
        assert_eq!(lines, vec!["▎ quoted text"]);
    }

    #[test]
    fn horizontal_rule() {
        let lines = plain_lines("---");
        assert_eq!(lines, vec!["────────────"]);

        let lines2 = plain_lines("***");
        assert_eq!(lines2, vec!["────────────"]);
    }

    // ── Inline tests ─────────────────────────────────

    #[test]
    fn inline_code() {
        let spans = inline_texts("use `foo` here");
        assert_eq!(spans, vec!["use ", " foo ", " here"]);
    }

    #[test]
    fn inline_bold() {
        let spans = inline_texts("this is **bold** text");
        assert_eq!(spans, vec!["this is ", "bold", " text"]);
    }

    #[test]
    fn inline_italic() {
        let spans = inline_texts("this is *italic* text");
        assert_eq!(spans, vec!["this is ", "italic", " text"]);
    }

    #[test]
    fn inline_link() {
        let spans = inline_texts("click [here](http://example.com) now");
        assert_eq!(spans, vec!["click ", "here", " now"]);
    }

    #[test]
    fn inline_mixed() {
        let spans = inline_texts("**bold** and `code` and *italic*");
        assert_eq!(spans, vec!["bold", " and ", " code ", " and ", "italic"]);
    }

    #[test]
    fn inline_no_markers() {
        let spans = inline_texts("plain text without any formatting");
        assert_eq!(spans, vec!["plain text without any formatting"]);
    }

    #[test]
    fn inline_bold_italic_stars() {
        let spans = inline_texts("this is ***bold italic*** text");
        assert_eq!(spans, vec!["this is ", "bold italic", " text"]);
    }

    #[test]
    fn inline_bold_italic_underscores() {
        let spans = inline_texts("this is ___bold italic___ text");
        assert_eq!(spans, vec!["this is ", "bold italic", " text"]);
    }

    #[test]
    fn inline_bold_underscores() {
        let spans = inline_texts("this is __bold__ text");
        assert_eq!(spans, vec!["this is ", "bold", " text"]);
    }

    #[test]
    fn inline_italic_underscores() {
        let spans = inline_texts("this is _italic_ text");
        assert_eq!(spans, vec!["this is ", "italic", " text"]);
    }

    #[test]
    fn inline_underscore_in_word_not_italic() {
        // snake_case should not trigger italic
        let spans = inline_texts("some_variable_name here");
        assert_eq!(spans, vec!["some_variable_name here"]);
    }

    #[test]
    fn inline_strikethrough() {
        let spans = inline_texts("this is ~~deleted~~ text");
        assert_eq!(spans, vec!["this is ", "deleted", " text"]);
    }

    #[test]
    fn unclosed_bold_treated_as_literal() {
        // Unclosed ** should not eat the rest of the line
        let spans = inline_texts("oops **unclosed");
        assert_eq!(spans, vec!["oops **unclosed"]);
    }

    #[test]
    fn unclosed_code_block_streaming() {
        // Simulates a half-streamed code block — should not panic
        let input = "```python\ndef hello():";
        let lines = plain_lines(input);
        assert_eq!(lines, vec!["─── python ", "  def hello():"]);
    }

    #[test]
    fn an_indented_fence_in_a_list_item_is_a_code_block() {
        let lines = plain_lines("1. Compute:\n   ```python\n   y = a*b*c\n   ```");

        // The fence's indentation is removed from the code, and `*b*` stays literal.
        assert_eq!(
            lines,
            vec!["1. Compute:", "─── python ", "  y = a*b*c", "───"]
        );
    }

    #[test]
    fn a_longer_fence_is_closed_only_by_an_equally_long_one() {
        let lines = plain_lines("````md\n```rust\nfn main() {}\n```\n````");

        assert_eq!(
            lines,
            vec!["─── md ", "  ```rust", "  fn main() {}", "  ```", "───"]
        );
    }

    #[test]
    fn only_the_first_word_after_the_fence_names_the_language() {
        let lines = plain_lines("```rust title=\"x\"\nlet a = 1;\n```");

        assert_eq!(lines, vec!["─── rust ", "  let a = 1;", "───"]);
    }

    #[test]
    fn text_after_closing_backticks_does_not_close_the_block() {
        // "```not a fence" cannot close a block (a closing fence has nothing after it).
        let lines = plain_lines("```\ncode\n```not a fence\nmore\n```");

        assert_eq!(
            lines,
            vec!["───", "  code", "  ```not a fence", "  more", "───"]
        );
    }

    #[test]
    fn tabs_in_code_become_spaces_so_the_indentation_survives_painting() {
        // ratatui drops control characters when painting, so a literal tab would vanish.
        for language in ["", "go"] {
            let lines = plain_lines(&format!("```{language}\n\tif x {{\n\t\ty()\n\ta\tb\n```"));

            assert_eq!(
                lines[1..4],
                ["      if x {", "          y()", "      a   b"],
                "language {language:?}"
            );
        }
    }

    #[test]
    fn indented_list() {
        let lines = plain_lines("  - nested item");
        assert_eq!(lines, vec!["  • nested item"]);
    }

    #[test]
    fn empty_input() {
        let lines = plain_lines("");
        assert!(lines.is_empty());
    }

    #[test]
    fn inline_boundary_trailing_markers_and_wide_tabs() {
        assert_eq!(inline_texts("end*"), vec!["end*"]);
        assert_eq!(inline_texts("end_"), vec!["end_"]);
        assert_eq!(inline_texts("end["), vec!["end["]);
        assert_eq!(inline_texts("end~~"), vec!["end~~"]);
        assert_eq!(inline_texts("end***"), vec!["end***"]);
        assert_eq!(inline_texts("[label](unclosed"), vec!["[label](unclosed"]);
        assert_eq!(inline_texts("`unclosed"), vec![" unclosed "]);
        // Wide CJK char occupies 2 columns, so a following tab advances 2 spaces to column 4.
        assert_eq!(expand_tabs("中\tx"), "中  x");
    }
}
