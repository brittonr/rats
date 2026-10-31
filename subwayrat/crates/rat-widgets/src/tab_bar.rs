//! Horizontal tab bar widget.
//!
//! Renders a row of tab labels with active/inactive styling.
//! Supports optional count badges like "Tracks (42)".
//! If tabs are removed, the effective active index clamps to the last
//! remaining tab; navigation resumes from that tab.
//! Narrow bars show a contiguous window of whole tabs around the active tab.
//! If even the active tab does not fit, its label is painted without padding
//! or count; full rows remain centered when they fit.

mod animation_runtime;
mod behavior;
mod view;
pub use animation_runtime::{
    SubwayTabsAnimationRuntime, TerminalAnimationDiagnostic, TerminalAnimationEffect,
    TerminalAnimationFrame, apply_terminal_animation_region,
};
pub use behavior::{
    SubwayTabsAdapter, TerminalTabKey, normalize_terminal_tab_key, subway_tabs_adapter_receipt,
};
pub use view::ProjectedTabBar;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use unicode_width::UnicodeWidthStr;

/// A single tab entry.
#[derive(Debug, Clone)]
pub struct Tab {
    pub label: String,
    pub count: Option<usize>,
}

/// Pure data model for a tab bar — no ratatui dependency.
pub struct TabBarModel {
    pub tabs: Vec<Tab>,
    pub active: usize,
}

impl TabBarModel {
    pub fn new(labels: Vec<&str>) -> Self {
        let tabs = labels
            .into_iter()
            .map(|l| Tab {
                label: l.to_string(),
                count: None,
            })
            .collect();
        Self { tabs, active: 0 }
    }

    /// Advance to the next tab, wrapping around.
    pub fn select_next(&mut self) {
        let len = self.tabs.len();
        let next = self.active_index() + 1;
        self.active = if len == 0 || next == len { 0 } else { next };
    }

    /// Move to the previous tab, wrapping around.
    pub fn select_prev(&mut self) {
        let current = self.active_index();
        self.active = if self.tabs.is_empty() {
            0
        } else if current == 0 {
            self.tabs.len() - 1
        } else {
            current - 1
        };
    }

    /// Effective active index after direct changes to the public tab list; 0 when empty.
    pub fn active_index(&self) -> usize {
        self.active.min(self.tabs.len().saturating_sub(1))
    }

    pub fn active_label(&self) -> &str {
        self.tabs
            .get(self.active_index())
            .map_or("", |tab| tab.label.as_str())
    }

    /// Update the count badge for a specific tab.
    /// No-op if `tab_idx` is out of range.
    pub fn set_count(&mut self, tab_idx: usize, count: usize) {
        if let Some(tab) = self.tabs.get_mut(tab_idx) {
            tab.count = Some(count);
        }
    }

    /// Number of tabs.
    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// True if the tab bar has no tabs.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}

/// Horizontal tab bar rendered as styled spans.
pub struct TabBar {
    pub model: TabBarModel,
    active_style: Style,
    inactive_style: Style,
    separator: String,
    border_color: Color,
}

impl TabBar {
    /// Create a tab bar from label strings.
    ///
    /// Defaults: active = Yellow+Bold, inactive = default fg,
    /// separator = " | ", border = Cyan, first tab selected.
    pub fn new(labels: Vec<&str>) -> Self {
        Self {
            model: TabBarModel::new(labels),
            active_style: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            inactive_style: Style::default(),
            separator: " | ".to_string(),
            border_color: Color::Cyan,
        }
    }

    /// Set count badges. Length must match number of tabs;
    /// extra entries are ignored, missing entries left as None.
    pub fn with_counts(mut self, counts: Vec<Option<usize>>) -> Self {
        for (tab, count) in self.model.tabs.iter_mut().zip(counts) {
            tab.count = count;
        }
        self
    }

    /// Set the active tab index (clamped to valid range).
    pub fn with_active(mut self, idx: usize) -> Self {
        self.model.active = idx.min(self.model.tabs.len().saturating_sub(1));
        self
    }

    pub fn with_active_style(mut self, style: Style) -> Self {
        self.active_style = style;
        self
    }

    pub fn with_inactive_style(mut self, style: Style) -> Self {
        self.inactive_style = style;
        self
    }

    pub fn with_separator(mut self, sep: &str) -> Self {
        self.separator = sep.to_string();
        self
    }

    pub fn with_border_color(mut self, color: Color) -> Self {
        self.border_color = color;
        self
    }

    /// Advance to the next tab, wrapping around.
    pub fn select_next(&mut self) {
        self.model.select_next();
    }

    /// Move to the previous tab, wrapping around.
    pub fn select_prev(&mut self) {
        self.model.select_prev();
    }

