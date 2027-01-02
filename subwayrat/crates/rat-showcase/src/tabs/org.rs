use rat_agenda::{Agenda, AgendaStyle, ViewMode};
use rat_datepicker::{CalendarGrid, CalendarStyle, RepeaterInput, TimeInput};
use rat_outline::{Outline, OutlineStyle};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::App;
use crate::interaction_surface;

use super::border_style;

pub(super) fn draw_outline_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(area);

    let outline_block = Block::default()
        .title(Span::styled(
            " Outline Editor ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true));

    let outline_widget = Outline::new(OutlineStyle::default()).block(outline_block);
    candidate.push_widget_region("outline.tree", cols[0]);
    outline_widget.render_ref(cols[0], frame.buffer_mut(), &app.outline_state);

    // Help panel
    let help_block = Block::default()
        .title(Span::styled(
            " Keybindings ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let help_inner = help_block.inner(cols[1]);
    frame.render_widget(help_block, cols[1]);

    let help = vec![
        Line::from(vec![
            Span::styled("F5 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Cycle fold", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F6 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Cycle TODO", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F7 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Promote", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F8 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Demote", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F9 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Fold all", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F10", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Unfold all",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("F11", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Move subtree ↑",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("F12", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Move subtree ↓",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Headings",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("  {} headings detected", app.outline_state.headings.len()),
            Style::default().fg(Color::Rgb(140, 140, 140)),
        )),
        Line::from(Span::styled(
            format!("  {} total lines", app.outline_state.line_count()),
            Style::default().fg(Color::Rgb(140, 140, 140)),
        )),
    ];
    frame.render_widget(Paragraph::new(help), help_inner);
}

pub(super) fn draw_agenda_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(5)])
        .split(area);

    // View mode hint
    let mode_str = match app.agenda_state.view_mode() {
        ViewMode::Day => "Day",
        ViewMode::Week => "Week",
        ViewMode::Month => "Month",
    };
    let hint = Paragraph::new(Line::from(vec![
        Span::styled(" View: ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled(
            mode_str,
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  d", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/day  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("w", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/week  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("m", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/month  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("←→", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" day  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("[]", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" week  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("{}", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" month", Style::default().fg(Color::Rgb(100, 100, 100))),
    ]));
    frame.render_widget(hint, rows[0]);

    let block = Block::default()
        .title(Span::styled(
            " Agenda ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true));

    let widget = Agenda::new(AgendaStyle::default()).block(block);
    candidate.push_widget_region("agenda.view", rows[1]);
    widget.render_ref(rows[1], frame.buffer_mut(), &app.agenda_state);
}

pub(super) fn draw_datepicker_tab(
    frame: &mut Frame,
    area: Rect,
    app: &mut App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(36), Constraint::Min(28)])
        .split(area);

    // Calendar
    let cal_block = Block::default()
        .title(Span::styled(
            " Calendar (arrows, [/] month) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));

    let cal_widget = CalendarGrid::new(CalendarStyle::default()).block(cal_block);
    candidate.push_widget_region("datepicker.calendar", cols[0]); // focus 0
    cal_widget.render_ref(cols[0], frame.buffer_mut(), &app.calendar_state);

    // Time + info
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(4),
        ])
        .split(cols[1]);

    let time_block = Block::default()
        .title(Span::styled(
            " Time (↑↓ digits) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));

    let time_widget = TimeInput::new().block(time_block);
    candidate.push_widget_region("datepicker.time", right[0]); // focus 1
    time_widget.render_ref(right[0], frame.buffer_mut(), &app.time_state);

    let repeater_block = Block::default()
        .title(Span::styled(
            " Repeater ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    frame.render_stateful_widget(
        RepeaterInput::new().block(repeater_block),
        right[1],
        &mut app.repeater_state,
    );

    // Info
    let info_block = Block::default()
        .title(Span::styled(
            " Selection ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let info_inner = info_block.inner(right[2]);
    frame.render_widget(info_block, right[2]);

    let sel = &app.calendar_state.selected;
    let info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Date: ", Style::default().fg(Color::Rgb(140, 140, 140))),
            Span::styled(
                format!("{:04}-{:02}-{:02}", sel.year(), sel.month(), sel.day()),
                Style::default().fg(Color::Rgb(100, 149, 237)),
            ),
        ]),
        Line::from(vec![
            Span::styled("Time: ", Style::default().fg(Color::Rgb(140, 140, 140))),
            Span::styled(
                app.time_state.to_string(),
                Style::default().fg(Color::Rgb(144, 238, 144)),
            ),
        ]),
    ]);
    frame.render_widget(info, info_inner);
}
