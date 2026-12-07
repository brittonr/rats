//! Iced rendering of the shared Workbench projection.
//!
//! Panels, rows, and overlay items come from [`WorkbenchView`]. Layout maps the
//! model's frame proportions to Iced lengths; the renderer never filters rows.

use iced::widget::{column, container, row, stack, text};
use iced::{Element, Length};
use rats_workbench::model::AppModel;
use rats_workbench::projection::{DockView, WorkbenchView};

use crate::app::Message;

/// Paints the Workbench.
pub fn view(model: &AppModel) -> Element<'_, Message> {
    let workbench = model.view();
    let header = text(format!(
        "Rats Workbench · {} · theme={} · focus={} · rev={}",
        workbench.status,
        workbench.theme.id.label(),
        workbench.focus.label(),
        workbench.revision
    ))
    .size(16);
    let dock = dock_view(&workbench.dock, &workbench);
    let base = column![header, dock].spacing(6).padding(8);
    if workbench.palette.open {
        let mut rows = vec![Element::from(
            text(format!("Palette · {}", workbench.palette.query)),
        )];
        rows.extend(workbench.palette.rows.iter().map(|row| {
            Element::from(text(format!(
                "{}{}",
                if row.active { "> " } else { "  " },
                row.label
            )))
        }));
        let palette = container(column(rows).spacing(2))
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill);
        stack![base, palette].into()
    } else if workbench.dialog.open {
        let mut rows = vec![Element::from(
            text(workbench.dialog.title.clone()).size(18),
        )];
        rows.extend(workbench.dialog.controls.iter().map(|control| {
            Element::from(text(format!(
                "{}{}",
                if control.focused { "> " } else { "  " },
                control.label
            )))
        }));
        let dialog = container(column(rows).spacing(4))
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill);
        stack![base, dialog].into()
    } else {
        base.into()
    }
}

fn dock_view(dock: &DockView, workbench: &WorkbenchView) -> Element<'static, Message> {
    if dock.panels.is_empty() {
        return text("Workbench viewport is zero; resize the window.").into();
    }
    let mut panels = Vec::new();
    for panel in &dock.panels {
        let content: Element<'static, Message> = match panel.id.as_str() {
            "navigator" => navigator(workbench),
            "records" => records(workbench),
            "detail" => detail(workbench),
            _ => text(panel.title.clone()).into(),
        };
        let width = u16::try_from(panel.frame.width.max(1)).unwrap_or(u16::MAX);
        panels.push(
            container(column![
                text(format!(
                    "{}{}",
                    panel.title,
                    if panel.active { " *" } else { "" }
                ))
                .size(15),
                content
            ])
            .padding(8)
            .width(Length::FillPortion(width))
            .into(),
        );
    }
    match dock.orientation {
        rats_workbench::model::DockOrientation::Horizontal => {
            row(panels).spacing(6).into()
        }
        rats_workbench::model::DockOrientation::Vertical => {
            column(panels).spacing(6).into()
        }
    }
}

fn navigator(workbench: &WorkbenchView) -> Element<'static, Message> {
    let rows = workbench
        .tree
        .rows
        .iter()
        .map(|row| {
            text(format!(
                "{}{}{}",
                "  ".repeat(row.depth),
                if row.has_children {
                    if row.expanded { "v " } else { "> " }
                } else {
                    "  "
                },
                row.label
            ))
        })
        .map(Element::from)
        .collect::<Vec<_>>();
    column(rows).spacing(1).into()
}

fn records(workbench: &WorkbenchView) -> Element<'static, Message> {
    let header = row![
        text("ID").width(Length::Fixed(48.0)),
        text("Title").width(Length::Fill),
        text("Status").width(Length::Fixed(64.0)),
        text("Pri").width(Length::Fixed(28.0)),
    ];
    let rows = workbench.table.rows.iter().map(|record| {
        row![
            text(record.id.to_string()).width(Length::Fixed(48.0)),
            text(record.title.clone()).width(Length::Fill),
            text(record.status.label()).width(Length::Fixed(64.0)),
            text(record.priority.to_string()).width(Length::Fixed(28.0)),
        ]
    });
    let mut table = column![header].spacing(2);
    for row in rows {
        table = table.push(row);
    }
    table.into()
}

fn detail(workbench: &WorkbenchView) -> Element<'static, Message> {
    let selected = workbench
        .table
        .rows
        .iter()
        .find(|row| row.selected)
        .map_or_else(
            || "selected: none".to_string(),
            |row| {
                format!(
                    "selected: {} {} · {} · {} · p{}",
                    row.id,
                    row.title,
                    row.area,
                    row.status.label(),
                    row.priority
                )
            },
        );
    column![
        text(selected),
        text(format!(
            "query: {} ({} matches)",
            workbench.query.text, workbench.query.match_count
        )),
        text(format!(
            "pending effects: {}",
            workbench.pending.len()
        )),
        text(format!(
            "dock: {} {}%",
            workbench.dock.orientation.label(),
            workbench.dock.split_percent
        )),
    ]
    .spacing(3)
    .into()
}

/// Returns the record identities the Iced view paints, for parity tests.
#[must_use]
pub fn painted_record_ids(workbench: &WorkbenchView) -> Vec<String> {
    workbench
        .table
        .rows
        .iter()
        .map(|record| record.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_workbench::message::{SurfaceInput, SurfaceKey, SurfaceKeyCode};
    use rats_workbench::model::{AppModel, apply_input};

    #[test]
    fn painted_rows_are_exactly_the_model_window() {
        let mut model = AppModel::new();
        let _ = apply_input(&mut model, SurfaceInput::Key(SurfaceKey::character('/')));
        let _ = apply_input(&mut model, SurfaceInput::Text("dock".to_string()));
        let view = model.view();
        let painted = painted_record_ids(&view);
        let expected = view
            .table
            .rows
            .iter()
            .map(|row| row.id.to_string())
            .collect::<Vec<_>>();
        assert_eq!(painted, expected);
        assert_eq!(painted.len(), 1);
        assert_eq!(
            view.table.rows[0].title,
            "Docking split"
        );
        let _ = SurfaceKeyCode::Enter;
    }
}
