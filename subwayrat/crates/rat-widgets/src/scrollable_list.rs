//! Inline scrollable list with selection tracking.
//!
//! Unlike [`SelectList`](crate::SelectList) (which renders as a centered popup), this widget
//! renders within its given [`Rect`] — suitable for main content panels like track lists,
//! queues, and search results. Drawing is by reference: `render_ref` resolves the
//! viewport offset for one pass and never writes the model, styles, or scroll
//! state. An item taller than the viewport displays its first fitting lines
//! rather than disappearing; navigation still advances by whole item.

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Text;
use ratatui::widgets::{
    Block, HighlightSpacing, List, ListItem, ListState, StatefulWidget, Widget,
};

use crate::scroll::ScrollAnchor;
use crate::theme::WidgetTheme;

/// Pure data model for a scrollable list — no ratatui dependency.
#[derive(Debug, Clone)]
pub struct ScrollableListModel {
    pub items: Vec<String>,
    pub selected: usize,
    /// Offset a caller sets for [`ScrollAnchor::Offset`]'s starting point.
    pub scroll_offset: usize,
    /// What the viewport follows; drawing resolves it without changing state.
    pub scroll_anchor: ScrollAnchor,
}

impl ScrollableListModel {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items,
            selected: 0,
            scroll_offset: 0,
            scroll_anchor: ScrollAnchor::Selection,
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

    /// Render the list within `area` through [`ListView`].
    ///
    /// [`ListView`] resolves the offset for the draw and leaves the model as it
    /// found it; drawing never mutates this instance.
    pub fn render_ref(&self, frame: &mut Frame, area: Rect, block: Option<Block>) {
        let mut view = ListView::new(&self.model)
            .highlight_symbol(&self.highlight_symbol)
            .highlight_style(self.highlight_style)
            .normal_style(self.normal_style);
        if let Some(block) = block {
            view = view.block(block);
        }
        frame.render_widget(view, area);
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

    /// Render using colors from the given [`WidgetTheme`] for this draw only.
    ///
    /// The instance's own styles are untouched, so the next draw without a theme
    /// uses them again.
    pub fn render_themed_ref(
        &self,
        frame: &mut Frame,
        area: Rect,
        block: Option<Block>,
        theme: &WidgetTheme,
    ) {
        let mut view = ListView::new(&self.model)
            .highlight_symbol(&self.highlight_symbol)
            .highlight_style(theme.highlight_style())
            .normal_style(Style::default().fg(theme.text_muted));
        if let Some(block) = block {
            view = view.block(block);
        }
        frame.render_widget(view, area);
    }
}

/// Reference renderer for one [`ScrollableListModel`].
///
/// Resolves the viewport offset for the area it is given and borrows the model
/// immutably, so rendering the same model into any number of buffers leaves it
/// unchanged. Block borders reduce the visible height; items taller than the
/// visible height show their first fitting lines without changing model text.
pub struct ListView<'a> {
    model: &'a ScrollableListModel,
    highlight_symbol: String,
    highlight_style: Style,
    normal_style: Style,
    block: Option<Block<'a>>,
}

impl<'a> ListView<'a> {
    /// Creates a view over `model` with the list's default styling.
    pub fn new(model: &'a ScrollableListModel) -> Self {
        Self {
            model,
            highlight_symbol: "> ".to_string(),
            highlight_style: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            normal_style: Style::default().fg(Color::DarkGray),
            block: None,
        }
    }

    pub fn highlight_symbol(mut self, symbol: &str) -> Self {
        self.highlight_symbol = symbol.to_string();
        self
    }

    pub fn highlight_style(mut self, style: Style) -> Self {
        self.highlight_style = style;
        self
    }

    pub fn normal_style(mut self, style: Style) -> Self {
        self.normal_style = style;
        self
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// First item row this view starts from inside `inner`.
    fn offset_for(&self, inner: Rect) -> usize {
        self.model.scroll_anchor.resolve(
            self.model.selected,
            self.model.scroll_offset,
            self.model.items.len(),
            usize::from(inner.height),
        )
    }
}

impl Widget for ListView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let inner = match &self.block {
            Some(block) => block.inner(area),
            None => area,
        };
        let visible_height = inner.height as usize;
        let offset = self.offset_for(inner);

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

        if let Some(block) = self.block {
            widget = widget.block(block);
        }

