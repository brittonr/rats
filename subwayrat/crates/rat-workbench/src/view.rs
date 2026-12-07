//! Ratatui rendering of the shared Workbench projection.
//!
//! The renderer paints only the values in [`WorkbenchView`]. It performs no
//! filtering, ordering, cursor repair, or model writes.

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{
    Block, Borders, Cell, Clear, List, ListItem, Paragraph, Row, Table, Wrap,
};
use rats_workbench::projection::WorkbenchView;

/// Returns the record identities painted by the terminal table.
#[must_use]
pub fn painted_record_ids(view: &WorkbenchView) -> Vec<String> {
    view.table
        .rows
        .iter()
        .map(|row| row.id.to_string())
        .collect()
}

/// Paints one frame from the immutable projection.
pub fn draw(frame: &mut Frame<'_>, view: &WorkbenchView) {
    let background = color(view, "background", Color::Reset);
    let text = color(view, "text", Color::White);
    let surface = color(view, "surface", Color::Black);
    frame.render_widget(Block::new().style(Style::default().bg(background).fg(text)), frame.area());

    if view.dock.panels.is_empty() {
        frame.render_widget(
            Paragraph::new("Workbench viewport is zero; resize the terminal.")
                .block(Block::new().borders(Borders::ALL).title(" Rats Workbench ")),
            frame.area(),
        );
        return;
    }

    for panel in &view.dock.panels {
        let area = panel_rect(panel.frame, frame.area());
        if area.width < 2 || area.height < 2 {
            continue;
        }
        let block = Block::new()
            .borders(Borders::ALL)
            .title(panel.title.clone())
            .border_style(if panel.active {
                Style::default().fg(color(view, "primary", Color::Cyan))
            } else {
                Style::default().fg(color(view, "text-muted", Color::Gray))
            })
            .style(Style::default().bg(surface));
        match panel.id.as_str() {
            "navigator" => render_navigator(frame, area, block, view),
            "records" => render_records(frame, area, block, view),
            "detail" => render_detail(frame, area, block, view),
            _ => frame.render_widget(block, area),
        }
    }

    if view.palette.open {
        render_palette(frame, view);
    }
    if view.dialog.open {
        render_dialog(frame, view);
    }
}

fn panel_rect(frame: rats_workbench::projection::ShellRect, area: Rect) -> Rect {
    let width = frame.width.min(area.width);
    let height = frame.height.min(area.height);
    Rect::new(
        frame.x.min(area.width.saturating_sub(1)),
        frame.y.min(area.height.saturating_sub(1)),
        width,
        height,
    )
}

fn render_navigator(frame: &mut Frame<'_>, area: Rect, block: Block<'_>, view: &WorkbenchView) {
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let prefix = color(view, "primary", Color::Cyan);
    let muted = color(view, "text-muted", Color::Gray);
    let items = view
        .tree
        .rows
        .iter()
        .map(|row| {
            let marker = if row.has_children {
                if row.expanded { "▾ " } else { "▸ " }
            } else {
                "  "
            };
            let line = Line::from(format!(
                "{}{}{}",
                "  ".repeat(row.depth),
                marker,
                row.label
            ));
            if row.selected {
                ListItem::new(line).style(
                    Style::default()
                        .fg(prefix)
                        .add_modifier(Modifier::BOLD | Modifier::REVERSED),
                )
            } else {
                ListItem::new(line).style(Style::default().fg(muted))
            }
        })
        .collect::<Vec<_>>();
    frame.render_widget(List::new(items), inner);
}

fn render_records(frame: &mut Frame<'_>, area: Rect, block: Block<'_>, view: &WorkbenchView) {
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let header = Row::new(
        view.table
            .columns
            .iter()
            .map(|column| Cell::from(column.clone()))
            .collect::<Vec<_>>(),
    )
    .style(Style::default().add_modifier(Modifier::BOLD));
    let selected_style = Style::default()
        .fg(color(view, "primary", Color::Cyan))
        .add_modifier(Modifier::BOLD);
    let rows = view
        .table
        .rows
        .iter()
        .map(|model_row| {
            let cells = vec![
                Cell::from(model_row.id.to_string()),
                Cell::from(model_row.title.clone()),
                Cell::from(model_row.area.clone()),
                Cell::from(model_row.status.label()),
                Cell::from(model_row.priority.to_string()),
            ];
            let row = Row::new(cells);
            if model_row.selected {
                row.style(selected_style)
            } else {
                row
            }
        })
        .collect::<Vec<_>>();
    let widths = [
        Constraint::Length(4),
        Constraint::Min(12),
        Constraint::Length(10),
        Constraint::Length(7),
        Constraint::Length(3),
    ];
    frame.render_widget(Table::new(rows, widths).header(header), inner);
}

