mod core;
mod documents;
mod org;
pub(crate) mod overview;

#[cfg(feature = "typst")]
use std::io;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::App;
use crate::chrome_tab::draw_chrome_tab;
use crate::interaction_surface;
use crate::tab_shell;
use crate::terminal_ide::draw_terminal_ide_tab;
use crate::tiler::draw_tiler_tab;

pub(crate) use core::sheet_block;
pub(crate) use documents::tree_pane_height;

pub(crate) fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(Color::Rgb(100, 149, 237))
    } else {
        Style::default().fg(Color::Rgb(60, 60, 60))
    }
}

pub(crate) fn draw(frame: &mut Frame, app: &mut App) -> interaction_surface::SurfaceCandidate {
    // The model owns the viewport; the frame only bounds what can be written.
    // Clipping keeps a frame that lags behind the last resize from panicking.
    let size = frame
        .area()
        .intersection(Rect::new(0, 0, app.viewport.columns, app.viewport.rows));
    frame.render_widget(Clear, size);

    // One draw pass builds one candidate surface and returns it. The runtime
    // commits it only after this draw returns success, so a failed draw leaves
    // the previous surface routable.
    let mut candidate =
        interaction_surface::SurfaceCandidate::new(interaction_surface::ViewportFacts {
            width: app.viewport.columns,
            height: app.viewport.rows,
        });

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title
            Constraint::Length(1), // tab bar
            Constraint::Min(10),   // content
            Constraint::Length(1), // status bar
        ])
        .split(size);

    // Title bar
    let title = Line::from(vec![
        Span::styled(
            " 🐀 subwayrat ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "widget showcase",
            Style::default().fg(Color::Rgb(140, 140, 140)),
        ),
    ]);
    frame.render_widget(Paragraph::new(title), outer[0]);

    // Tab bar — retained as a hit region above widget regions
    candidate.push_tab_bar_region(outer[1]);
    app.tab_bar.render(frame, outer[1], None);

    // Content area
    let content_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let content_area = content_block.inner(outer[2]);
    frame.render_widget(content_block, outer[2]);

    // Widget regions for the active tab populate the candidate during the
    // same single draw pass.

    match app.tab_bar.active_index() {
        0 => core::draw_widgets_tab(frame, content_area, app, &mut candidate),
        1 => core::draw_inputs_tab(frame, content_area, app, &mut candidate),
        2 => core::draw_table_tab(frame, content_area, app, &mut candidate),
        3 => core::draw_sheet_tab(frame, content_area, app, &mut candidate),
        4 => documents::draw_markdown_tab(frame, content_area, app),
        5 => documents::draw_editor_tab(frame, content_area, app),
        6 => documents::draw_dialogs_tab(frame, content_area, app),
        7 => documents::draw_tree_tab(frame, content_area, app, &mut candidate),
        8 => draw_tiler_tab(frame, content_area, app, &mut candidate),
        9 => org::draw_outline_tab(frame, content_area, app, &mut candidate),
        10 => org::draw_agenda_tab(frame, content_area, app, &mut candidate),
        11 => org::draw_datepicker_tab(frame, content_area, app, &mut candidate),
        12 => overview::draw_misc_tab(frame, content_area, app),
        tab_shell::EXTRAS_TAB_INDEX => app.extras.draw_data(frame, content_area, &app.theme),
        #[cfg(feature = "typst")]
        tab_shell::TYPST_TAB_INDEX => draw_typst_tab(frame, content_area, app),
        tab_shell::OVERLAYS_TAB_INDEX => app.extras.draw_overlays(frame, content_area, &app.theme),
        tab_shell::PARITY_TAB_INDEX => overview::draw_parity_tab(frame, content_area),
        tab_shell::TERMINAL_IDE_TAB_INDEX => {
            draw_terminal_ide_tab(frame, content_area, &app.terminal_ide_state)
        }
        tab_shell::CHROME_TAB_INDEX => draw_chrome_tab(frame, content_area, app),
        _ => {}
    }

    // The focused widget index becomes the surface focus projection.
    candidate.set_focus_index(app.focus);

    // Status bar
    let mut status = Line::from(vec![
        Span::styled(" Ctrl+←/→", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" tabs  ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled("Tab", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" focus  ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled("Ctrl+q", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" quit  ", Style::default().fg(Color::Rgb(140, 140, 140))),
    ]);
    let last_key_text = format!("last key: {} ", app.last_key);
    status.spans.push(Span::styled(
        last_key_text,
        Style::default().fg(Color::Rgb(80, 80, 80)),
    ));
    frame.render_widget(Paragraph::new(status), outer[3]);

    // Notifications overlay
    for notif in &app.notifications {
        notif.render_themed(frame, size, &app.theme);
    }

    candidate
}

#[cfg(feature = "typst")]
fn draw_typst_tab(frame: &mut Frame, area: Rect, app: &mut App) {
    let image_area = app.typst.paint(area, frame.buffer_mut());
    app.typst.record_image_area(image_area);
}

/// Writes one pending Typst page after a completed draw.
///
/// The update path compiles and prepares; this only moves the cursor to the
/// rectangle the last draw reserved and writes already-prepared bytes. Kitty
/// reuses one caller-owned key, so a page change deletes and replaces its
/// placement. Live replacement, leftover images, and Typst replies reaching
/// stdin remain #36/#48 oracle evidence; this shell does not claim them.
#[cfg(feature = "typst")]
pub(crate) fn emit_typst_preview(app: &mut App, writer: &mut impl io::Write) -> io::Result<()> {
    if app.tab_bar.active_index() != tab_shell::TYPST_TAB_INDEX {
        return Ok(());
    }
    if !app.typst.has_pending_emit() {
        return Ok(());
    }
    if app.typst.write_pending(writer)? {
        writer.flush()?;
    }
    Ok(())
}
