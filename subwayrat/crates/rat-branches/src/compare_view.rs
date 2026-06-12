//! Branch comparison view — side-by-side diff of two tree branches
//!
//! Shows the divergence point (last common ancestor) at the top, then
//! unique blocks from each branch in a split-pane layout. Provides
//! navigation and actions.

use rat_chrome::overlay_frame;
use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::layout::Direction;
use ratatui::layout::Layout;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::text::Span;
use ratatui::widgets::Block;
use ratatui::widgets::Borders;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Wrap;

use crate::chrome::{centered_overlay_model, overlay_style, percent_axis};
use crate::compare::{BranchComparison, CompareBlock};

const COMPARE_SIZE_PERCENT: u16 = 80;
const MIN_COMPARE_WIDTH: u16 = 50;
const MIN_COMPARE_HEIGHT: u16 = 15;
const MIN_COMPARE_INNER_WIDTH: u16 = 10;
const MIN_COMPARE_INNER_HEIGHT: u16 = 5;
const DIVERGENCE_INFO_HEIGHT: u16 = 2;

/// Pure data model for branch comparison overlay state
#[derive(Debug, Default)]
pub struct BranchCompareViewModel {
    /// The comparison data (None when not open)
    pub comparison: Option<BranchComparison>,
    /// Whether the view is visible
    pub visible: bool,
    /// Which pane is focused (false = left/A, true = right/B)
    pub right_focused: bool,
    /// Scroll offset for the left pane
    pub scroll_a: usize,
    /// Scroll offset for the right pane
    pub scroll_b: usize,
}

/// Branch comparison overlay state for TUI rendering
#[derive(Debug, Default)]
pub struct BranchCompareView {
    /// The data model
    pub model: BranchCompareViewModel,
}

impl BranchCompareViewModel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open the comparison view with comparison data
    pub fn open(&mut self, comparison: BranchComparison) {
        self.comparison = Some(comparison);
        self.visible = true;
        self.right_focused = false;
        self.scroll_a = 0;
        self.scroll_b = 0;
    }

    /// Close the view
    pub fn close(&mut self) {
        self.visible = false;
        self.comparison = None;
    }

    /// Scroll the focused pane down
    pub fn scroll_down(&mut self) {
        if let Some(cmp) = &self.comparison {
            if self.right_focused {
                let max = cmp.branch_b.len().saturating_sub(1);
                self.scroll_b = (self.scroll_b + 1).min(max);
            } else {
                let max = cmp.branch_a.len().saturating_sub(1);
                self.scroll_a = (self.scroll_a + 1).min(max);
            }
        }
    }

    /// Scroll the focused pane up
    pub fn scroll_up(&mut self) {
        if self.right_focused {
            self.scroll_b = self.scroll_b.saturating_sub(1);
        } else {
            self.scroll_a = self.scroll_a.saturating_sub(1);
        }
    }

    /// Toggle focus between left and right pane
    pub fn toggle_focus(&mut self) {
        self.right_focused = !self.right_focused;
    }

    /// Get the leaf ID of the focused branch
    pub fn focused_leaf_id(&self) -> Option<usize> {
        self.comparison.as_ref().map(|c| {
            if self.right_focused {
                c.leaf_b
            } else {
                c.leaf_a
            }
        })
    }
}

impl BranchCompareView {
    pub fn new() -> Self {
        Self {
            model: BranchCompareViewModel::new(),
        }
    }

    /// Open the comparison view with comparison data
    pub fn open(&mut self, comparison: BranchComparison) {
        self.model.open(comparison);
    }

    /// Close the view
    pub fn close(&mut self) {
        self.model.close();
    }

    /// Scroll the focused pane down
    pub fn scroll_down(&mut self) {
        self.model.scroll_down();
    }

    /// Scroll the focused pane up
    pub fn scroll_up(&mut self) {
        self.model.scroll_up();
    }

    /// Toggle focus between left and right pane
    pub fn toggle_focus(&mut self) {
        self.model.toggle_focus();
    }

    /// Get the leaf ID of the focused branch
    pub fn focused_leaf_id(&self) -> Option<usize> {
        self.model.focused_leaf_id()
    }

    /// Render the comparison view as a floating overlay
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.model.visible {
            return;
        }

        let cmp = match &self.model.comparison {
            Some(c) => c,
            None => return,
        };