        // The state is local to this draw: Ratatui resolves item heights from
        // the seed offset and its result is never written back.
        let mut state = ListState::default()
            .with_selected(Some(self.model.selected))
            .with_offset(offset);
        StatefulWidget::render(widget, area, buf, &mut state);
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
            .draw(|frame| list.render_ref(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 2)].symbol(), "I");
        assert_eq!(buffer[(7, 2)].symbol(), "5");
        assert!(buffer[(2, 2)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn repeated_renders_at_varying_heights_never_change_the_model() {
        let mut list = ScrollableList::new((1..=30).map(|i| format!("Item {i}")).collect());
        list.move_to(20);
        let before = (
            list.model.selected,
            list.model.scroll_offset,
            list.model.scroll_anchor,
        );

        for height in [4u16, 12, 4] {
            let mut terminal = Terminal::new(TestBackend::new(20, height)).unwrap();
            terminal
                .draw(|frame| list.render_ref(frame, frame.area(), None))
                .unwrap();

            assert_eq!(
                (
                    list.model.selected,
                    list.model.scroll_offset,
                    list.model.scroll_anchor,
                ),
                before,
                "a {height}-row render must not change the model"
            );
            let buffer = terminal.backend().buffer();
            let highlighted: Vec<u16> = (0..height)
                .filter(|&y| (0..20).any(|x| buffer[(x, y)].modifier.contains(Modifier::BOLD)))
                .collect();
            assert_eq!(
                highlighted.len(),
                1,
                "a {height}-row render paints the selected row once"
            );
        }
    }

    #[test]
    fn list_view_noops_on_zero_area() {
        let list = ScrollableList::new(items_5());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 2));

        ListView::new(&list.model).render(Rect::new(0, 0, 0, 0), &mut buffer);

        assert!(
            buffer.content().iter().all(|cell| cell.symbol() == " "),
            "a zero-area view wrote into the buffer"
        );
    }

    #[test]
    fn multiline_items_keep_the_selected_row_painted_without_moving_the_model() {
        let mut list = ScrollableList::new(vec![
            "Line 0\nLine 1".into(),
            "Chosen".into(),
            "After".into(),
        ]);
        list.move_to(1);
        let mut terminal = Terminal::new(TestBackend::new(20, 2)).unwrap();

        terminal
            .draw(|frame| list.render_ref(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 0)].symbol(), "C");
        assert!(buffer[(2, 0)].modifier.contains(Modifier::BOLD));
        assert_eq!(
            list.model.scroll_offset, 0,
            "the draw wrote the offset back"
        );

        list.move_to_top();
        terminal
            .draw(|frame| list.render_ref(frame, frame.area(), None))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(2, 0)].symbol(), "L");
        assert_eq!(
            list.model.scroll_offset, 0,
            "the draw wrote the offset back"
        );
    }

    #[test]
    fn selected_item_taller_than_viewport_paints_visible_lines_and_remains_navigable() {
        let mut list = ScrollableList::new(vec!["Line 0\nLine 1\nLine 2".into(), "Next".into()]);
        let mut terminal = Terminal::new(TestBackend::new(20, 2)).unwrap();
        terminal
            .draw(|frame| list.render_ref(frame, frame.area(), None))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(2, 0)].symbol(), "L");
        assert_eq!(buffer[(2, 1)].symbol(), "L");
        assert!(buffer[(2, 0)].modifier.contains(Modifier::BOLD));
        assert_eq!(
            list.model.scroll_offset, 0,
            "the draw wrote the offset back"
        );
        assert_eq!(list.selected_item(), Some("Line 0\nLine 1\nLine 2"));

        list.move_down();
        terminal
            .draw(|frame| list.render_ref(frame, frame.area(), None))
            .unwrap();
        assert_eq!(terminal.backend().buffer()[(2, 0)].symbol(), "N");
        assert_eq!(
            list.model.scroll_offset, 0,
            "the draw wrote the offset back"
        );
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
                list.render_ref(frame, Rect::new(0, 0, 1, 2), None);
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

#[cfg(test)]
mod themed_render_tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn items() -> Vec<String> {
        (1..=5).map(|i| format!("Item {i}")).collect()
    }

    fn draw(list: &ScrollableList, themed: bool) -> ratatui::buffer::Buffer {
        let area = Rect::new(0, 0, 20, 4);
        let mut terminal = Terminal::new(TestBackend::new(20, 4)).unwrap();
        terminal
            .draw(|frame| {
                if themed {
                    list.render_themed_ref(frame, area, None, &WidgetTheme::default());
                } else {
                    list.render_ref(frame, area, None);
                }
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    #[test]
    fn a_themed_draw_does_not_restyle_the_instance() {
        let custom = Style::default().bg(Color::Rgb(10, 20, 30));
        let list = ScrollableList::new(items()).with_highlight_style(custom);

        let before = draw(&list, false);
        let themed = draw(&list, true);
        let after = draw(&list, false);

        assert_ne!(themed, before, "the theme did not change the draw");
        assert_eq!(
            after, before,
            "a themed draw restyled the instance for later draws"
        );
    }
}
