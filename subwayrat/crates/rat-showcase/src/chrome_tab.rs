use rat_chrome::{
    BreadcrumbModel, BreadcrumbStyle, ContextMenuAnchor, ContextMenuModel, DialogModel, DialogSize,
    DialogStyle, DividerPos, DropdownStyle, MenuBarModel, MenuBarStyle, MenuItem, OverlayAnchor,
    OverlayModel, OverlaySize, OverlayStyle, SplitOrientation, SplitPaneModel, SplitPaneStyle,
    StatusBar, TitleAlignment, TitleBarModel, TitleBarStyle, ToolbarItem, ToolbarModel,
    ToolbarStyle, Tooltip, TooltipAnchor, TooltipBorder, TooltipStyle, dropdown_area_below,
    overlay_frame, render_breadcrumb, render_context_menu_with_min_width, render_dialog_frame,
    render_dropdown, render_menu_bar, render_split_pane, render_status_bar, render_title_bar,
    render_toolbar, render_tooltip,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::App;

const CHROME_HEADER_HEIGHT: u16 = 3;
const CHROME_TOP_ROW_HEIGHT: u16 = 10;
const CHROME_MIDDLE_ROW_HEIGHT: u16 = 9;
const CHROME_MIN_BOTTOM_ROW_HEIGHT: u16 = 8;
const CHROME_LEFT_COLUMN_PERCENT: u16 = 52;
const CHROME_RIGHT_COLUMN_PERCENT: u16 = 48;
const CHROME_MENU_BAR_HEIGHT: u16 = 1;
const CHROME_TITLE_BAR_HEIGHT: u16 = 1;
const CHROME_TOOLBAR_ROW_HEIGHT: u16 = 1;
const CHROME_STATUS_ROW_HEIGHT: u16 = 1;
const CHROME_BREADCRUMB_ROW_HEIGHT: u16 = 1;
const CHROME_MENU_DROPDOWN_MIN_WIDTH: u16 = 16;
const CHROME_CONTEXT_MIN_WIDTH: u16 = 18;
const CHROME_CONTEXT_ANCHOR_X_OFFSET: u16 = 2;
const CHROME_CONTEXT_ANCHOR_Y_OFFSET: u16 = 2;
const CHROME_TOOLTIP_ANCHOR_X_OFFSET: u16 = 4;
const CHROME_TOOLTIP_ANCHOR_Y_OFFSET: u16 = 3;
const CHROME_TOOLTIP_MAX_WIDTH: u16 = 24;
const CHROME_DIALOG_WIDTH_PERCENT: u16 = 84;
const CHROME_DIALOG_HEIGHT_PERCENT: u16 = 76;
const CHROME_SPLIT_RATIO: f64 = 0.42;
const CHROME_SPLIT_MIN_PANE: u16 = 8;
const CHROME_SPLIT_OVERLAY_WIDTH_PERCENT: u16 = 78;
const CHROME_SPLIT_OVERLAY_HEIGHT: u16 = 5;
const CHROME_TITLE_FOCUSED_INDICATOR_INDEX: usize = 2;
const CHROME_BREADCRUMB_ACTIVE_INDEX: usize = 2;
const CHROME_TOOLBAR_TOGGLE_INDEX: usize = 1;
const CHROME_TOOLBAR_FOCUS_INDEX: usize = 3;
const CHROME_DIALOG_PRIMARY_BUTTON_INDEX: usize = 1;

pub(crate) const CHROME_ACCENT: Color = Color::Rgb(180, 220, 255);
pub(crate) const CHROME_PRIMARY: Color = Color::Rgb(100, 149, 237);
pub(crate) const CHROME_SUCCESS: Color = Color::Rgb(144, 238, 144);
pub(crate) const CHROME_WARNING: Color = Color::Rgb(255, 193, 7);
pub(crate) const CHROME_ERROR: Color = Color::Rgb(220, 53, 69);
pub(crate) const CHROME_TEXT: Color = Color::Rgb(220, 220, 220);
pub(crate) const CHROME_MUTED: Color = Color::Rgb(140, 140, 140);
pub(crate) const CHROME_DISABLED: Color = Color::Rgb(80, 80, 80);
pub(crate) const CHROME_BORDER: Color = Color::Rgb(60, 60, 60);
pub(crate) const CHROME_PANEL_BG: Color = Color::Rgb(18, 22, 30);
pub(crate) const CHROME_FILL_BG: Color = Color::Rgb(28, 32, 44);
pub(crate) const CHROME_DIM_BG: Color = Color::Rgb(14, 17, 24);

pub(crate) fn draw_chrome_tab(frame: &mut Frame, area: Rect, _app: &App) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_HEADER_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(area);

    draw_chrome_header(frame, rows[0]);

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(CHROME_LEFT_COLUMN_PERCENT),
            Constraint::Percentage(CHROME_RIGHT_COLUMN_PERCENT),
        ])
        .split(rows[1]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOP_ROW_HEIGHT),
            Constraint::Length(CHROME_MIDDLE_ROW_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(columns[0]);
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOP_ROW_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(columns[1]);

    draw_chrome_menus_panel(frame, left[0]);
    draw_chrome_controls_panel(frame, left[1]);
    draw_chrome_split_overlay_panel(frame, left[2]);
    draw_chrome_context_tooltip_panel(frame, right[0]);
    draw_chrome_dialog_panel(frame, right[1]);
}

