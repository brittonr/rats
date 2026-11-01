//! Rendering the outline as a ratatui StatefulWidget.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};

use crate::fold::visible_lines;
use crate::index::{FoldState, HeadingIndex, HeadingInfo, OutlineLine, subtree_range};
use crate::state::OutlineState;

/// One renderer-owned hit target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutlineHit {
    /// Physical row relative to the content area.
    pub row: u16,
    /// Logical document line at that row.
    pub line: OutlineLine,
}

/// Renderer-owned outline facts.
///
/// Keep this state beside [`crate::OutlineModel`]. The pure model does not own
/// terminal area, visible rows, scroll, gutter, styles, or hit maps.
#[derive(Debug, Clone)]
pub struct OutlineRendererState {
    /// Last terminal area supplied by the renderer.
    pub area: Rect,
    /// Number of content rows available in `area`.
    pub visible_rows: usize,
    /// Renderer-owned scroll offset.
    pub scroll_offset: usize,
    /// Renderer-owned gutter width.
    pub gutter_width: u16,
    /// Renderer style policy.
    pub style: OutlineStyle,
    /// Last derived hit map.
    pub hit_map: Vec<OutlineHit>,
}

impl Default for OutlineRendererState {
    fn default() -> Self {
        Self {
            area: Rect::default(),
            visible_rows: 0,
            scroll_offset: 0,
            gutter_width: 2,
            style: OutlineStyle::default(),
            hit_map: Vec::new(),
        }
    }
}

/// Style configuration for the outline widget.
#[derive(Debug, Clone)]
pub struct OutlineStyle {
    /// Base text style for body lines.
    pub body: Style,
    /// Level-1 heading style.
    pub heading1: Style,
    /// Level-2 heading style.
    pub heading2: Style,
    /// Level-3+ heading style.
    pub heading3: Style,
    /// TODO keyword style.
    pub todo_keyword: Style,
    /// DONE keyword style.
    pub done_keyword: Style,
    /// Priority cookie style.
    pub priority: Style,
    /// Tag style.
    pub tags: Style,
    /// Fold indicator in gutter.
    pub fold_indicator: Style,
    /// Gutter background.
    pub gutter: Style,
    /// Cursor line highlight.
    pub cursor_line: Style,
    /// Folded indicator character.
    pub fold_char: char,
    /// Expanded indicator character.
    pub expand_char: char,
    /// Gutter width (number of columns for fold indicators).
    pub gutter_width: u16,
}

impl Default for OutlineStyle {
    fn default() -> Self {
        Self {
            body: Style::default(),
            heading1: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            heading2: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            heading3: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            todo_keyword: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            done_keyword: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            priority: Style::default().fg(Color::Magenta),
            tags: Style::default().fg(Color::DarkGray),
            fold_indicator: Style::default().fg(Color::DarkGray),
            gutter: Style::default(),
            cursor_line: Style::default().bg(Color::Rgb(40, 40, 50)),
            fold_char: '▶',
            expand_char: '▼',
            gutter_width: 2,
        }
    }
}

/// The outline widget. Construct with a style and optional block.
pub struct Outline<'a> {
    style: OutlineStyle,
    block: Option<Block<'a>>,
}

