use rat_chrome::{StatusBar, render_status_bar};
use rat_markdown::{MarkdownStyle, PlainHighlighter, render_markdown};
use rat_tree::{SimpleTree, Tree as RatTree, TreeState as RatTreeState, TreeStyle as RatTreeStyle};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratcore::terminal_ide_kit::{IdeAdapterSet, IdeRect};

use crate::chrome_tab::{
    CHROME_ACCENT, CHROME_BORDER, CHROME_DIM_BG, CHROME_DISABLED, CHROME_ERROR, CHROME_MUTED,
    CHROME_PRIMARY, CHROME_SUCCESS, CHROME_TEXT, CHROME_WARNING,
};

use super::fixtures::{build_terminal_ide_showcase_model, terminal_ide_showcase_config};
use super::model::{
    TERMINAL_IDE_PROJECT_DOCS_ID, TERMINAL_IDE_PROJECT_ROOT_ID, TERMINAL_IDE_PROJECT_SRC_ID,
    TerminalIdeDiffKind, TerminalIdeDiffLine, TerminalIdePanel, TerminalIdeProjectId,
    TerminalIdeShowcaseModel, TerminalIdeShowcaseState, terminal_ide_project_label,
};

const TERMINAL_IDE_MAIN_EDITOR_PERCENT: u16 = 58;
const TERMINAL_IDE_MAIN_DIFF_PERCENT: u16 = 42;
const TERMINAL_IDE_PREVIEW_PERCENT: u16 = 62;
const TERMINAL_IDE_DIAGNOSTICS_PERCENT: u16 = 38;

pub(crate) fn draw_terminal_ide_tab(
    frame: &mut Frame,
    area: Rect,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let config = terminal_ide_showcase_config(area.width, area.height);
    let model = build_terminal_ide_showcase_model(config, IdeAdapterSet::all_available());

    draw_terminal_ide_project(
        frame,
        terminal_ide_rect(area, model.shell.regions.navigation),
        &model,
        state,
    );
    draw_terminal_ide_main(
        frame,
        terminal_ide_rect(area, model.shell.regions.main),
        &model,
        state,
    );
    draw_terminal_ide_auxiliary(
        frame,
        terminal_ide_rect(area, model.shell.regions.auxiliary),
        &model,
        state,
    );
    draw_terminal_ide_command(
        frame,
        terminal_ide_rect(area, model.shell.regions.command),
        &model,
        state,
    );
    draw_terminal_ide_status(
        frame,
        terminal_ide_rect(area, model.shell.regions.status),
        &model,
        state,
    );
}

fn draw_terminal_ide_project(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let tree = SimpleTree::new(model.project_entries.clone());
    let mut tree_state = terminal_ide_tree_state(&tree, state.selected_project);
    let block = Block::default()
        .title(Span::styled(
            " Project ",
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Project,
            CHROME_ACCENT,
        ));
    let widget = RatTree::new(&tree)
        .style(RatTreeStyle::default())
        .block(block);
    frame.render_stateful_widget(widget, area, &mut tree_state);
}

fn draw_terminal_ide_main(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(TERMINAL_IDE_MAIN_EDITOR_PERCENT),
            Constraint::Percentage(TERMINAL_IDE_MAIN_DIFF_PERCENT),
        ])
        .split(area);

    draw_terminal_ide_editor(frame, rows[0], model, state);
    draw_terminal_ide_diff(frame, rows[1], model, state);
}

fn draw_terminal_ide_editor(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            format!(
                " Editor · {} ",
                terminal_ide_project_label(model, state.selected_project),
            ),
            Style::default()
                .fg(CHROME_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Editor,
            CHROME_PRIMARY,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .editor_lines
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::default().fg(CHROME_TEXT))))
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_diff(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Diff ",
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Editor,
            CHROME_WARNING,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .diff_lines
        .iter()
        .map(terminal_ide_diff_line)
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_auxiliary(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(TERMINAL_IDE_PREVIEW_PERCENT),
            Constraint::Percentage(TERMINAL_IDE_DIAGNOSTICS_PERCENT),
        ])
        .split(area);

    draw_terminal_ide_preview(frame, rows[0], model, state);
    draw_terminal_ide_diagnostics(frame, rows[1], model, state);
}