fn draw_chrome_header(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" rat-chrome structural primitives ", CHROME_ACCENT);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = vec![
        Line::from(vec![
            Span::styled("OS-style chrome: ", Style::default().fg(CHROME_TEXT)),
            Span::styled(
                "title/menu/context/toolbar/status/breadcrumb/tooltip/split/dialog",
                Style::default().fg(CHROME_ACCENT),
            ),
        ]),
        Line::from(vec![Span::styled(
            "Models stay pure; renderers return layout rects for app-owned content.",
            Style::default().fg(CHROME_MUTED),
        )]),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn draw_chrome_menus_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Title bar + menu system ", CHROME_ACCENT);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TITLE_BAR_HEIGHT),
            Constraint::Length(CHROME_MENU_BAR_HEIGHT),
            Constraint::Min(CHROME_MENU_BAR_HEIGHT),
        ])
        .split(inner);

    let title_model = TitleBarModel::new("rat-chrome workspace")
        .with_alignment(TitleAlignment::Center)
        .with_indicators(["−", "□", "×"])
        .with_focused_indicator(CHROME_TITLE_FOCUSED_INDICATOR_INDEX);
    render_title_bar(
        frame,
        rows[0],
        &title_model,
        &TitleBarStyle::default()
            .with_background(Style::default().bg(CHROME_DIM_BG))
            .with_focused_indicator(
                Style::default()
                    .fg(CHROME_ERROR)
                    .add_modifier(Modifier::BOLD),
            ),
    );

    let mut menu_model = chrome_menu_model();
    menu_model.open();
    menu_model.move_down();
    let menu_layout = render_menu_bar(frame, rows[1], &menu_model, &chrome_menu_bar_style());

    let helper = Paragraph::new(vec![
        Line::from(Span::styled(
            "Dropdown width is content-driven; disabled/separator rows are skipped by navigation.",
            Style::default().fg(CHROME_MUTED),
        )),
        Line::from(Span::styled(
            "Submenus share MenuItem/MenuNav with context menus.",
            Style::default().fg(CHROME_MUTED),
        )),
    ])
    .wrap(Wrap { trim: true });
    frame.render_widget(helper, rows[2]);

    if let Some(anchor) = menu_layout.labels.first() {
        let dropdown_area = dropdown_area_below(
            inner,
            anchor.rect,
            menu_model.active_items(),
            CHROME_MENU_DROPDOWN_MIN_WIDTH,
        );
        render_dropdown(
            frame,
            dropdown_area,
            menu_model.active_items(),
            &menu_model.nav,
            &chrome_dropdown_style(),
        );
    }
}

fn draw_chrome_controls_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Toolbar + status + breadcrumb ", CHROME_SUCCESS);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOOLBAR_ROW_HEIGHT),
            Constraint::Length(CHROME_STATUS_ROW_HEIGHT),
            Constraint::Length(CHROME_BREADCRUMB_ROW_HEIGHT),
            Constraint::Min(CHROME_TOOLBAR_ROW_HEIGHT),
        ])
        .split(inner);

    let mut toolbar = chrome_toolbar_model();
    render_toolbar(frame, rows[0], &mut toolbar, &chrome_toolbar_style());

    let status = StatusBar::new()
        .with_left(vec![Span::styled(
            " main ",
            Style::default().fg(CHROME_SUCCESS),
        )])
        .with_center(vec![Span::styled(
            "rat-chrome ready",
            Style::default().fg(CHROME_ACCENT),
        )])
        .with_right(vec![Span::styled(
            "0 errors ",
            Style::default().fg(CHROME_WARNING),
        )])
        .with_background(Style::default().bg(CHROME_DIM_BG));
    render_status_bar(frame, rows[1], &status);

    let breadcrumb =
        BreadcrumbModel::new(["workspace", "subwayrat", "rat-chrome", "src", "lib.rs"])
            .with_active(CHROME_BREADCRUMB_ACTIVE_INDEX);
    render_breadcrumb(frame, rows[2], &breadcrumb, &chrome_breadcrumb_style());

    let helper = Paragraph::new(vec![Line::from(Span::styled(
        "Toolbar overflow scrolls to focused items; breadcrumbs truncate from the left.",
        Style::default().fg(CHROME_MUTED),
    ))])
    .wrap(Wrap { trim: true });
    frame.render_widget(helper, rows[3]);
}

