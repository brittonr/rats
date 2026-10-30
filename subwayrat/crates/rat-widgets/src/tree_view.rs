//! Tree view for session navigation. Short popups show the selected row
//! instead of leaving the highlight outside the visible viewport.

use rat_chrome::overlay_frame;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::popup_chrome::{
    POPUP_MARGIN, centered_overlay_model, clamped_axis, themed_overlay_style, title,
};
use crate::theme::WidgetTheme;

const TREE_VIEW_WIDTH: u16 = 50;
const TREE_VIEW_HEIGHT: u16 = 20;
const TREE_INDENT: &str = "  ";

/// A tree node. IDs must be unique within a tree to preserve selection across rebuilds.
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: String,
    pub id: String,
    pub children: Vec<TreeNode>,
    pub expanded: bool,
    pub depth: usize,
}

/// Pure data model for a tree view — no ratatui dependency.
pub struct TreeViewModel {
    pub root: Vec<TreeNode>,
    /// Selected visible-row index. Out-of-range values read as the last
    /// visible row and navigation resumes from there; empty trees read as none.
    pub selected: usize,
    pub visible: bool,
    pub flat_cache: Vec<(String, String, usize)>, // (label, id, depth)
}

impl TreeViewModel {
    pub fn new(root: Vec<TreeNode>) -> Self {
        let mut model = Self {
            root,
            selected: 0,
            visible: false,
            flat_cache: Vec::new(),
        };
        model.rebuild_cache();
        model
    }

    /// Rebuild visible rows after topology changes. Keep the selected ID if it
    /// remains visible, select its nearest visible ancestor if collapsed, or
    /// clamp the old index when the node is removed.
    pub fn rebuild_cache(&mut self) {
        let selected_id = self
            .flat_cache
            .get_mut(self.selected)
            .map(|(_, id, _)| std::mem::take(id));
        self.flat_cache.clear();
        fn flatten(
            nodes: &[TreeNode],
            cache: &mut Vec<(String, String, usize)>,
            selected_id: Option<&str>,
            selected_index: &mut Option<usize>,
        ) {
            for node in nodes {
                if selected_index.is_none() && selected_id == Some(node.id.as_str()) {
                    *selected_index = Some(cache.len());
                }
                cache.push((node.label.clone(), node.id.clone(), node.depth));
                if node.expanded {
                    flatten(&node.children, cache, selected_id, selected_index);
                }
            }
        }
        fn contains_id(nodes: &[TreeNode], id: &str) -> bool {
            nodes
                .iter()
                .any(|node| node.id == id || contains_id(&node.children, id))
        }
        fn hidden_parent(nodes: &[TreeNode], id: &str, visible_index: &mut usize) -> Option<usize> {
            for node in nodes {
                let index = *visible_index;
                *visible_index += 1;
                if node.expanded {
                    if let Some(parent) = hidden_parent(&node.children, id, visible_index) {
                        return Some(parent);
                    }
                } else if contains_id(&node.children, id) {
                    return Some(index);
                }
            }
            None
        }

        let mut selected_index = None;
        flatten(
            &self.root,
            &mut self.flat_cache,
            selected_id.as_deref(),
            &mut selected_index,
        );
        self.selected = selected_index
            .or_else(|| {
                selected_id
                    .as_deref()
                    .and_then(|id| hidden_parent(&self.root, id, &mut 0))
            })
            .unwrap_or_else(|| self.selected.min(self.flat_cache.len().saturating_sub(1)));
    }

    fn selected_index(&self) -> usize {
        self.selected.min(self.flat_cache.len().saturating_sub(1))
    }

    pub fn move_up(&mut self) {
        self.selected = self.selected_index().saturating_sub(1);
    }

    pub fn move_down(&mut self) {
        self.selected = self
            .selected_index()
            .saturating_add(1)
            .min(self.flat_cache.len().saturating_sub(1));
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.flat_cache
            .get(self.selected_index())
            .map(|(_, id, _)| id.as_str())
    }
}

pub struct TreeView {
    pub model: TreeViewModel,
    pub title: String,
}

impl TreeView {
    pub fn new(title: impl Into<String>, root: Vec<TreeNode>) -> Self {
        Self {
            model: TreeViewModel::new(root),
            title: title.into(),
        }
    }

    pub fn move_up(&mut self) {
        self.model.move_up();
    }