        let model = compare_overlay_model(area);
        let style = overlay_style(Color::Cyan, Color::Cyan);
        let layout = overlay_frame(frame, area, &model, &style);
        let inner = layout.inner;

        if inner.height < MIN_COMPARE_INNER_HEIGHT || inner.width < MIN_COMPARE_INNER_WIDTH {
            return;
        }

        let div_area = Rect::new(inner.x, inner.y, inner.width, DIVERGENCE_INFO_HEIGHT);
        let div_lines = vec![
            Line::from(vec![
                Span::styled(" Diverges at: ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    cmp.divergence_id
                        .map(|id| format!("#{}", id))
                        .unwrap_or_else(|| "root".to_string()),
                    Style::default().fg(Color::Yellow),
                ),
                Span::styled(
                    format!(" — {}", cmp.divergence_summary),
                    Style::default().fg(Color::Gray),
                ),
            ]),
            Line::from(vec![Span::styled(
                " ←/→: pane  j/k: scroll  s: switch  q: close",
                Style::default().fg(Color::DarkGray),
            )]),
        ];
        frame.render_widget(
            Paragraph::new(div_lines).wrap(Wrap { trim: false }),
            div_area,
        );

        let pane_area = Rect::new(
            inner.x,
            inner.y.saturating_add(DIVERGENCE_INFO_HEIGHT),
            inner.width,
            inner.height.saturating_sub(DIVERGENCE_INFO_HEIGHT),
        );
        let panes = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(pane_area);

        render_comparison_pane(
            frame,
            &cmp.name_a,
            &cmp.branch_a,
            cmp.tokens_a,
            self.model.scroll_a,
            !self.model.right_focused,
            panes[0],
        );
        render_comparison_pane(
            frame,
            &cmp.name_b,
            &cmp.branch_b,
            cmp.tokens_b,
            self.model.scroll_b,
            self.model.right_focused,
            panes[1],
        );
    }
}

fn compare_overlay_model(area: Rect) -> rat_chrome::OverlayModel {
    centered_overlay_model(
        percent_axis(area.width, COMPARE_SIZE_PERCENT, MIN_COMPARE_WIDTH),
        percent_axis(area.height, COMPARE_SIZE_PERCENT, MIN_COMPARE_HEIGHT),
        " Branch Comparison ",
    )
}