fn draw_chrome_split_overlay_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Split pane + overlay frame ", CHROME_PRIMARY);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let split = SplitPaneModel::new(DividerPos::Ratio(CHROME_SPLIT_RATIO))
        .with_orientation(SplitOrientation::Horizontal)
        .with_min_sizes(CHROME_SPLIT_MIN_PANE, CHROME_SPLIT_MIN_PANE);
    let regions = render_split_pane(
        frame,
        inner,
        &split,
        &SplitPaneStyle::default_for_orientation(SplitOrientation::Horizontal)
            .with_divider(Style::default().fg(CHROME_PRIMARY)),
    );

    render_split_child(frame, regions.first, "first child", CHROME_SUCCESS);
    render_split_child(frame, regions.second, "second child", CHROME_WARNING);

    let overlay_model = OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Percent(CHROME_SPLIT_OVERLAY_WIDTH_PERCENT))
        .with_height(OverlaySize::Fixed(CHROME_SPLIT_OVERLAY_HEIGHT))
        .with_title(" Overlay ")
        .with_clear(true)
        .with_backdrop(true);
    let overlay_layout = overlay_frame(
        frame,
        regions.first,
        &overlay_model,
        &chrome_overlay_style(),
    );
    frame.render_widget(
        Paragraph::new("returned inner rect")
            .style(Style::default().fg(CHROME_TEXT))
            .wrap(Wrap { trim: true }),
        overlay_layout.inner,
    );
}

fn draw_chrome_context_tooltip_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Context menu + tooltip ", CHROME_WARNING);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                "Context menu repositions inside the viewport.",
                Style::default().fg(CHROME_MUTED),
            )),
            Line::from(Span::styled(
                "Tooltip wraps and flips vertically near the bottom edge.",
                Style::default().fg(CHROME_MUTED),
            )),
        ])
        .wrap(Wrap { trim: true }),
        inner,
    );

    let anchor = ContextMenuAnchor::new(
        inner.x.saturating_add(CHROME_CONTEXT_ANCHOR_X_OFFSET),
        inner.y.saturating_add(CHROME_CONTEXT_ANCHOR_Y_OFFSET),
    );
    let mut context = ContextMenuModel::new(chrome_context_items());
    context.show(anchor);
    context.move_down();
    render_context_menu_with_min_width(
        frame,
        inner,
        &context,
        &chrome_dropdown_style(),
        CHROME_CONTEXT_MIN_WIDTH,
    );

    let tooltip = Tooltip::new("Wrapped tooltip text from rat-chrome")
        .with_anchor(TooltipAnchor::new(
            inner.x.saturating_add(CHROME_TOOLTIP_ANCHOR_X_OFFSET),
            inner.y.saturating_add(CHROME_TOOLTIP_ANCHOR_Y_OFFSET),
        ))
        .with_max_width(CHROME_TOOLTIP_MAX_WIDTH)
        .with_border(TooltipBorder::Plain);
    render_tooltip(frame, inner, &tooltip, &chrome_tooltip_style());
}

fn draw_chrome_dialog_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Dialog frame ", CHROME_ERROR);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    frame.render_widget(
        Paragraph::new("The dialog dims its local viewport and returns a content rect.")
            .style(Style::default().fg(CHROME_MUTED))
            .wrap(Wrap { trim: true }),
        inner,
    );

    let dialog = DialogModel::new("Publish changes", ["Cancel", "Push"])
        .with_size(DialogSize::Percent {
            width: CHROME_DIALOG_WIDTH_PERCENT,
            height: CHROME_DIALOG_HEIGHT_PERCENT,
        })
        .with_focused_button(CHROME_DIALOG_PRIMARY_BUTTON_INDEX)
        .with_dim(true);
    let layout = render_dialog_frame(frame, inner, &dialog, &chrome_dialog_style());
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                "8 commits ready",
                Style::default().fg(CHROME_TEXT),
            )),
            Line::from(Span::styled(
                "origin/main",
                Style::default().fg(CHROME_ACCENT),
            )),
        ])
        .wrap(Wrap { trim: true }),
        layout.content,
    );
}