    pub fn move_down(&mut self) {
        self.model.move_down();
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.model.selected_id()
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.model.visible {
            return;
        }

        let model = tree_overlay_model(area, &self.title);
        let theme = WidgetTheme::default();
        let style = themed_overlay_style(&theme, Color::Blue);
        let layout = overlay_frame(frame, area, &model, &style);

        if layout.inner.width == 0 || layout.inner.height == 0 {
            return;
        }

        let selected_style = Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD);
        frame.render_widget(
            Paragraph::new(tree_lines(
                &self.model,
                selected_style,
                Style::default(),
                usize::from(layout.inner.height),
            )),
            layout.inner,
        );
    }

    pub fn render_themed(&self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        if !self.model.visible {
            return;
        }

        let model = tree_overlay_model(area, &self.title);
        let style = themed_overlay_style(theme, theme.primary);
        let layout = overlay_frame(frame, area, &model, &style);

        if layout.inner.width == 0 || layout.inner.height == 0 {
            return;
        }

        frame.render_widget(
            Paragraph::new(tree_lines(
                &self.model,
                theme.highlight_style(),
                Style::default(),
                usize::from(layout.inner.height),
            )),
            layout.inner,
        );
    }
}

fn tree_overlay_model(area: Rect, title_text: &str) -> rat_chrome::OverlayModel {
    let width = clamped_axis(area.width, TREE_VIEW_WIDTH, POPUP_MARGIN);
    let height = clamped_axis(area.height, TREE_VIEW_HEIGHT, POPUP_MARGIN);

    centered_overlay_model(width, height, title(title_text))
}

