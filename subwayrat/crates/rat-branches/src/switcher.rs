//! Generic branch switcher — floating overlay for quick tree node switching with filtering
//!
//! Provides a type-ahead filtered list picker for tree nodes, suitable for
//! branch switching or general node selection scenarios.

use rat_chrome::overlay_frame;
use rat_chrome::terminal_text::truncate_to_width_with_ellipsis;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::text::Span;
use ratatui::widgets::Paragraph;

use crate::chrome::{centered_overlay_model, clamped_axis, overlay_style};
use crate::tree::{TreeNode, find_leaves, walk_to_root};

const SWITCHER_WIDTH: u16 = 60;
const SWITCHER_HEIGHT: u16 = 16;
const MIN_SWITCHER_INNER_WIDTH: u16 = 4;
const MIN_SWITCHER_INNER_HEIGHT: u16 = 2;
const FILTER_HEIGHT: u16 = 1;
/// Rows one entry occupies: the name line and the (truncated) preview line.
const ENTRY_VISUAL_HEIGHT: usize = 2;
const PREVIEW_INDENT: &str = "   ";

/// An item for the switcher overlay
#[derive(Debug, Clone)]
pub struct SwitcherItem {
    /// Node ID
    pub node_id: usize,
    /// Display name
    pub name: String,
    /// Preview text (summary of content)
    pub preview: String,
    /// Whether this item is currently active/selected
    pub is_active: bool,
    /// Metadata counts (e.g., message count, token count)
    pub metadata: Vec<(String, usize)>,
}

impl SwitcherItem {
    /// Create a new switcher item
    pub fn new(node_id: usize, name: String, preview: String, is_active: bool) -> Self {
        Self {
            node_id,
            name,
            preview,
            is_active,
            metadata: Vec::new(),
        }
    }

    /// Add metadata (label, value) pair
    pub fn add_metadata(mut self, label: impl Into<String>, value: usize) -> Self {
        self.metadata.push((label.into(), value));
        self
    }
}

/// Pure data model for tree node switcher with filtering
#[derive(Debug, Default)]
pub struct NodeSwitcherModel {
    /// All items
    pub items: Vec<SwitcherItem>,
    /// Current filter text
    pub filter: String,
    /// Selected index in the filtered list
    pub selected: usize,
    /// Whether the switcher is visible
    pub visible: bool,
}

/// Generic tree node switcher with filtering
#[derive(Debug, Default)]
pub struct NodeSwitcher {
    /// The data model
    pub model: NodeSwitcherModel,
}

impl NodeSwitcherModel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open the switcher with nodes from a tree
    ///
    /// The `to_item` function converts each leaf node to a `SwitcherItem`
    pub fn open<N: TreeNode>(
        &mut self,
        nodes: &[N],
        to_item: impl Fn(&N, Vec<usize>) -> SwitcherItem,
    ) {
        let leaves = find_leaves(nodes);

        self.items = leaves
            .iter()
            .filter_map(|&leaf_id| {
                let node = nodes.iter().find(|n| n.id() == leaf_id)?;
                let path = walk_to_root(leaf_id, nodes);
                Some(to_item(node, path))
            })
            .collect();

        // Sort: active first, then by node ID descending (most recent first)
        self.items.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then(b.node_id.cmp(&a.node_id))
        });

        self.filter.clear();
        self.selected = 0;
        self.visible = true;
    }

    /// Close the switcher
    pub fn close(&mut self) {
        self.visible = false;
        self.filter.clear();
    }

    /// Get filtered items based on current filter text
    pub fn filtered_items(&self) -> Vec<&SwitcherItem> {
        let filter_lower = self.filter.to_lowercase();
        self.items
            .iter()
            .filter(|item| {
                filter_lower.is_empty()
                    || item.name.to_lowercase().contains(&filter_lower)
                    || item.preview.to_lowercase().contains(&filter_lower)
            })
            .collect()
    }

    /// Move selection up
    pub fn move_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    /// Move selection down
    pub fn move_down(&mut self) {
        let max = self.filtered_items().len().saturating_sub(1);
        self.selected = (self.selected + 1).min(max);
    }

    /// Type a character into the filter
    pub fn type_char(&mut self, c: char) {
        self.filter.push(c);
        self.selected = 0;
    }

    /// Delete the last filter character
    pub fn backspace(&mut self) {
        self.filter.pop();
        self.selected = 0;
    }

    /// Get the selected item's node ID
    pub fn selected_node_id(&self) -> Option<usize> {
        let filtered = self.filtered_items();
        filtered.get(self.selected).map(|item| item.node_id)
    }
}

