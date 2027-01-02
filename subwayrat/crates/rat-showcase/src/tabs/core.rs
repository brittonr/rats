use rat_spreadsheet::{Spreadsheet, SpreadsheetStyle as SheetStyle};
use rat_table::DataTableStyle;
use rat_widgets::{Loader, ProgressBar, Slider};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::App;
use crate::app::SHEET_GRID_TARGET_ID;
use crate::interaction_surface;

use super::border_style;

pub(super) fn draw_widgets_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Min(6),
        ])
        .split(cols[0]);

    // Progress bar (auto-animated, not focusable)
    let pb_block = Block::default()
        .title(Span::styled(
            " Progress Bar ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let pb_inner = pb_block.inner(left[0]);
    frame.render_widget(pb_block, left[0]);
    let elapsed = (app.progress * 180.0) as u64;
    let progress = ratcore::validated_values::UnitInterval::try_new(app.progress)
        .expect("showcase animation keeps progress normalized");
    let pb = ProgressBar::new(progress)
        .with_time_labels(
            std::time::Duration::from_secs(elapsed),
            std::time::Duration::from_secs(180),
        )
        .with_percentage(true)
        .with_filled_style(Style::default().fg(Color::Rgb(100, 149, 237)))
        .with_empty_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    pb.render(frame, pb_inner);

    // Slider — focus 0
    let sl_block = Block::default()
        .title(Span::styled(
            " Slider (←/→) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    let sl_inner = sl_block.inner(left[1]);
    frame.render_widget(sl_block, left[1]);
    candidate.push_widget_region("widgets.slider", left[1]); // focus 0
    let sl = Slider::new(app.slider_val)
        .with_left_label("Vol")
        .with_right_label(format!("{:.0}%", app.slider_val * 100.0))
        .with_filled_style(Style::default().fg(Color::Rgb(144, 238, 144)))
        .with_thumb_style(Style::default().fg(Color::White));
    sl.render(frame, sl_inner);

    // Loader — focus 1
    let ld_block = Block::default()
        .title(Span::styled(
            " Loader (←/→ preset, ↑/↓ speed, r reverse) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    let ld_inner = ld_block.inner(left[2]);
    frame.render_widget(ld_block, left[2]);
    candidate.push_widget_region("widgets.loader", left[2]); // focus 1
    let loader_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(ld_inner);
    let loader_spinner = app.loader_spinner();
    Loader::new("Loading data...")
        .with_spinner(loader_spinner.clone())
        .render_themed(frame, loader_rows[0], &app.loader, &app.theme);
    Loader::new("Custom frames")
        .with_spinner(App::custom_loader_spinner())
        .render_themed(frame, loader_rows[1], &app.custom_loader, &app.theme);
    let loader_info = Line::from(vec![
        Span::styled(
            format!("preset: {}", loader_spinner.label()),
            Style::default().fg(Color::Rgb(160, 160, 160)),
        ),
        Span::styled(
            format!("  speed: {}ms", app.loader_interval.as_millis()),
            Style::default().fg(Color::Rgb(120, 120, 120)),
        ),
        Span::styled(
            if app.loader_reversed {
                "  reverse"
            } else {
                "  forward"
            },
            Style::default().fg(Color::Rgb(120, 120, 120)),
        ),
        Span::styled(
            "  custom: [===]",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ),
    ]);
    frame.render_widget(Paragraph::new(loader_info), loader_rows[2]);

    // Scrollable list — focus 2
    let list_block = Block::default()
        .title(Span::styled(
            " ScrollableList (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 2));
    candidate.push_widget_region("widgets.list", left[3]); // focus 2
    app.scrollable.render_ref(frame, left[3], Some(list_block));

    // Right column
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(6)])
        .split(cols[1]);

    let help_block = Block::default()
        .title(Span::styled(
            " Notifications ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let help_inner = help_block.inner(right[0]);
    frame.render_widget(help_block, right[0]);
    let help = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("n", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "  info notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("w", Style::default().fg(Color::Rgb(255, 193, 7))),
            Span::styled(
                "  warning notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("e", Style::default().fg(Color::Rgb(220, 53, 69))),
            Span::styled(
                "  error notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Notifications auto-dismiss after a few seconds.",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        )),
    ]);
    frame.render_widget(help, help_inner);

    // Grid select — focus 3
    let grid_block = Block::default()
        .title(Span::styled(
            " GridSelect (arrows) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 3));
    frame.render_widget(grid_block, right[1]);
    candidate.push_widget_region("widgets.grid", right[1]); // focus 3
    app.grid.render_themed(frame, right[1], &app.theme);
}

pub(super) fn draw_inputs_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Min(8),
        ])
        .split(area);

    // Text input — focus 0
    let input_block = Block::default()
        .title(Span::styled(
            " TextInput ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    candidate.push_widget_region("inputs.text", rows[0]); // focus 0
    app.text_input.render(frame, rows[0], Some(input_block));

    // Label
    let label = Paragraph::new(Line::from(vec![
        Span::styled(
            " Current value: ",
            Style::default().fg(Color::Rgb(140, 140, 140)),
        ),
        Span::styled(
            if app.text_input.value().is_empty() {
                "(empty)"
            } else {
                app.text_input.value()
            },
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    frame.render_widget(label, rows[1]);

    // SelectList — focus 1
    let select_block = Block::default()
        .title(Span::styled(
            " SelectList (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    frame.render_widget(select_block, rows[2]);
    candidate.push_widget_region("inputs.select", rows[2]); // focus 1
    app.select_list.render_themed(frame, rows[2], &app.theme);
}

pub(super) fn draw_table_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let block = Block::default()
        .title(Span::styled(
            " DataTable (↑/↓ navigate, ←/→ scroll columns) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let table_style = DataTableStyle {
        header_style: Style::default()
            .fg(Color::Rgb(100, 149, 237))
            .add_modifier(Modifier::BOLD),
        selected_style: Style::default()
            .bg(Color::Rgb(40, 50, 70))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        normal_style: Style::default().fg(Color::Rgb(180, 180, 180)),
        truncation_suffix: "…".into(),
        column_spacing: 2,
    };

    let info = app.data_table.info();
    let info_text = format!(
        " {} rows × {} cols | row {} ",
        info.row_count,
        info.column_count,
        app.data_table.selected_index().get() + 1,
    );

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1)])
        .split(area);

    candidate.push_widget_region("table.data", outer[0]); // focus 0
    app.data_table
        .render(frame, outer[0], Some(block), &table_style);

    let info_line = Paragraph::new(Line::from(Span::styled(
        info_text,
        Style::default().fg(Color::Rgb(100, 100, 100)),
    )));
    frame.render_widget(info_line, outer[1]);
}

pub(super) fn draw_sheet_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1)])
        .split(area);

    let sheet_style = SheetStyle {
        header_style: Style::default()
            .fg(Color::Rgb(100, 149, 237))
            .add_modifier(Modifier::BOLD),
        cursor_style: Style::default()
            .bg(Color::Rgb(40, 50, 70))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        selection_style: Style::default()
            .bg(Color::Rgb(30, 40, 60))
            .fg(Color::Rgb(200, 200, 200)),
        cell_style: Style::default().fg(Color::Rgb(180, 180, 180)),
        edit_style: Style::default()
            .fg(Color::Rgb(255, 255, 200))
            .bg(Color::Rgb(50, 50, 80)),
    };

    let widget = Spreadsheet::new().block(sheet_block()).style(sheet_style);
    candidate.push_widget_region(SHEET_GRID_TARGET_ID, outer[0]); // focus 0
    widget.render_ref(outer[0], frame.buffer_mut(), &app.sheet_state);

    // Info line
    let pos = app.sheet_state.cursor.position;
    let editing = if app.sheet_state.edit.editing {
        format!(" editing: {} ", app.sheet_state.edit.buffer)
    } else {
        String::new()
    };
    let info_text = format!(" Cell {pos} {editing}");
    let info_line = Paragraph::new(Line::from(Span::styled(
        info_text,
        Style::default().fg(Color::Rgb(100, 100, 100)),
    )));
    frame.render_widget(info_line, outer[1]);
}

/// The spreadsheet tab's frame, shared by drawing and by click hit testing.
pub(crate) fn sheet_block() -> Block<'static> {
    Block::default()
        .title(Span::styled(
            " Spreadsheet (name/formula/status chrome; arrows navigate, Enter edit, Esc cancel) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true))
}