fn tree_lines(
    model: &TreeViewModel,
    selected_style: Style,
    normal_style: Style,
    visible_height: usize,
) -> Vec<Line<'static>> {
    let selected = model.selected_index();
    let first_visible = selected.saturating_add(1).saturating_sub(visible_height);
    model
        .flat_cache
        .iter()
        .enumerate()
        .skip(first_visible)
        .take(visible_height)
        .map(|(index, (label, _, depth))| {
            let indent = TREE_INDENT.repeat(*depth);
            let style = if index == selected {
                selected_style
            } else {
                normal_style
            };
            Line::from(Span::styled(format!("{indent}{label}"), style))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rat_chrome::compute_overlay_layout;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::text::Line;

    const VIEWPORT_WIDTH: u16 = 70;
    const VIEWPORT_HEIGHT: u16 = 18;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";
    const TREE_TITLE: &str = "Tree";
    const ROOT_LABEL: &str = "Root";
    const ROOT_ID: &str = "root";

    #[test]
    fn visible_tree_view_uses_chrome_and_renders_root() {
        let mut tree = sample_tree();
        tree.model.visible = true;

        let buffer = render_tree(&tree, viewport());
        let layout = tree_layout(viewport(), &tree);

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Blue);
        assert_eq!(buffer[(layout.inner.x, layout.inner.y)].symbol(), "R");
        assert!(
            buffer[(layout.inner.x, layout.inner.y)]
                .modifier
                .contains(Modifier::BOLD)
        );
    }

    #[test]
    fn hidden_tree_view_is_noop() {
        let tree = sample_tree();

        let expected = render_background(viewport());
        let actual = render_tree(&tree, viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn tiny_tree_view_area_does_not_panic() {
        let mut tree = sample_tree();
        tree.model.visible = true;

        let buffer = render_tree(&tree, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    #[test]
    fn selected_node_stays_visible_in_two_row_popup_while_navigating() {
        let viewport = Rect::new(0, 0, 20, 8);
        let mut tree = TreeView::new(
            TREE_TITLE,
            ["Alpha", "Beta", "Gamma", "Delta"]
                .into_iter()
                .map(|label| TreeNode {
                    label: label.into(),
                    id: label.into(),
                    children: Vec::new(),
                    expanded: false,
                    depth: 0,
                })
                .collect(),
        );
        tree.model.visible = true;
        let inner = tree_layout(viewport, &tree).inner;
        assert_eq!(inner.height, 2);

        for _ in 0..3 {
            tree.move_down();
        }
        assert_eq!(tree.selected_id(), Some("Delta"));
        let buffer = render_tree(&tree, viewport);
        let selected = &buffer[(inner.x, inner.y + 1)];
        assert_eq!(selected.symbol(), "D");
        assert!(selected.modifier.contains(Modifier::BOLD));

        tree.move_up();
        assert_eq!(tree.selected_id(), Some("Gamma"));
        let buffer = render_tree(&tree, viewport);
        let selected = &buffer[(inner.x, inner.y + 1)];
        assert_eq!(selected.symbol(), "G");
        assert!(selected.modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn stale_public_selection_still_paints_and_navigates_visible_nodes() {
        let viewport = Rect::new(0, 0, 20, 8);
        let mut tree = TreeView::new(
            TREE_TITLE,
            ["Alpha", "Beta", "Gamma"]
                .into_iter()
                .map(|label| TreeNode {
                    label: label.into(),
                    id: label.into(),
                    children: Vec::new(),
                    expanded: false,
                    depth: 0,
                })
                .collect(),
        );
        tree.model.visible = true;
        tree.model.selected = usize::MAX;

        let inner = tree_layout(viewport, &tree).inner;
        assert_eq!(inner.height, 2);
        let buffer = render_tree(&tree, viewport);
        let selected = &buffer[(inner.x, inner.y + 1)];
        assert_eq!(selected.symbol(), "G");
        assert!(selected.modifier.contains(Modifier::BOLD));
        assert_eq!(tree.selected_id(), Some("Gamma"));

        tree.move_up();
        assert_eq!(tree.selected_id(), Some("Beta"));
        tree.model.selected = usize::MAX;
        tree.move_down();
        assert_eq!(tree.selected_id(), Some("Gamma"));

        let mut empty = TreeViewModel::new(Vec::new());
        empty.selected = usize::MAX;
        empty.move_down();
        assert_eq!(empty.selected, 0);
        empty.move_up();
        assert_eq!(empty.selected, 0);
        assert_eq!(empty.selected_id(), None);
    }

    #[test]
    fn collapsing_selected_child_reselects_visible_parent() {
        let mut tree = TreeView::new(
            TREE_TITLE,
            vec![TreeNode {
                label: "Parent".into(),
                id: "parent".into(),
                children: vec![TreeNode {
                    label: "Child".into(),
                    id: "child".into(),
                    children: Vec::new(),
                    expanded: false,
                    depth: 1,
                }],
                expanded: true,
                depth: 0,
            }],
        );
        tree.move_down();
        assert_eq!(tree.selected_id(), Some("child"));

        tree.model.root[0].expanded = false;
        tree.model.rebuild_cache();
        assert_eq!(tree.selected_id(), Some("parent"));
        assert_eq!(tree.model.selected, 0);
    }

    #[test]
    fn collapsing_selected_child_does_not_select_unrelated_sibling() {
        let mut tree = TreeView::new(
            TREE_TITLE,
            vec![
                TreeNode {
                    label: "Parent".into(),
                    id: "parent".into(),
                    children: vec![TreeNode {
                        label: "Child".into(),
                        id: "child".into(),
                        children: Vec::new(),
                        expanded: false,
                        depth: 1,
                    }],
                    expanded: true,
                    depth: 0,
                },
                TreeNode {
                    label: "Sibling".into(),
                    id: "sibling".into(),
                    children: Vec::new(),
                    expanded: false,
                    depth: 0,
                },
            ],
        );
        tree.model.visible = true;
        tree.move_down();
        assert_eq!(tree.selected_id(), Some("child"));

        tree.model.root[0].expanded = false;
        tree.model.rebuild_cache();
        assert_eq!(tree.selected_id(), Some("parent"));
        let viewport = Rect::new(0, 0, 20, 8);
        let inner = tree_layout(viewport, &tree).inner;
        let buffer = render_tree(&tree, viewport);
        assert_eq!(buffer[(inner.x, inner.y)].symbol(), "P");
        assert!(buffer[(inner.x, inner.y)].modifier.contains(Modifier::BOLD));
        assert!(
            !buffer[(inner.x, inner.y + 1)]
                .modifier
                .contains(Modifier::BOLD)
        );
    }

    #[test]
    fn inserting_node_before_selection_keeps_selected_identity() {
        let mut tree = TreeView::new(
            TREE_TITLE,
            ["Alpha", "Beta"]
                .into_iter()
                .map(|label| TreeNode {
                    label: label.into(),
                    id: label.into(),
                    children: Vec::new(),
                    expanded: false,
                    depth: 0,
                })
                .collect(),
        );
        tree.move_down();
        assert_eq!(tree.selected_id(), Some("Beta"));

        tree.model.root.insert(
            0,
            TreeNode {
                label: "New".into(),
                id: "new".into(),
                children: Vec::new(),
                expanded: false,
                depth: 0,
            },
        );
        tree.model.rebuild_cache();
        assert_eq!(tree.selected_id(), Some("Beta"));
        assert_eq!(tree.model.selected, 2);
    }

    fn sample_tree() -> TreeView {
        TreeView::new(
            TREE_TITLE,
            vec![TreeNode {
                label: ROOT_LABEL.to_string(),
                id: ROOT_ID.to_string(),
                children: Vec::new(),
                expanded: true,
                depth: 0,
            }],
        )
    }

    fn render_tree(tree: &TreeView, viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                tree.render(frame, area);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn render_background(viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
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

    fn tree_layout(viewport: Rect, tree: &TreeView) -> rat_chrome::OverlayLayout {
        compute_overlay_layout(viewport, &tree_overlay_model(viewport, &tree.title))
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