impl NodeSwitcher {
    pub fn new() -> Self {
        Self {
            model: NodeSwitcherModel::new(),
        }
    }

    /// Open the switcher with nodes from a tree
    ///
    /// The `to_item` function converts each leaf node to a `SwitcherItem`
    pub fn open<N: TreeNode>(
        &mut self,
        nodes: &[N],
        to_item: impl Fn(&N, Vec<usize>) -> SwitcherItem,
    ) {
        self.model.open(nodes, to_item);
    }

    /// Close the switcher
    pub fn close(&mut self) {
        self.model.close();
    }

    /// Get filtered items based on current filter text
    pub fn filtered_items(&self) -> Vec<&SwitcherItem> {
        self.model.filtered_items()
    }

    /// Move selection up
    pub fn move_up(&mut self) {
        self.model.move_up();
    }

    /// Move selection down
    pub fn move_down(&mut self) {
        self.model.move_down();
    }

    /// Type a character into the filter
    pub fn type_char(&mut self, c: char) {
        self.model.type_char(c);
    }

    /// Delete the last filter character
    pub fn backspace(&mut self) {
        self.model.backspace();
    }

    /// Get the selected item's node ID
    pub fn selected_node_id(&self) -> Option<usize> {
        self.model.selected_node_id()
    }

    /// Render the switcher as a floating overlay
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.model.visible {
            return;
        }

        let model = switcher_overlay_model(area);
        let style = overlay_style(Color::Cyan, Color::Cyan);
        let layout = overlay_frame(frame, area, &model, &style);
        let inner = layout.inner;

        if inner.height < MIN_SWITCHER_INNER_HEIGHT || inner.width < MIN_SWITCHER_INNER_WIDTH {
            return;
        }

        // Filter input line
        let filter_line = Line::from(vec![
            Span::styled(" Filter: ", Style::default().fg(Color::DarkGray)),
            Span::styled(&self.model.filter, Style::default().fg(Color::White)),
            Span::styled(
                "_",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::SLOW_BLINK),
            ),
        ]);

        let filter_area = Rect::new(inner.x, inner.y, inner.width, FILTER_HEIGHT);
        frame.render_widget(Paragraph::new(filter_line), filter_area);

        // Item list
        let list_area = Rect::new(
            inner.x,
            inner.y.saturating_add(FILTER_HEIGHT),
            inner.width,
            inner.height.saturating_sub(FILTER_HEIGHT),
        );
        let filtered = self.model.filtered_items();

        let mut lines = Vec::new();
        for (i, item) in filtered.iter().enumerate() {
            let is_selected = i == self.model.selected;

            let bg = if is_selected {
                Color::DarkGray
            } else {
                Color::Reset
            };
            let fg = if is_selected {
                Color::White
            } else {
                Color::Gray
            };

            let marker = if item.is_active {
                Span::styled("● ", Style::default().fg(Color::Green).bg(bg))
            } else {
                Span::styled("○ ", Style::default().fg(Color::DarkGray).bg(bg))
            };

            let name = Span::styled(
                &item.name,
                Style::default().fg(fg).bg(bg).add_modifier(if is_selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            );

            // Metadata display
            let meta_text = if !item.metadata.is_empty() {
                let parts: Vec<String> = item
                    .metadata
                    .iter()
                    .map(|(label, value)| format!("{} {}", value, label))
                    .collect();
                format!(" ({})", parts.join(", "))
            } else {
                String::new()
            };

            let meta = Span::styled(meta_text, Style::default().fg(Color::DarkGray).bg(bg));

            lines.push(Line::from(vec![
                Span::styled(" ", Style::default().bg(bg)),
                marker,
                name,
                meta,
            ]));

            // Preview line: one row, so an entry is always `ENTRY_VISUAL_HEIGHT` rows tall
            // and the scroll position below can be computed exactly.
            let preview_width = list_area.width.saturating_sub(PREVIEW_INDENT.len() as u16);
            let preview = truncate_to_width_with_ellipsis(&item.preview, preview_width);
            lines.push(Line::from(vec![
                Span::styled(PREVIEW_INDENT, Style::default().bg(bg)),
                Span::styled(preview, Style::default().fg(Color::DarkGray).bg(bg)),
            ]));
        }

        if filtered.is_empty() {
            lines.push(Line::from(Span::styled(
                " No matching items",
                Style::default().fg(Color::DarkGray),
            )));
        }

        // Keep the whole selected entry in view: once it no longer fits on the first page,
        // centre it, but never scroll past its first row or leave its last row below the list.
        let visible_height = usize::from(list_area.height);
        let selected_top = self.model.selected.saturating_mul(ENTRY_VISUAL_HEIGHT);
        let selected_bottom = selected_top.saturating_add(ENTRY_VISUAL_HEIGHT);
        let scroll = if selected_bottom > visible_height {
            selected_top
                .saturating_sub(visible_height / 2)
                .max(selected_bottom - visible_height)
                .min(selected_top)
        } else {
            0
        };
        let scroll = u16::try_from(scroll).unwrap_or(u16::MAX);

        frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), list_area);
    }
}