    pub fn active_index(&self) -> usize {
        self.model.active_index()
    }

    pub fn active_label(&self) -> &str {
        self.model.active_label()
    }

    /// Update the count badge for a specific tab.
    /// No-op if `tab_idx` is out of range.
    pub fn set_count(&mut self, tab_idx: usize, count: usize) {
        self.model.set_count(tab_idx, count);
    }

    /// Number of tabs.
    pub fn len(&self) -> usize {
        self.model.len()
    }

    /// True if the tab bar has no tabs.
    pub fn is_empty(&self) -> bool {
        self.model.is_empty()
    }

    /// Build the line of styled spans for the tab bar.
    fn build_line(&self) -> Line<'_> {
        self.build_line_range(0, self.model.tabs.len())
    }

    fn build_line_range(&self, start: usize, end: usize) -> Line<'_> {
        let sep_style = Style::default().fg(Color::DarkGray);
        let mut spans: Vec<Span<'_>> = Vec::new();
        let active = self.model.active_index();

        for (index, tab) in self.model.tabs[start..end].iter().enumerate() {
            if index > 0 {
                spans.push(Span::styled(self.separator.as_str(), sep_style));
            }

            let style = if start + index == active {
                self.active_style
            } else {
                self.inactive_style
            };

            let text = match tab.count {
                Some(n) => format!(" {} ({}) ", tab.label, n),
                None => format!(" {} ", tab.label),
            };
            spans.push(Span::styled(text, style));
        }

        Line::from(spans)
    }

    fn visible_tab_range(&self, available_width: u16) -> (usize, usize, bool) {
        let active = self.model.active_index();
        let Some(tab) = self.model.tabs.get(active) else {
            return (0, 0, false);
        };
        let width = usize::from(available_width);
        let mut used = tab_width(tab);
        if used > width {
            return (active, active + 1, true);
        }
        let separator_width = UnicodeWidthStr::width(self.separator.as_str());
        let mut start = active;
        let mut end = active + 1;

        while start > 0 {
            let cost = separator_width.saturating_add(tab_width(&self.model.tabs[start - 1]));
            if cost > width.saturating_sub(used) {
                break;
            }
            used = used.saturating_add(cost);
            start -= 1;
        }
        while end < self.model.tabs.len() {
            let cost = separator_width.saturating_add(tab_width(&self.model.tabs[end]));
            if cost > width.saturating_sub(used) {
                break;
            }
            used = used.saturating_add(cost);
            end += 1;
        }
        (start, end, false)
    }

    /// Render the tab bar into the given area.
    pub fn render(&self, frame: &mut Frame, area: Rect, block: Option<Block>) {
        let available_width = block
            .as_ref()
            .map_or(area.width, |block| block.inner(area).width);
        let (start, end, unpadded_active) = self.visible_tab_range(available_width);
        let line = if unpadded_active {
            Line::from(Span::styled(
                self.model.tabs[start].label.as_str(),
                self.active_style,
            ))
        } else if start == 0 && end == self.model.tabs.len() {
            self.build_line()
        } else {
            self.build_line_range(start, end)
        };
        let mut paragraph = Paragraph::new(line).alignment(Alignment::Center);
        if let Some(b) = block {
            paragraph = paragraph.block(b);
        }
        frame.render_widget(paragraph, area);
    }

    /// The tab painted under terminal column `column` when [`Self::render`] draws into `area`
    /// with `block`: the same visible window, padding and centring as the paint, so a click can
    /// be mapped to what the user sees. Separators, the margins around the centred labels and
    /// columns outside the bar give `None`.
    #[must_use]
    pub fn tab_at(&self, area: Rect, block: Option<&Block>, column: u16) -> Option<usize> {
        let inner = block.map_or(area, |block| block.inner(area));
        if column < inner.x || column >= inner.right() {
            return None;
        }
        let (start, end, unpadded_active) = self.visible_tab_range(inner.width);
        if end <= start {
            return None;
        }
        // The painted line as (tab index, cells) segments, separated by `self.separator`.
        let segments: Vec<(usize, usize)> = if unpadded_active {
            let label = self.model.tabs[start].label.as_str();
            vec![(start, UnicodeWidthStr::width(label))]
        } else {
            (start..end)
                .map(|index| (index, tab_width(&self.model.tabs[index])))
                .collect()
        };
        let separator_width = UnicodeWidthStr::width(self.separator.as_str());
        let line_width = segments.iter().map(|(_, width)| width).sum::<usize>()
            + separator_width * (segments.len() - 1);
        // `Alignment::Center` starts a line `width / 2 - line_width / 2` cells in.
        let mut x =
            usize::from(inner.x) + (usize::from(inner.width) / 2).saturating_sub(line_width / 2);
        for (index, width) in segments {
            if (x..x + width).contains(&usize::from(column)) {
                return Some(index);
            }
            x += width + separator_width;
        }
        None
    }
}

