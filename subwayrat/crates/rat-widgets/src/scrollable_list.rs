//! Inline scrollable list with selection tracking.
//!
//! Unlike [`SelectList`](crate::SelectList) (which renders as a centered popup), this widget
//! renders within its given [`Rect`] — suitable for main content panels like track lists,
//! queues, and search results. Its scroll offset tracks Ratatui's resolved
//! viewport after rendering, including multi-line item adjustments.
//! An item taller than the viewport displays its first fitting lines rather
//! than disappearing; navigation still advances by whole item.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Text;
use ratatui::widgets::{Block, HighlightSpacing, List, ListItem, ListState};

use crate::theme::WidgetTheme;

/// Pure data model for a scrollable list — no ratatui dependency.
#[derive(Debug, Clone)]
pub struct ScrollableListModel {
    pub items: Vec<String>,
    pub selected: usize,
    /// Ratatui's resolved item offset after the last render.
    pub scroll_offset: usize,
}

impl ScrollableListModel {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            selected: 0,
            scroll_offset: 0,
        }
    }

    /// Move selection up by one, wrapping to the bottom.
    pub fn move_up(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.selected == 0 {
            self.selected = self.items.len() - 1;
        } else {
            self.selected -= 1;
        }
    }

    /// Move selection down by one, wrapping to the top.
    pub fn move_down(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.selected >= self.items.len() - 1 {
            self.selected = 0;
        } else {
            self.selected += 1;
        }
    }

    /// Jump to a specific index, clamped to the valid range.
    pub fn move_to(&mut self, idx: usize) {
        if self.items.is_empty() {
            self.selected = 0;
        } else {
            self.selected = idx.min(self.items.len() - 1);
        }
    }

    /// Move up by `page_size` items, stopping at 0.
    pub fn page_up(&mut self, page_size: usize) {
        self.selected = self.selected.saturating_sub(page_size);
    }

    /// Move down by `page_size` items, stopping at the last item even when
    /// adding the page size to the selected index would overflow.
    pub fn page_down(&mut self, page_size: usize) {
        if self.items.is_empty() {
            return;
        }
        self.selected = self
            .selected
            .saturating_add(page_size)
            .min(self.items.len() - 1);
    }

    pub fn move_to_top(&mut self) {
        self.selected = 0;
    }

    pub fn move_to_bottom(&mut self) {
        if self.items.is_empty() {
            self.selected = 0;
        } else {
            self.selected = self.items.len() - 1;
        }
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected_item(&self) -> Option<&str> {
        self.items.get(self.selected).map(|s| s.as_str())
    }

    /// Replace the item list, clamping an out-of-bounds selection. An empty
    /// list resets the scroll offset; rendering adjusts it for a nonempty list.
    pub fn set_items(&mut self, items: Vec<String>) {
        self.items = items;
        if self.items.is_empty() {
            self.selected = 0;
            self.scroll_offset = 0;
        } else if self.selected >= self.items.len() {
            self.selected = self.items.len() - 1;
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// An inline scrollable list that tracks selection and scroll offset.
///
/// Wraps ratatui's [`List`] + [`ListState`] with navigation helpers and
/// automatic scroll-to-selected behavior. Renders within its given area
/// rather than as a popup overlay.
#[derive(Debug, Clone)]
pub struct ScrollableList {
    pub model: ScrollableListModel,
    highlight_symbol: String,
    border_color: Color,
    highlight_style: Style,
    normal_style: Style,
}

impl ScrollableList {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            model: ScrollableListModel::new(items),
            highlight_symbol: "> ".to_string(),
            border_color: Color::Blue,
            highlight_style: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            normal_style: Style::default().fg(Color::DarkGray),
        }
    }

    // -- builder methods --

    pub fn with_highlight_symbol(mut self, s: &str) -> Self {
        self.highlight_symbol = s.to_string();
        self
    }

    pub fn with_border_color(mut self, c: Color) -> Self {
        self.border_color = c;
        self
    }

    pub fn with_highlight_style(mut self, s: Style) -> Self {
        self.highlight_style = s;
        self
    }

    pub fn with_normal_style(mut self, s: Style) -> Self {
        self.normal_style = s;
        self
    }

    // -- navigation delegation --

    /// Move selection up by one, wrapping to the bottom.
    pub fn move_up(&mut self) {
        self.model.move_up();
    }

    /// Move selection down by one, wrapping to the top.
    pub fn move_down(&mut self) {
        self.model.move_down();
    }

    /// Jump to a specific index, clamped to the valid range.
    pub fn move_to(&mut self, idx: usize) {
        self.model.move_to(idx);
    }

    /// Move up by `page_size` items, stopping at 0.
    pub fn page_up(&mut self, page_size: usize) {
        self.model.page_up(page_size);
    }

    /// Move down by `page_size` items, stopping at the last item even when
    /// adding the page size to the selected index would overflow.
    pub fn page_down(&mut self, page_size: usize) {
        self.model.page_down(page_size);
    }

    pub fn move_to_top(&mut self) {
        self.model.move_to_top();
    }

    pub fn move_to_bottom(&mut self) {
        self.model.move_to_bottom();
    }

    // -- accessor delegation --

    pub fn selected_index(&self) -> usize {
        self.model.selected_index()
    }

    pub fn selected_item(&self) -> Option<&str> {
        self.model.selected_item()
    }

    /// Replace the item list, clamping an out-of-bounds selection. An empty
    /// list resets the scroll offset; rendering adjusts it for a nonempty list.
    pub fn set_items(&mut self, items: Vec<String>) {
        self.model.set_items(items);
    }

    pub fn len(&self) -> usize {
        self.model.len()
    }

    pub fn is_empty(&self) -> bool {
        self.model.is_empty()
    }

    // -- rendering --

    /// Render the list within `area`.
    ///
    /// If `block` is `Some`, the block is drawn around the list and the
    /// visible height is reduced by the border rows. The selected item is
    /// kept visible by adjusting the offset before rendering and retaining
    /// Ratatui's final offset afterward. Items taller than the visible height
    /// show only their first fitting lines without changing the model text.
    pub fn render(&mut self, frame: &mut Frame, area: Rect, block: Option<Block>) {
        let inner = match &block {
            Some(b) => b.inner(area),
            None => area,
        };
        let visible_height = inner.height as usize;

        // Adjust scroll offset so the selected item stays visible.
        if visible_height > 0 {
            if self.model.selected < self.model.scroll_offset {
                self.model.scroll_offset = self.model.selected;
            } else if self.model.selected >= self.model.scroll_offset + visible_height {
                self.model.scroll_offset = self.model.selected - visible_height + 1;
            }
        }

        let list_items: Vec<ListItem> = self
            .model
            .items
            .iter()
            .map(|item| {
                let text: Text<'_> = if item.is_empty() {
                    Text::raw("")
                } else {
                    item.lines().take(visible_height).collect()
                };
                ListItem::new(text).style(self.normal_style)
            })
            .collect();

        // Ratatui paints a highlight symbol wider than the area past its right edge.
        let highlight_symbol =
            rat_chrome::terminal_text::truncate_to_width(&self.highlight_symbol, inner.width);
        let mut widget = List::new(list_items)
            .highlight_symbol(highlight_symbol.as_str())
            .highlight_style(self.highlight_style)
            .highlight_spacing(HighlightSpacing::Always);

        if let Some(b) = block {
            widget = widget.block(b);
        }

        let mut state = ListState::default()
            .with_selected(Some(self.model.selected))
            .with_offset(self.model.scroll_offset);

        frame.render_stateful_widget(widget, area, &mut state);
        self.model.scroll_offset = state.offset();
    }

    /// Build a `ScrollableList` styled from a [`WidgetTheme`].
    pub fn themed(items: Vec<String>, theme: &WidgetTheme) -> Self {
        Self {
            model: ScrollableListModel::new(items),
            highlight_symbol: "> ".to_string(),
            border_color: theme.border_focused,
            highlight_style: theme.highlight_style(),
            normal_style: Style::default().fg(theme.text_muted),
        }
    }

    /// Render using colors from the given [`WidgetTheme`], ignoring the
    /// per-instance style fields. Useful when the theme may change at
    /// runtime.
    pub fn render_themed(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        block: Option<Block>,
        theme: &WidgetTheme,
    ) {
        self.highlight_style = theme.highlight_style();
        self.normal_style = Style::default().fg(theme.text_muted);
        self.border_color = theme.border_focused;
        self.render(frame, area, block);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn items_5() -> Vec<String> {
        (1..=5).map(|i| format!("Item {i}")).collect()
    }

    // -- construction --

    #[test]
    fn new_starts_at_zero() {
        let list = ScrollableList::new(items_5());
        assert_eq!(list.model.selected_index(), 0);
        assert_eq!(list.model.selected_item(), Some("Item 1"));
        assert_eq!(list.len(), 5);
        assert!(!list.is_empty());
    }

    #[test]
    fn empty_list() {
        let list = ScrollableList::new(vec![]);
        assert_eq!(list.model.selected_index(), 0);
        assert_eq!(list.model.selected_item(), None);
        assert!(list.is_empty());
    }

    // -- move_down wrapping --

    #[test]
    fn move_down_wraps_to_top() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 4; // last item
        list.move_down();
        assert_eq!(list.model.selected_index(), 0);
    }

    #[test]
    fn move_down_normal() {
        let mut list = ScrollableList::new(items_5());
        list.move_down();
        assert_eq!(list.model.selected_index(), 1);
    }

    #[test]
    fn move_down_empty() {
        let mut list = ScrollableList::new(vec![]);
        list.move_down(); // should not panic
        assert_eq!(list.model.selected_index(), 0);
    }

    // -- move_up wrapping --

    #[test]
    fn move_up_wraps_to_bottom() {
        let mut list = ScrollableList::new(items_5());
        list.move_up();
        assert_eq!(list.model.selected_index(), 4);
    }

    #[test]
    fn move_up_normal() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 3;
        list.move_up();
        assert_eq!(list.model.selected_index(), 2);
    }

    #[test]
    fn move_up_empty() {
        let mut list = ScrollableList::new(vec![]);
        list.move_up(); // should not panic
        assert_eq!(list.model.selected_index(), 0);
    }

    // -- move_to clamping --

    #[test]
    fn move_to_clamps_to_last() {
        let mut list = ScrollableList::new(items_5());
        list.move_to(100);
        assert_eq!(list.model.selected_index(), 4);
    }

    #[test]
    fn move_to_valid() {
        let mut list = ScrollableList::new(items_5());
        list.move_to(2);
        assert_eq!(list.model.selected_index(), 2);
        assert_eq!(list.model.selected_item(), Some("Item 3"));
    }

    #[test]
    fn move_to_empty() {
        let mut list = ScrollableList::new(vec![]);
        list.move_to(5);
        assert_eq!(list.model.selected_index(), 0);
    }

    // -- page_up / page_down --

    #[test]
    fn page_down_clamps_to_last() {
        let mut list = ScrollableList::new(items_5());
        list.page_down(100);
        assert_eq!(list.model.selected_index(), 4);
    }

    #[test]
    fn page_down_normal() {
        let mut list = ScrollableList::new(items_5());
        list.page_down(2);
        assert_eq!(list.model.selected_index(), 2);
    }

    #[test]
    fn oversized_page_down_clamps_and_paints_last_item() {
        let mut list = ScrollableList::new(items_5());
        list.move_to(2);

        list.page_down(usize::MAX);

        assert_eq!(list.selected_item(), Some("Item 5"));
        let mut terminal = Terminal::new(TestBackend::new(20, 3)).unwrap();
        terminal
            .draw(|frame| list.render(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 2)].symbol(), "I");
        assert_eq!(buffer[(7, 2)].symbol(), "5");
        assert!(buffer[(2, 2)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn multiline_item_scroll_offset_matches_painted_selected_row() {
        let mut list = ScrollableList::new(vec![
            "Line 0\nLine 1".into(),
            "Chosen".into(),
            "After".into(),
        ]);
        list.move_to(1);
        let mut terminal = Terminal::new(TestBackend::new(20, 2)).unwrap();

        terminal
            .draw(|frame| list.render(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 0)].symbol(), "C");
        assert!(buffer[(2, 0)].modifier.contains(Modifier::BOLD));
        assert_eq!(list.model.scroll_offset, 1);

        list.move_to_top();
        terminal
            .draw(|frame| list.render(frame, frame.area(), None))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(2, 0)].symbol(), "L");
        assert_eq!(list.model.scroll_offset, 0);
    }

    #[test]
    fn selected_item_taller_than_viewport_paints_visible_lines_and_remains_navigable() {
        let mut list = ScrollableList::new(vec!["Line 0\nLine 1\nLine 2".into(), "Next".into()]);
        let mut terminal = Terminal::new(TestBackend::new(20, 2)).unwrap();
        terminal
            .draw(|frame| list.render(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 0)].symbol(), "L");
        assert_eq!(buffer[(2, 1)].symbol(), "L");
        assert!(buffer[(2, 0)].modifier.contains(Modifier::BOLD));
        assert_eq!(list.model.scroll_offset, 0);
        assert_eq!(list.selected_item(), Some("Line 0\nLine 1\nLine 2"));

        list.move_down();
        terminal
            .draw(|frame| list.render(frame, frame.area(), None))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(2, 0)].symbol(), "N");
        assert_eq!(list.model.scroll_offset, 1);
    }

    #[test]
    fn page_up_clamps_to_zero() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 1;
        list.page_up(10);
        assert_eq!(list.model.selected_index(), 0);
    }

    #[test]
    fn page_up_normal() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 4;
        list.page_up(2);
        assert_eq!(list.model.selected_index(), 2);
    }

    // -- top / bottom --

    #[test]
    fn move_to_top_and_bottom() {
        let mut list = ScrollableList::new(items_5());
        list.move_to_bottom();
        assert_eq!(list.model.selected_index(), 4);
        list.move_to_top();
        assert_eq!(list.model.selected_index(), 0);
    }

    // -- set_items bounds clamping --

    #[test]
    fn set_items_clamps_selection() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 4;
        list.set_items(vec!["A".into(), "B".into()]);
        assert_eq!(list.model.selected_index(), 1);
        assert_eq!(list.model.selected_item(), Some("B"));
    }

    #[test]
    fn set_items_empty_resets() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 3;
        list.set_items(vec![]);
        assert_eq!(list.model.selected_index(), 0);
        assert_eq!(list.model.scroll_offset, 0);
    }

    #[test]
    fn set_items_preserves_valid_selection() {
        let mut list = ScrollableList::new(items_5());
        list.model.selected = 2;
        list.set_items(vec!["X".into(), "Y".into(), "Z".into()]);
        assert_eq!(list.model.selected_index(), 2);
        assert_eq!(list.model.selected_item(), Some("Z"));
    }

    // -- builder methods --

    #[test]
    fn builder_chain() {
        let list = ScrollableList::new(vec!["a".into()])
            .with_highlight_symbol(">> ")
            .with_border_color(Color::Red)
            .with_highlight_style(Style::default().fg(Color::Green))
            .with_normal_style(Style::default().fg(Color::White));

        assert_eq!(list.highlight_symbol, ">> ");
        assert_eq!(list.border_color, Color::Red);
    }

    #[test]
    fn a_list_narrower_than_its_highlight_symbol_stays_inside_its_area() {
        let mut terminal = Terminal::new(TestBackend::new(4, 2)).unwrap();
        let mut list = ScrollableList::new(items_5()).with_highlight_symbol(">> ");

        terminal
            .draw(|frame| {
                for y in 0..2 {
                    for x in 0..4 {
                        frame.buffer_mut()[(x, y)] = ratatui::buffer::Cell::new("·");
                    }
                }
                list.render(frame, Rect::new(0, 0, 1, 2), None);
            })
            .unwrap();

        let buffer = terminal.backend().buffer();
        for y in 0..2 {
            for x in 1..4 {
                assert_eq!(
                    buffer[(x, y)].symbol(),
                    "·",
                    "cell ({x}, {y}) was overwritten"
                );
            }
        }
    }
}