impl<'a> Outline<'a> {
    pub fn new(style: OutlineStyle) -> Self {
        Self { style, block: None }
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl Outline<'_> {
    /// Paints from shared references. The compatibility `StatefulWidget` impl
    /// delegates here; rendering writes nothing.
    pub fn render_ref(&self, area: Rect, buf: &mut Buffer, state: &OutlineState) {
        // Draw optional block, get inner area
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            block.clone().render(area, buf);
            inner
        } else {
            area
        };

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let vis = visible_lines(&state.headings, state.line_count());
        let visible_height = inner.height as usize;
        // A gutter wider than the area would spill its marker into the neighbouring widget.
        let gw = self.style.gutter_width.min(inner.width);
        let content_width = inner.width.saturating_sub(gw);

        // Derive a local bounded scroll request. Compatibility rendering never
        // writes it back into semantic or view state.
        let cursor_vis_idx = vis
            .iter()
            .position(|&l| l == state.editor.cursor_line())
            .unwrap_or(0);
        let mut scroll_offset = state
            .scroll_offset
            .min(vis.len().saturating_sub(visible_height));
        if cursor_vis_idx < scroll_offset {
            scroll_offset = cursor_vis_idx;
        }
        if cursor_vis_idx >= scroll_offset + visible_height {
            scroll_offset = cursor_vis_idx.saturating_sub(visible_height - 1);
        }

        // Render visible lines from immutable semantic facts.
        let display_lines = &vis[scroll_offset..vis.len().min(scroll_offset + visible_height)];

        for (row, &line_idx) in display_lines.iter().enumerate() {
            let y = inner.y + row as u16;
            let line_text = &state.lines()[line_idx];
            let is_cursor_line = line_idx == state.editor.cursor_line();

            // Find if this line is a heading (the index is sorted by line)
            let heading_at = state
                .headings
                .binary_search_by_key(&line_idx, |h| h.line.get())
                .ok();
            let heading_info = heading_at.map(|at| &state.headings[at]);

            // ── Gutter ──
            let gutter_area = Rect::new(inner.x, y, gw, 1);
            if let (Some(hi), Some(at)) = (heading_info, heading_at) {
                // Folding hides the rest of the heading's own subtree (body text and deeper
                // headings, up to the next heading of the same or a higher level).
                let subtree = subtree_range(
                    &state.headings,
                    HeadingIndex::from_zero_based(at),
                    state.line_count(),
                );
                let is_foldable = subtree.end.get() - subtree.start.get() > 1;
                if is_foldable {
                    let ch = match hi.fold {
                        FoldState::Folded => self.style.fold_char,
                        _ => self.style.expand_char,
                    };
                    let span = Span::styled(format!("{} ", ch), self.style.fold_indicator);
                    buf.set_line(gutter_area.x, y, &Line::from(span), gw);
                }
            }

            // ── Content ──
            let content_area = Rect::new(inner.x + gw, y, content_width, 1);
            let line = if let Some(hi) = heading_info {
                render_heading_line(line_text, hi, &self.style)
            } else {
                Line::from(Span::styled(line_text.to_string(), self.style.body))
            };

            // Apply cursor line highlight
            if is_cursor_line {
                // Fill background
                for x in content_area.x..content_area.x + content_area.width {
                    buf[(x, y)].set_style(self.style.cursor_line);
                }
            }

            buf.set_line(content_area.x, y, &line, content_width);
        }
    }
}

impl StatefulWidget for Outline<'_> {
    type State = OutlineState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        self.render_ref(area, buf, state);
    }
}