fn switcher_overlay_model(area: Rect) -> rat_chrome::OverlayModel {
    centered_overlay_model(
        clamped_axis(area.width, SWITCHER_WIDTH),
        clamped_axis(area.height, SWITCHER_HEIGHT),
        " Switch Node ",
    )
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct TestNode {
        id: usize,
        parent: Option<usize>,
        content: String,
    }

    impl TestNode {
        fn new(id: usize, content: &str, parent: Option<usize>) -> Self {
            Self {
                id,
                parent,
                content: content.to_string(),
            }
        }
    }

    impl TreeNode for TestNode {
        fn id(&self) -> usize {
            self.id
        }

        fn parent_id(&self) -> Option<usize> {
            self.parent
        }
    }

    fn node_to_item(node: &TestNode, path: Vec<usize>) -> SwitcherItem {
        SwitcherItem::new(
            node.id(),
            format!("branch-{}", node.id()),
            node.content.clone(),
            node.id() == 1, // make node 1 active for testing
        )
        .add_metadata("msgs", path.len())
    }

    #[test]
    fn open_discovers_leaves() {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "branch-a", Some(0)),
            TestNode::new(2, "branch-b", Some(0)),
        ];

        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);

        assert!(switcher.model.visible);
        assert_eq!(switcher.model.items.len(), 2);
        // Active item should sort first
        assert!(switcher.model.items[0].is_active);
        assert_eq!(switcher.model.items[0].node_id, 1);
    }

    #[test]
    fn filter_narrows_results() {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "implement auth", Some(0)),
            TestNode::new(2, "fix bug in parser", Some(0)),
        ];

        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);
        assert_eq!(switcher.filtered_items().len(), 2);

        switcher.type_char('a');
        switcher.type_char('u');
        switcher.type_char('t');
        switcher.type_char('h');
        // "auth" should match "implement auth"
        let filtered = switcher.filtered_items();
        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].preview.contains("auth"));
    }

    #[test]
    fn backspace_widens_filter() {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "alpha", Some(0)),
            TestNode::new(2, "beta", Some(0)),
        ];

        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);

        switcher.type_char('a');
        switcher.type_char('l');
        assert_eq!(switcher.filtered_items().len(), 1);

        switcher.backspace();
        switcher.backspace();
        assert_eq!(switcher.filtered_items().len(), 2);
    }

    #[test]
    fn navigation_clamps() {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "a", Some(0)),
            TestNode::new(2, "b", Some(0)),
        ];

        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);

        assert_eq!(switcher.model.selected, 0);
        switcher.move_down();
        assert_eq!(switcher.model.selected, 1);
        switcher.move_down();
        assert_eq!(switcher.model.selected, 1); // clamped

        switcher.move_up();
        assert_eq!(switcher.model.selected, 0);
        switcher.move_up();
        assert_eq!(switcher.model.selected, 0); // clamped
    }

    #[test]
    fn selected_node_id_returns_correct() {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "a", Some(0)),
            TestNode::new(2, "b", Some(0)),
        ];

        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);

        assert_eq!(switcher.selected_node_id(), Some(1)); // active first
        switcher.move_down();
        assert_eq!(switcher.selected_node_id(), Some(2));
    }

    #[test]
    fn close_resets_state() {
        let mut switcher = NodeSwitcher::new();
        switcher.model.visible = true;
        switcher.model.filter = "test".to_string();
        switcher.close();
        assert!(!switcher.model.visible);
        assert!(switcher.model.filter.is_empty());
    }

    #[test]
    fn empty_switcher_selected_is_none() {
        let switcher = NodeSwitcher::new();
        assert!(switcher.selected_node_id().is_none());
    }

    const VIEWPORT_WIDTH: u16 = 80;
    const VIEWPORT_HEIGHT: u16 = 20;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";
    const FILTER_LABEL_OFFSET: u16 = 1;

    #[test]
    fn visible_switcher_uses_chrome_and_renders_filter() {
        let switcher = open_switcher();

        let buffer = render_switcher(&switcher, viewport());
        let layout =
            rat_chrome::compute_overlay_layout(viewport(), &switcher_overlay_model(viewport()));
        let filter_x = layout.inner.x + FILTER_LABEL_OFFSET;

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Cyan);
        assert_eq!(buffer[(filter_x, layout.inner.y)].symbol(), "F");
    }

    #[test]
    fn hidden_switcher_is_noop() {
        let switcher = NodeSwitcher::new();

        let expected = render_background(viewport());
        let actual = render_switcher(&switcher, viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn tiny_switcher_area_does_not_panic() {
        let switcher = open_switcher();

        let buffer = render_switcher(&switcher, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    /// Every terminal row of `buffer` as text, newline separated.
    fn buffer_text(buffer: &ratatui::buffer::Buffer) -> String {
        (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A switcher over `leaf_count` leaves whose previews come from `preview`.
    fn switcher_with_leaves(leaf_count: usize, preview: impl Fn(usize) -> String) -> NodeSwitcher {
        let mut nodes = vec![TestNode::new(0, "root", None)];
        nodes.extend((1..=leaf_count).map(|id| TestNode::new(id, &preview(id), Some(0))));
        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);
        switcher
    }

    fn assert_selected_entry_is_drawn(switcher: &NodeSwitcher) {
        let id = switcher.selected_node_id().unwrap();
        let text = buffer_text(&render_switcher(switcher, viewport()));
        for expected in [format!("branch-{id}"), format!("preview-{id}")] {
            assert!(
                text.contains(&expected),
                "{expected:?} is not drawn:\n{text}"
            );
        }
    }

    #[test]
    fn the_selected_entry_stays_fully_visible_while_moving_down() {
        let mut switcher = switcher_with_leaves(8, |id| format!("preview-{id}"));

        for _ in 0..7 {
            assert_selected_entry_is_drawn(&switcher);
            switcher.move_down();
        }
        assert_selected_entry_is_drawn(&switcher);
    }

    #[test]
    fn long_previews_do_not_push_the_selected_entry_out_of_view() {
        let mut switcher =
            switcher_with_leaves(8, |id| format!("preview-{id} {}", "word ".repeat(24)));

        for _ in 0..7 {
            assert_selected_entry_is_drawn(&switcher);
            switcher.move_down();
        }
        assert_selected_entry_is_drawn(&switcher);
    }

    fn open_switcher() -> NodeSwitcher {
        let nodes = vec![
            TestNode::new(0, "root", None),
            TestNode::new(1, "alpha", Some(0)),
        ];
        let mut switcher = NodeSwitcher::new();
        switcher.open(&nodes, node_to_item);
        switcher
    }

    fn render_switcher(switcher: &NodeSwitcher, viewport: Rect) -> ratatui::buffer::Buffer {
        let backend =
            ratatui::backend::TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                switcher.render(frame, area);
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