fn tab_width(tab: &Tab) -> usize {
    let label_width = UnicodeWidthStr::width(tab.label.as_str());
    match tab.count {
        Some(count) => {
            let digits = count.checked_ilog10().unwrap_or(0) + 1;
            label_width + usize::try_from(digits).expect("digit count fits usize") + 5
        }
        None => label_width + 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn new_sets_defaults() {
        let bar = TabBar::new(vec!["A", "B", "C"]);
        assert_eq!(bar.active_index(), 0);
        assert_eq!(bar.active_label(), "A");
        assert_eq!(bar.len(), 3);
    }

    #[test]
    fn with_active_clamps() {
        let bar = TabBar::new(vec!["A", "B"]).with_active(99);
        assert_eq!(bar.active_index(), 1);
    }

    #[test]
    fn select_next_wraps() {
        let mut bar = TabBar::new(vec!["A", "B", "C"]);
        bar.select_next();
        assert_eq!(bar.active_index(), 1);
        bar.select_next();
        assert_eq!(bar.active_index(), 2);
        bar.select_next();
        assert_eq!(bar.active_index(), 0); // wrapped
    }

    #[test]
    fn select_prev_wraps() {
        let mut bar = TabBar::new(vec!["A", "B", "C"]);
        assert_eq!(bar.active_index(), 0);
        bar.select_prev();
        assert_eq!(bar.active_index(), 2); // wrapped
        bar.select_prev();
        assert_eq!(bar.active_index(), 1);
    }

    #[test]
    fn navigation_on_empty() {
        let mut bar = TabBar::new(vec![]);
        bar.select_next(); // should not panic
        bar.select_prev();
        assert_eq!(bar.len(), 0);
        assert!(bar.is_empty());
    }

    #[test]
    fn set_count_updates_badge() {
        let mut bar = TabBar::new(vec!["Tracks", "Albums"]);
        bar.set_count(0, 42);
        bar.set_count(1, 7);
        assert_eq!(bar.model.tabs[0].count, Some(42));
        assert_eq!(bar.model.tabs[1].count, Some(7));
    }

    #[test]
    fn set_count_out_of_range_is_noop() {
        let mut bar = TabBar::new(vec!["A"]);
        bar.set_count(5, 99); // should not panic
        assert_eq!(bar.model.tabs[0].count, None);
    }

    #[test]
    fn with_counts_builder() {
        let bar = TabBar::new(vec!["A", "B", "C"]).with_counts(vec![Some(10), None, Some(30)]);
        assert_eq!(bar.model.tabs[0].count, Some(10));
        assert_eq!(bar.model.tabs[1].count, None);
        assert_eq!(bar.model.tabs[2].count, Some(30));
    }

    #[test]
    fn build_line_without_counts() {
        let bar = TabBar::new(vec!["Foo", "Bar"]);
        let line = bar.build_line();
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(text, " Foo  |  Bar ");
    }

    #[test]
    fn build_line_with_counts() {
        let bar = TabBar::new(vec!["Tracks", "Albums"]).with_counts(vec![Some(42), None]);
        let line = bar.build_line();
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(text, " Tracks (42)  |  Albums ");
    }

    #[test]
    fn active_label_tracks_selection() {
        let mut bar = TabBar::new(vec!["One", "Two", "Three"]);
        assert_eq!(bar.active_label(), "One");
        bar.select_next();
        assert_eq!(bar.active_label(), "Two");
        bar.select_next();
        assert_eq!(bar.active_label(), "Three");
        bar.select_next();
        assert_eq!(bar.active_label(), "One");
    }

    #[test]
    fn active_style_applied_correctly() {
        let bar = TabBar::new(vec!["A", "B"]).with_active(1);
        let line = bar.build_line();
        // First span is "A" (inactive), then separator, then "B" (active)
        assert_eq!(line.spans[0].style, bar.inactive_style);
        assert_eq!(line.spans[2].style, bar.active_style);
    }

    #[test]
    fn removing_active_tab_keeps_last_valid_tab_selected_and_painted() {
        let mut bar = TabBar::new(vec!["A", "B", "C"]).with_active(2);
        bar.model.tabs.pop();

        assert_eq!(bar.active_index(), 1);
        assert_eq!(bar.active_label(), "B");
        let mut terminal = Terminal::new(TestBackend::new(20, 1)).unwrap();
        terminal
            .draw(|frame| bar.render(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let b = (0..buffer.area.width)
            .map(|x| &buffer[(x, 0)])
            .find(|cell| cell.symbol() == "B")
            .unwrap();
        assert!(b.modifier.contains(Modifier::BOLD));

        bar.select_next();
        assert_eq!(bar.active_label(), "A");
        bar.select_prev();
        assert_eq!(bar.active_label(), "B");

        bar.model.tabs.clear();
        assert_eq!(bar.active_index(), 0);
        assert_eq!(bar.active_label(), "");
    }

    #[test]
    fn narrow_tab_bar_keeps_active_label_painted_after_navigation() {
        let mut bar = TabBar::new(vec!["A", "B", "C", "D"]).with_active(3);
        for label in ["D", "C"] {
            let mut terminal = Terminal::new(TestBackend::new(8, 1)).unwrap();
            terminal
                .draw(|frame| bar.render(frame, frame.area(), None))
                .unwrap();
            assert!(
                terminal.backend().buffer().content().iter().any(|cell| {
                    cell.symbol() == label && cell.modifier.contains(Modifier::BOLD)
                }),
                "active {label} was clipped"
            );
            bar.select_prev();
        }

        let bar = TabBar::new(vec!["A", "B", "C", "D"]).with_active(3);
        let mut terminal = Terminal::new(TestBackend::new(10, 3)).unwrap();
        terminal
            .draw(|frame| bar.render(frame, frame.area(), Some(Block::bordered())))
            .unwrap();
        assert!(
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| { cell.symbol() == "D" && cell.modifier.contains(Modifier::BOLD) })
        );

        let mut terminal = Terminal::new(TestBackend::new(1, 1)).unwrap();
        terminal
            .draw(|frame| bar.render(frame, frame.area(), None))
            .unwrap();
        assert!(
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| { cell.symbol() == "D" && cell.modifier.contains(Modifier::BOLD) }),
            "the only cell should show the active label, not padding"
        );
    }

    #[test]
    fn tab_window_uses_cell_width_for_wide_labels_and_count_badges() {
        let bar = TabBar::new(vec!["界", "B"])
            .with_counts(vec![Some(0), None])
            .with_active(1)
            .with_separator("|");
        for (width, show_neighbor) in [(11, false), (12, true)] {
            let mut terminal = Terminal::new(TestBackend::new(width, 1)).unwrap();
            terminal
                .draw(|frame| bar.render(frame, frame.area(), None))
                .unwrap();
            let cells = terminal.backend().buffer().content();
            assert_eq!(
                cells.iter().any(|cell| cell.symbol() == "界"),
                show_neighbor,
                "wrong neighbor visibility at width {width}"
            );
            assert!(
                cells
                    .iter()
                    .any(|cell| cell.symbol() == "B" && cell.modifier.contains(Modifier::BOLD)),
                "active tab missing at width {width}"
            );
        }
    }

    #[test]
    fn out_of_range_public_active_index_reconciles_before_navigation() {
        let mut bar = TabBar::new(vec!["A", "B"]);
        bar.model.active = usize::MAX;
        assert_eq!(bar.active_index(), 1);
        assert_eq!(bar.active_label(), "B");
        bar.select_next();
        assert_eq!(bar.active_index(), 0);
        assert_eq!(bar.active_label(), "A");
    }

    #[test]
    fn tab_at_agrees_with_the_painted_labels_for_every_width_and_active_tab() {
        // No two labels share a character, so a painted symbol identifies its tab.
        let labels = ["Alpha", "Brevo", "Cyd", "界", "Xmz"];
        for width in [4u16, 9, 16, 24, 40, 80] {
            for active in 0..labels.len() {
                let bar = TabBar::new(labels.to_vec()).with_active(active);
                let area = Rect::new(2, 0, width, 1);
                let mut terminal = Terminal::new(TestBackend::new(width + 4, 1)).unwrap();
                terminal
                    .draw(|frame| bar.render(frame, area, None))
                    .unwrap();
                let buffer = terminal.backend().buffer();

                for column in 0..width + 4 {
                    let symbol = buffer[(column, 0)].symbol().to_string();
                    let owner = labels
                        .iter()
                        .position(|label| label.contains(symbol.as_str()));
                    let hit = bar.tab_at(area, None, column);
                    if symbol.trim().is_empty() || symbol == "|" || owner.is_none() {
                        continue;
                    }
                    // A painted label cell belongs to that tab.
                    assert_eq!(
                        hit, owner,
                        "width {width}, active {active}, column {column}, painted {symbol:?}"
                    );
                }
                // Outside the bar's area nothing is hit.
                assert_eq!(bar.tab_at(area, None, 0), None);
                assert_eq!(bar.tab_at(area, None, width + 3), None);
            }
        }
    }
}