fn chrome_block(title: &'static str, color: Color) -> Block<'static> {
    Block::default()
        .title(Span::styled(
            title,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CHROME_BORDER))
}

fn chrome_menu_model() -> MenuBarModel {
    MenuBarModel::from_menus([
        (
            "File",
            vec![
                MenuItem::action_with_accel("Open", "Ctrl+O"),
                MenuItem::separator(),
                MenuItem::action_with_accel("Save", "Ctrl+S"),
                MenuItem::disabled_action("Publish"),
                MenuItem::submenu("Recent", vec![MenuItem::action("rats")]),
            ],
        ),
        ("Edit", vec![MenuItem::action("Undo")]),
        ("View", vec![MenuItem::action("Toggle Sidebar")]),
    ])
}

fn chrome_context_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action("Open"),
        MenuItem::action("Rename"),
        MenuItem::separator(),
        MenuItem::submenu("More", vec![MenuItem::action("Reveal in tree")]),
    ]
}

fn chrome_toolbar_model() -> ToolbarModel {
    let mut toolbar = ToolbarModel::new(vec![
        ToolbarItem::icon_button("⟳", "Refresh"),
        ToolbarItem::icon_toggle("★", "Pin"),
        ToolbarItem::separator(),
        ToolbarItem::button("Build"),
        ToolbarItem::button("Run"),
    ]);
    toolbar.set_toggled(CHROME_TOOLBAR_TOGGLE_INDEX, true);
    toolbar.set_focus(CHROME_TOOLBAR_FOCUS_INDEX);
    toolbar
}

fn chrome_menu_bar_style() -> MenuBarStyle {
    MenuBarStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_label(Style::default().fg(CHROME_MUTED))
        .with_active_label(
            Style::default()
                .fg(CHROME_TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .with_open_label(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
}

fn chrome_dropdown_style() -> DropdownStyle {
    DropdownStyle::default()
        .with_background(Style::default().bg(CHROME_PANEL_BG))
        .with_border(Style::default().fg(CHROME_ACCENT))
        .with_selected_item(Style::default().fg(CHROME_DIM_BG).bg(CHROME_ACCENT))
        .with_disabled_item(Style::default().fg(CHROME_DISABLED))
        .with_separator(Style::default().fg(CHROME_BORDER))
}

fn chrome_toolbar_style() -> ToolbarStyle {
    ToolbarStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_item(Style::default().fg(CHROME_TEXT))
        .with_focused_item(
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        )
        .with_toggled_item(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_separator(Style::default().fg(CHROME_BORDER))
        .with_overflow(Style::default().fg(CHROME_WARNING))
}

fn chrome_breadcrumb_style() -> BreadcrumbStyle {
    BreadcrumbStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_segment(Style::default().fg(CHROME_MUTED))
        .with_active_segment(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_separator(Style::default().fg(CHROME_BORDER))
        .with_ellipsis(Style::default().fg(CHROME_DISABLED))
}

fn chrome_overlay_style() -> OverlayStyle {
    OverlayStyle::default()
        .with_border(Style::default().fg(CHROME_ACCENT))
        .with_title(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_backdrop(Style::default().bg(CHROME_DIM_BG))
        .with_fill(Style::default().fg(CHROME_TEXT).bg(CHROME_FILL_BG))
}

fn chrome_tooltip_style() -> TooltipStyle {
    TooltipStyle::default()
        .with_background(Style::default().bg(CHROME_FILL_BG))
        .with_text(Style::default().fg(CHROME_TEXT))
        .with_border(Style::default().fg(CHROME_WARNING))
}

fn chrome_dialog_style() -> DialogStyle {
    DialogStyle::default()
        .with_background(Style::default().bg(CHROME_PANEL_BG))
        .with_border(Style::default().fg(CHROME_ERROR))
        .with_title(
            Style::default()
                .fg(CHROME_ERROR)
                .add_modifier(Modifier::BOLD),
        )
        .with_focused_button(
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        )
        .with_dim(Style::default().bg(CHROME_DIM_BG))
}

fn render_split_child(frame: &mut Frame, area: Rect, label: &'static str, color: Color) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(Span::styled(
            format!(" {label} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new("child Rect returned by split pane")
            .style(Style::default().fg(CHROME_MUTED)),
        inner,
    );
}
