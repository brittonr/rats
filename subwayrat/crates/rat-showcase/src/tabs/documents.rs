use rat_markdown::{MarkdownStyle, PlainHighlighter, render_markdown};
use rat_tree::{Tree as RatTree, TreeData, TreeStyle as RatTreeStyle};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::App;
use crate::interaction_surface;

use super::border_style;

pub(super) fn draw_markdown_tab(frame: &mut Frame, area: Rect, _app: &App) {
    let md_text = r#"# rat-markdown

Renders **markdown** into styled ratatui `Span`s.

## Features

- **Bold**, *italic*, and ***bold italic***
- `inline code` with background
- ~~strikethrough~~ text
- [Links](https://example.com) are underlined
- Ordered and unordered lists

### Code blocks

```rust
fn main() {
    println!("Hello from a code block!");
}
```

> Blockquotes render with a vertical bar.

### Lists

1. First ordered item
2. Second ordered item
3. Third ordered item

- Unordered item A
- Unordered item B
  - Nested item

---

That horizontal rule above is `---` in source."#;

    let md_style = MarkdownStyle::from_base(Style::default().fg(Color::Rgb(200, 200, 200)));
    let lines = render_markdown(md_text, &md_style, &PlainHighlighter);

    let block = Block::default()
        .title(Span::styled(
            " Markdown Renderer ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

pub(super) fn draw_editor_tab(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(
            " Editor (type to edit, arrows to move) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    rat_editor::render_editor(
        frame,
        &app.editor,
        inner,
        "> ",
        Color::Rgb(100, 149, 237),
        "Editor",
    );
}

pub(super) fn draw_dialogs_tab(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(area);

    // Confirm dialog — focus 0
    let confirm_block = Block::default()
        .title(Span::styled(
            " ConfirmDialog (←/→) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    frame.render_widget(confirm_block, cols[0]);
    app.confirm.render_themed(frame, cols[0], &app.theme);

    // Input dialog — focus 1
    let input_block = Block::default()
        .title(Span::styled(
            " InputDialog (type) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    frame.render_widget(input_block, cols[1]);
    app.input_dialog.render_themed(frame, cols[1], &app.theme);

    // Tree view — focus 2
    let tree_block = Block::default()
        .title(Span::styled(
            " TreeView (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 2));
    frame.render_widget(tree_block, cols[2]);
    app.tree_view.render_themed(frame, cols[2], &app.theme);
}

/// Rows the tree tab spends on chrome: the title, tab bar, and status bar, the
/// content block's top border, and the tree pane's own two borders.
const TREE_PANE_CHROME_ROWS: u16 = 6;

/// Rows the tree tab's tree pane gets in a terminal of `viewport` size.
pub(crate) fn tree_pane_height(viewport: ratcore::viewport::Viewport) -> usize {
    usize::from(viewport.rows.saturating_sub(TREE_PANE_CHROME_ROWS))
}

pub(super) fn draw_tree_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    _candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let tree_block = Block::default()
        .title(Span::styled(
            " rat-tree (j/k navigate, l/h expand/collapse, Space toggle) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let tree_style = RatTreeStyle::default()
        .with_selected_style(
            Style::default()
                .bg(Color::Rgb(40, 50, 70))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .with_normal_style(Style::default().fg(Color::Rgb(180, 180, 180)));

    let tree_widget = RatTree::new(&app.rat_tree_data)
        .style(tree_style)
        .block(tree_block);

    tree_widget.render_ref(cols[0], frame.buffer_mut(), &app.rat_tree_state);

    // Info panel
    let info = app.rat_tree_state.info();
    let cursor_label = info
        .cursor_node_id
        .map(|id| app.rat_tree_data.node_label(id).to_string())
        .unwrap_or_else(|| "(none)".into());
    let cursor_depth = info
        .cursor_depth
        .map(|d: usize| d.to_string())
        .unwrap_or_else(|| "-".into());
    let is_leaf = info
        .cursor_is_leaf
        .map(|b| if b { "yes" } else { "no" })
        .unwrap_or("-");

    let info_block = Block::default()
        .title(Span::styled(
            " Tree Info ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let info_inner = info_block.inner(cols[1]);
    frame.render_widget(info_block, cols[1]);

    let info_lines = vec![
        Line::from(vec![
            Span::styled(
                "Visible rows:  ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(
                format!("{}", info.visible_count),
                Style::default().fg(Color::Rgb(100, 149, 237)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "Cursor node:   ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(cursor_label, Style::default().fg(Color::Rgb(144, 238, 144))),
        ]),
        Line::from(vec![
            Span::styled(
                "Cursor depth:  ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(cursor_depth, Style::default().fg(Color::Rgb(255, 193, 7))),
        ]),
        Line::from(vec![
            Span::styled(
                "Is leaf:       ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(
                is_leaf.to_string(),
                Style::default().fg(Color::Rgb(220, 160, 255)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Keybindings",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("j/↓  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Move down", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("k/↑  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Move up", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("l/→  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Expand", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("h/←  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Collapse", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("Space", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" Toggle", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("p    ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "Go to parent",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("o    ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "First child",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("J/K  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "Next/prev sibling",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("g/G  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "First/last row",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
    ];
    frame.render_widget(Paragraph::new(info_lines), info_inner);
}