/// Render a heading line with syntax highlighting for TODO, priority, tags.
fn render_heading_line(text: &str, heading: &HeadingInfo, style: &OutlineStyle) -> Line<'static> {
    let heading_style = match heading.level.get() {
        1 => style.heading1,
        2 => style.heading2,
        _ => style.heading3,
    };

    let mut spans: Vec<Span<'static>> = Vec::new();

    // Heading marker (stars/hashes)
    let marker_end = text.bytes().take_while(|&b| b == b'*' || b == b'#').count();
    let marker = &text[..marker_end];
    spans.push(Span::styled(format!("{} ", marker), heading_style));

    // TODO keyword
    if let Some(ref kw) = heading.todo {
        let kw_style = if kw == "DONE" || kw == "CANCELLED" || kw == "CANCELED" {
            style.done_keyword
        } else {
            style.todo_keyword
        };
        spans.push(Span::styled(format!("{} ", kw), kw_style));
    }

    // Priority
    if let Some(p) = heading.priority {
        spans.push(Span::styled(format!("[#{}] ", p), style.priority));
    }

    // Title
    spans.push(Span::styled(heading.title.clone(), heading_style));

    // Tags
    if !heading.tags.is_empty() {
        let tag_str = format!(" :{}:", heading.tags.join(":"));
        spans.push(Span::styled(tag_str, style.tags));
    }

    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, FoldState, handle_action};

    #[test]
    fn repeated_render_does_not_mutate_semantic_or_scroll_facts() {
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n** B\nchild");
        state.editor.set_cursor(3, 0);
        assert_eq!(
            handle_action(&mut state, Action::CycleVisibility),
            crate::ActionResult::Handled
        );
        state.scroll_offset = 77;

        let before_lines = state.lines().to_vec();
        let before_headings: Vec<_> = state
            .headings
            .iter()
            .map(|heading| {
                (
                    heading.line,
                    heading.level,
                    heading.fold,
                    heading.todo.clone(),
                    heading.title.clone(),
                )
            })
            .collect();
        let before_cursor = (state.editor.cursor_line(), state.editor.cursor_col());
        let before_todo_keywords = state.todo_keywords.clone();
        let before_syntax = state.syntax();
        let before_scroll = state.scroll_offset;
        let area = Rect::new(0, 0, 20, 2);
        let mut buffer = Buffer::empty(area);

        Outline::new(OutlineStyle::default()).render(area, &mut buffer, &mut state);
        Outline::new(OutlineStyle::default()).render(area, &mut buffer, &mut state);

        assert_eq!(state.lines(), before_lines);
        assert_eq!(
            state
                .headings
                .iter()
                .map(|heading| {
                    (
                        heading.line,
                        heading.level,
                        heading.fold,
                        heading.todo.clone(),
                        heading.title.clone(),
                    )
                })
                .collect::<Vec<_>>(),
            before_headings
        );
        assert_eq!(
            (state.editor.cursor_line(), state.editor.cursor_col()),
            before_cursor
        );
        assert_eq!(state.todo_keywords, before_todo_keywords);
        assert_eq!(state.syntax(), before_syntax);
        assert_eq!(state.scroll_offset, before_scroll);
        assert!(
            state
                .headings
                .iter()
                .any(|heading| heading.fold == FoldState::Folded)
        );
    }

    /// Gutter text of each rendered row.
    fn gutter(state: &mut OutlineState, rows: u16) -> Vec<String> {
        let style = OutlineStyle::default();
        let gutter_width = style.gutter_width;
        let area = Rect::new(0, 0, 20, rows);
        let mut buffer = Buffer::empty(area);
        Outline::new(style).render(area, &mut buffer, state);
        (0..rows)
            .map(|y| {
                let cells: String = (0..gutter_width).map(|x| buffer[(x, y)].symbol()).collect();
                cells.trim().to_string()
            })
            .collect()
    }

    #[test]
    fn only_a_heading_with_a_subtree_shows_a_fold_marker() {
        let mut state = OutlineState::new();
        // A later, deeper heading elsewhere does not make the leaf A foldable.
        state.load_text("* A\n* B\n** C");

        assert_eq!(gutter(&mut state, 3), ["", "▼", ""]);
    }

    #[test]
    fn a_folded_heading_with_only_body_text_still_shows_the_fold_marker() {
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n* B\nbody");
        assert_eq!(
            handle_action(&mut state, Action::FoldAll),
            crate::ActionResult::Handled
        );

        // Folding hides the body, so the heading must say so.
        assert_eq!(gutter(&mut state, 2), ["▶", "▶"]);
    }

    #[test]
    fn a_narrow_area_never_receives_the_gutter_overhang() {
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n* B\nbody");
        let outer = Rect::new(0, 0, 6, 2);
        let mut buffer = Buffer::filled(outer, ratatui::buffer::Cell::new("·"));

        // One cell is narrower than the two-cell gutter; its second cell belongs to the neighbour.
        Outline::new(OutlineStyle::default()).render(
            Rect::new(1, 0, 1, 2),
            &mut buffer,
            &mut state,
        );

        for y in 0..outer.height {
            for x in [0, 2, 3, 4, 5] {
                assert_eq!(
                    buffer[(x, y)].symbol(),
                    "·",
                    "cell ({x}, {y}) was overwritten"
                );
            }
        }
    }
}