fn draw_terminal_ide_preview(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Markdown Preview ",
            Style::default()
                .fg(CHROME_SUCCESS)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Preview,
            CHROME_SUCCESS,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if !state.preview_visible {
        let hidden = Paragraph::new(Line::from(Span::styled(
            "Preview hidden — press Ctrl+m to show it.",
            Style::default().fg(CHROME_MUTED),
        )));
        frame.render_widget(hidden, inner);
        return;
    }

    let style = MarkdownStyle::from_base(Style::default().fg(CHROME_TEXT));
    let lines = render_markdown(&model.preview_markdown, &style, &PlainHighlighter);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_diagnostics(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Diagnostics + Tasks ",
            Style::default()
                .fg(CHROME_ERROR)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Diagnostics,
            CHROME_ERROR,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = vec![Line::from(vec![
        Span::styled("status: ", Style::default().fg(CHROME_PRIMARY)),
        Span::styled(state.task_status.clone(), Style::default().fg(CHROME_TEXT)),
    ])];

    lines.extend(model.shell.issues.iter().map(|issue| {
        Line::from(vec![
            Span::styled("! ", Style::default().fg(CHROME_ERROR)),
            Span::styled(issue.subject.clone(), Style::default().fg(CHROME_ACCENT)),
            Span::styled(": ", Style::default().fg(CHROME_MUTED)),
            Span::styled(issue.message.clone(), Style::default().fg(CHROME_TEXT)),
        ])
    }));

    if model.shell.issues.is_empty() {
        lines.push(Line::from(Span::styled(
            "✓ adapters available; no shell diagnostics",
            Style::default().fg(CHROME_SUCCESS),
        )));
    }

    lines.extend(model.task_output.iter().map(|task| {
        Line::from(vec![
            Span::styled("$ ", Style::default().fg(CHROME_PRIMARY)),
            Span::styled(task.clone(), Style::default().fg(CHROME_TEXT)),
        ])
    }));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_command(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Shared Commands ",
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Commands,
            CHROME_ACCENT,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .shell
        .commands
        .palette
        .iter()
        .enumerate()
        .map(|(index, item)| terminal_ide_command_line(index, item, state.selected_command))
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_terminal_ide_status(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let issue_count = model.shell.issues.len();
    let palette_count = model.shell.commands.palette.len();
    let status = StatusBar::new()
        .with_left(vec![
            Span::styled(" Terminal IDE ", Style::default().fg(CHROME_ACCENT)),
            Span::styled(model.status_label(), Style::default().fg(CHROME_SUCCESS)),
            Span::styled(
                format!(" · {} ", state.focus.label()),
                Style::default().fg(CHROME_PRIMARY),
            ),
        ])
        .with_center(vec![Span::styled(
            format!(
                "{} · {} actions · {issue_count} diagnostics",
                terminal_ide_project_label(model, state.selected_project),
                palette_count,
            ),
            Style::default().fg(CHROME_MUTED),
        )])
        .with_right(vec![Span::styled(
            state.task_status.clone(),
            Style::default().fg(CHROME_TEXT),
        )])
        .with_background(Style::default().bg(CHROME_DIM_BG));
    render_status_bar(frame, area, &status);
}

fn terminal_ide_tree_state(
    tree: &SimpleTree,
    selected_project: TerminalIdeProjectId,
) -> RatTreeState {
    let mut state = RatTreeState::new(tree);
    state.expanded.extend([
        TERMINAL_IDE_PROJECT_ROOT_ID,
        TERMINAL_IDE_PROJECT_SRC_ID,
        TERMINAL_IDE_PROJECT_DOCS_ID,
    ]);
    state.recompute(tree);
    if let Some(position) = state
        .visible_rows
        .iter()
        .position(|row| row.node_id == selected_project)
    {
        state.cursor = position;
    }
    state
}

fn terminal_ide_panel_border(active: bool, color: Color) -> Style {
    if active {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(CHROME_BORDER)
    }
}

fn terminal_ide_command_line(
    index: usize,
    item: &ratcore::action_registry::CommandPaletteItemProjection,
    selected_command: usize,
) -> Line<'static> {
    let labels = item
        .bindings
        .iter()
        .filter(|binding| binding.state == ratcore::action_registry::BindingInspectionState::Winner)
        .map(|binding| binding.sequence_label.as_str())
        .collect::<Vec<_>>();
    let shortcut = if labels.is_empty() {
        "—".to_string()
    } else {
        labels.join(", ")
    };
    let state = if item.enabled { "enabled" } else { "disabled" };
    let selected = index == selected_command;
    let marker = if selected { "▸ " } else { "  " };
    let label_style = if selected {
        Style::default()
            .fg(CHROME_ACCENT)
            .add_modifier(Modifier::BOLD)
    } else if item.enabled {
        Style::default().fg(CHROME_TEXT)
    } else {
        Style::default().fg(CHROME_DISABLED)
    };
    Line::from(vec![
        Span::styled(marker, Style::default().fg(CHROME_PRIMARY)),
        Span::styled(
            format!("{shortcut:<10}"),
            Style::default().fg(CHROME_PRIMARY),
        ),
        Span::styled(format!("{:<18}", item.label), label_style),
        Span::styled(
            format!("{} · {state}", item.category),
            Style::default().fg(CHROME_MUTED),
        ),
    ])
}

fn terminal_ide_diff_line(line: &TerminalIdeDiffLine) -> Line<'static> {
    let style = match line.kind {
        TerminalIdeDiffKind::Header => Style::default().fg(CHROME_ACCENT),
        TerminalIdeDiffKind::Context => Style::default().fg(CHROME_MUTED),
        TerminalIdeDiffKind::Added => Style::default().fg(CHROME_SUCCESS),
        TerminalIdeDiffKind::Removed => Style::default().fg(CHROME_ERROR),
    };
    Line::from(Span::styled(line.text.clone(), style))
}

fn terminal_ide_rect(origin: Rect, rect: IdeRect) -> Rect {
    Rect::new(
        origin.x.saturating_add(rect.x),
        origin.y.saturating_add(rect.y),
        rect.width,
        rect.height,
    )
}