/// Render one pane of the comparison
#[allow(clippy::too_many_arguments)]
fn render_comparison_pane(
    frame: &mut Frame,
    name: &str,
    blocks: &[CompareBlock],
    total_tokens: usize,
    scroll: usize,
    focused: bool,
    area: Rect,
) {
    let border_color = if focused {
        Color::Cyan
    } else {
        Color::DarkGray
    };
    let title = format!(" {} ({} unique, {}tok) ", name, blocks.len(), total_tokens);

    let block = Block::default()
        .title(Span::styled(
            title,
            Style::default()
                .fg(border_color)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if blocks.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "(no unique blocks)",
                Style::default().fg(Color::DarkGray),
            )),
            inner,
        );
        return;
    }

    let mut lines = Vec::new();
    for (i, b) in blocks.iter().enumerate().skip(scroll) {
        let num_style = if focused {
            Style::default().fg(Color::White)
        } else {
            Style::default().fg(Color::Gray)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("#{} ", b.id), num_style),
            Span::styled(
                &b.preview,
                Style::default().fg(if i == scroll {
                    Color::White
                } else {
                    Color::Gray
                }),
            ),
        ]));

        // Detail counts (compact stats line)
        if !b.detail_counts.is_empty() {
            let stats: Vec<String> = b
                .detail_counts
                .iter()
                .map(|(label, count)| {
                    // Abbreviate common labels
                    let short_label = match label.as_str() {
                        "responses" => "r",
                        "tools" => "t",
                        "tool_calls" => "t",
                        _ => label,
                    };
                    format!("{}{}", count, short_label)
                })
                .collect();

            let mut stats_text = format!("  {}", stats.join(" "));
            if b.tokens > 0 {
                stats_text.push_str(&format!(" {}tok", b.tokens));
            }

            lines.push(Line::from(Span::styled(
                stats_text,
                Style::default().fg(Color::DarkGray),
            )));
        } else if b.tokens > 0 {
            lines.push(Line::from(Span::styled(
                format!("  {}tok", b.tokens),
                Style::default().fg(Color::DarkGray),
            )));
        }
    }

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::CompareBlock;

    fn make_comparison() -> BranchComparison {
        BranchComparison {
            divergence_id: Some(0),
            divergence_summary: "root".to_string(),
            branch_a: vec![
                CompareBlock::new(1, "branch-a".to_string(), 200)
                    .add_detail_count("responses", 2)
                    .add_detail_count("tools", 1),
            ],
            branch_b: vec![
                CompareBlock::new(2, "branch-b".to_string(), 150).add_detail_count("responses", 1),
            ],
            leaf_a: 1,
            leaf_b: 2,
            name_a: "Branch A".to_string(),
            name_b: "Branch B".to_string(),
            tokens_a: 200,
            tokens_b: 150,
        }
    }

    #[test]
    fn view_toggle_focus() {
        let mut view = BranchCompareView::new();
        assert!(!view.model.right_focused);
        view.toggle_focus();
        assert!(view.model.right_focused);
        view.toggle_focus();
        assert!(!view.model.right_focused);
    }

    #[test]
    fn view_scroll_clamps() {
        let comparison = make_comparison();
        let mut view = BranchCompareView::new();
        view.open(comparison);

        // Each branch has 1 unique block
        view.scroll_down();
        assert_eq!(view.model.scroll_a, 0); // clamped (only 1 block)

        // Scroll up from 0 stays at 0
        view.scroll_up();
        assert_eq!(view.model.scroll_a, 0);
    }

    #[test]
    fn focused_leaf_id_tracks_pane() {
        let comparison = make_comparison();
        let mut view = BranchCompareView::new();
        view.open(comparison);

        assert_eq!(view.focused_leaf_id(), Some(1)); // left focused
        view.toggle_focus();
        assert_eq!(view.focused_leaf_id(), Some(2)); // right focused
    }

    #[test]
    fn close_clears_state() {
        let comparison = make_comparison();
        let mut view = BranchCompareView::new();
        view.open(comparison);
        assert!(view.model.visible);
        assert!(view.model.comparison.is_some());

        view.close();
        assert!(!view.model.visible);
        assert!(view.model.comparison.is_none());
    }

    #[test]
    fn open_sets_initial_state() {
        let comparison = make_comparison();
        let mut view = BranchCompareView::new();
        view.open(comparison);

        assert!(view.model.visible);
        assert!(view.model.comparison.is_some());
        assert!(!view.model.right_focused);
        assert_eq!(view.model.scroll_a, 0);
        assert_eq!(view.model.scroll_b, 0);
    }

    const VIEWPORT_WIDTH: u16 = 100;
    const VIEWPORT_HEIGHT: u16 = 30;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";
    const DIVERGENCE_LABEL_OFFSET: u16 = 1;

    #[test]
    fn visible_compare_view_uses_chrome_and_renders_divergence() {
        let mut view = BranchCompareView::new();
        view.open(make_comparison());

        let buffer = render_compare(&view, viewport());
        let layout =
            rat_chrome::compute_overlay_layout(viewport(), &compare_overlay_model(viewport()));
        let label_x = layout.inner.x + DIVERGENCE_LABEL_OFFSET;

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Cyan);
        assert_eq!(buffer[(label_x, layout.inner.y)].symbol(), "D");
    }

    #[test]
    fn hidden_compare_view_is_noop() {
        let view = BranchCompareView::new();

        let expected = render_background(viewport());
        let actual = render_compare(&view, viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn tiny_compare_view_area_does_not_panic() {
        let mut view = BranchCompareView::new();
        view.open(make_comparison());

        let buffer = render_compare(&view, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    fn render_compare(view: &BranchCompareView, viewport: Rect) -> ratatui::buffer::Buffer {
        let backend =
            ratatui::backend::TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                view.render(frame, area);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn render_background(viewport: Rect) -> ratatui::buffer::Buffer {
        let backend =
            ratatui::backend::TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn render_test_background(frame: &mut Frame, area: Rect) {
        let line = Line::from(BACKGROUND_CELL.repeat(usize::from(area.width)));
        let rows = vec![line; usize::from(area.height)];
        frame.render_widget(Paragraph::new(rows), area);
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
