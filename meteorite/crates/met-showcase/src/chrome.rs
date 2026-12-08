const WIDE: u16 = 96;
const NARROW: u16 = 4;
const TINY: u16 = 0;
const ACTION_SAVE: &str = "file.save";
const ACTION_CLOSE: &str = "dialog.close";
const ACTION_DISABLED: &str = "view.disabled";
const SLOT_PREFIX: &str = "slot:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Projection {
    pub(super) models: Vec<ratcore::chrome_primitives::MeteoriteChromeModel>,
    pub(super) rows: Vec<Row>,
    pub(super) evidence: ratcore::chrome_primitives::MeteoriteChromeShowcaseEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) surface_id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) slot: String,
    pub(super) actions: String,
    pub(super) diagnostics: String,
}

pub(super) fn projection() -> Projection {
    let models = surface_models();
    let rows = rows_for_models(&models);
    let evidence = ratcore::chrome_primitives::meteorite_chrome_showcase_evidence(&models);
    Projection { models, rows, evidence }
}

fn surface_models() -> Vec<ratcore::chrome_primitives::MeteoriteChromeModel> {
    vec![
        surface(
            "title.normal",
            ratcore::chrome_primitives::ChromeSurfaceKind::TitleBar,
            "Meteorite IDE",
            WIDE,
            vec![
                ratcore::chrome_primitives::ChromeItem::control("save", "Save", ACTION_SAVE),
                ratcore::chrome_primitives::ChromeItem::control("disabled", "Disabled", ACTION_DISABLED)
                    .with_enabled(false),
            ],
        ),
        surface(
            "menu.nested",
            ratcore::chrome_primitives::ChromeSurfaceKind::MenuBar,
            "Menu",
            WIDE,
            vec![
                ratcore::chrome_primitives::ChromeItem::control("file", "File", "menu.file"),
                ratcore::chrome_primitives::ChromeItem::separator("file.separator"),
                ratcore::chrome_primitives::ChromeItem::control("view", "View", "menu.view"),
            ],
        ),
        surface(
            "toolbar.overflow",
            ratcore::chrome_primitives::ChromeSurfaceKind::Toolbar,
            "Toolbar",
            NARROW,
            vec![ratcore::chrome_primitives::ChromeItem::control(
                "long",
                "Very long toolbar action",
                "toolbar.long",
            )],
        ),
        surface(
            "status.tiny",
            ratcore::chrome_primitives::ChromeSurfaceKind::StatusBar,
            "Status",
            TINY,
            vec![ratcore::chrome_primitives::ChromeItem::label("ready", "Ready")],
        ),
        surface(
            "breadcrumbs.truncated",
            ratcore::chrome_primitives::ChromeSurfaceKind::Breadcrumbs,
            "Breadcrumbs",
            NARROW,
            vec![ratcore::chrome_primitives::ChromeItem::label(
                "deep",
                "Workspace / Project / File",
            )],
        ),
        surface(
            "overlay.frame",
            ratcore::chrome_primitives::ChromeSurfaceKind::OverlayFrame,
            "Overlay",
            WIDE,
            vec![ratcore::chrome_primitives::ChromeItem::label("hint", "Esc closes")],
        ),
        surface(
            "dialog.frame",
            ratcore::chrome_primitives::ChromeSurfaceKind::DialogFrame,
            "Dialog",
            WIDE,
            vec![ratcore::chrome_primitives::ChromeItem::control(
                "close",
                "Close",
                ACTION_CLOSE,
            )],
        ),
    ]
}

fn surface(
    id: &str,
    kind: ratcore::chrome_primitives::ChromeSurfaceKind,
    title: &str,
    width: u16,
    items: Vec<ratcore::chrome_primitives::ChromeItem>,
) -> ratcore::chrome_primitives::MeteoriteChromeModel {
    ratcore::chrome_primitives::MeteoriteChromeModel::new(id, kind, title, width)
        .with_content_slot(format!("{SLOT_PREFIX}{id}"))
        .with_items(items)
}

fn rows_for_models(models: &[ratcore::chrome_primitives::MeteoriteChromeModel]) -> Vec<Row> {
    models.iter().map(row_for_model).collect()
}

fn row_for_model(model: &ratcore::chrome_primitives::MeteoriteChromeModel) -> Row {
    let projection = ratcore::chrome_primitives::validate_meteorite_chrome_model(model);
    Row {
        surface_id: projection.surface_id.to_string(),
        kind: format!("{:?}", projection.kind),
        title: projection.title,
        slot: projection.content_slot_id,
        actions: projection.items.iter().filter_map(|item| item.action_id.clone()).collect::<Vec<_>>().join(","),
        diagnostics: projection
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{:?}", diagnostic.code))
            .collect::<Vec<_>>()
            .join(","),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURFACE_COUNT: usize = 7;

    #[test]
    fn projection_includes_all_desktop_chrome_surfaces() {
        let projection = projection();

        assert_eq!(projection.rows.len(), SURFACE_COUNT);
        assert!(projection.rows.iter().any(|row| row.kind == "TitleBar"));
        assert!(projection.rows.iter().any(|row| row.kind == "DialogFrame"));
    }

    #[test]
    fn projection_records_edge_state_diagnostics_and_slots() {
        let projection = projection();

        assert!(projection.rows.iter().any(|row| row.slot.starts_with(SLOT_PREFIX)));
        assert!(projection.rows.iter().any(|row| row.diagnostics.contains("Overflow")));
        assert!(projection.rows.iter().any(|row| row.diagnostics.contains("TinyContainer")));
    }

    #[test]
    fn evidence_names_actions_and_diagnostic_states() {
        let projection = projection();

        assert!(projection.evidence.parity_keys.iter().any(|key| key.contains(ACTION_SAVE)));
        assert!(!projection.evidence.diagnostics.is_empty());
    }
}