fn render_detail(frame: &mut Frame<'_>, area: Rect, block: Block<'_>, view: &WorkbenchView) {
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let selected = view
        .table
        .rows
        .iter()
        .find(|row| row.selected)
        .map_or_else(
            || "none".to_string(),
            |row| {
                format!(
                    "{} {} · {} · {} · p{}",
                    row.id,
                    row.title,
                    row.area,
                    row.status.label(),
                    row.priority
                )
            },
        );
    let palette = if view.palette.open {
        format!(
            "open query={} active={}",
            view.palette.query,
            view.palette.active.as_deref().unwrap_or("none")
        )
    } else {
        "closed".to_string()
    };
    let dialog = if view.dialog.open {
        format!(
            "open title={} focus={}",
            view.dialog.title,
            view.dialog.focused.as_deref().unwrap_or("none")
        )
    } else {
        "closed".to_string()
    };
    let shortcuts = view
        .shortcuts
        .iter()
        .map(|shortcut| format!("{}={}", shortcut.key, shortcut.action))
        .collect::<Vec<_>>()
        .join("  ");
    let text = format!(
        "theme={} preset={}\nfocus={}\nselected={}\nquery={} matches={}\npalette={}\ndialog={}\npending={}\n\n{}\n\nstatus: {}\n{}",
        view.theme.id.label(),
        view.theme.preset,
        view.focus.label(),
        selected,
        view.query.text,
        view.query.match_count,
        palette,
        dialog,
        view.pending.len(),
        shortcuts,
        view.status,
        format_args!("revision={}", view.revision)
    );
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), inner);
}

fn render_palette(frame: &mut Frame<'_>, view: &WorkbenchView) {
    let area = centered(frame.area(), 60, 50);
    frame.render_widget(Clear, area);
    let block = Block::new()
        .borders(Borders::ALL)
        .title(format!(" Command palette · {} ", view.palette.query))
        .style(Style::default().bg(color(view, "surface", Color::Black)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let items = view
        .palette
        .rows
        .iter()
        .map(|row| {
            let item = ListItem::new(row.label.clone());
            if row.active {
                item.style(
                    Style::default()
                        .fg(color(view, "primary", Color::Cyan))
                        .add_modifier(Modifier::BOLD | Modifier::REVERSED),
                )
            } else {
                item
            }
        })
        .collect::<Vec<_>>();
    frame.render_widget(List::new(items), inner);
}

fn render_dialog(frame: &mut Frame<'_>, view: &WorkbenchView) {
    let area = centered(frame.area(), 50, 30);
    frame.render_widget(Clear, area);
    let block = Block::new()
        .borders(Borders::ALL)
        .title(format!(" {} ", view.dialog.title))
        .style(Style::default().bg(color(view, "surface", Color::Black)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = view
        .dialog
        .controls
        .iter()
        .map(|control| {
            let marker = if control.focused { "▸ " } else { "  " };
            Line::from(format!("{marker}{}", control.label))
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn centered(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let width = area.width.saturating_mul(percent_x) / 100;
    let height = area.height.saturating_mul(percent_y) / 100;
    Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width.max(2).min(area.width),
        height.max(2).min(area.height),
    )
}

fn color(view: &WorkbenchView, role: &str, fallback: Color) -> Color {
    view.theme
        .colors
        .iter()
        .find(|color| color.role == role)
        .and_then(|color| parse_hex(&color.hex))
        .unwrap_or(fallback)
}

fn parse_hex(hex: &str) -> Option<Color> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some(Color::Rgb(
        u8::try_from((value >> 16) & 0xff).ok()?,
        u8::try_from((value >> 8) & 0xff).ok()?,
        u8::try_from(value & 0xff).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_hex_parses_to_rgb() {
        assert_eq!(parse_hex("#5ea1ff"), Some(Color::Rgb(0x5e, 0xa1, 0xff)));
        assert_eq!(parse_hex("5ea1ff"), None);
        assert_eq!(parse_hex("#xyz"), None);
    }
}
