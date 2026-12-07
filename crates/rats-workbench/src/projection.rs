//! Immutable Workbench projections consumed by every shell.
//!
//! Projection functions read `&AppModel` only. Windowed table rows come from
//! the model-owned viewport, so a shell cannot filter, reorder, or re-slice the
//! visible set without diverging from the shared receipt.

use ratcore::docking::{
    PanelId, PanelShell, ShellRenderer, WindowPanelShellModel, project_window_panel_shell_renderer,
};
use ratcore::tree::{TreeData, VisibleRow};

use crate::bindings::{COMMANDS, WorkbenchAction, binding_hint};
use crate::dataset::{RecordId, RecordStatus};
use crate::model::{AppModel, DockOrientation, PanelFocus, ThemeId};
use crate::model::subscriptions;

pub use ratcore::docking::ShellRect;

/// Stable column labels for the record table.
pub const TABLE_COLUMNS: [&str; 5] = ["ID", "Title", "Area", "Status", "Pri"];

/// One record row inside the visible window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRowView {
    /// Stable record identity.
    pub id: RecordId,
    /// One-based row position in the dataset result list.
    pub position: usize,
    /// Zero-based row position inside the visible window.
    pub visible_index: usize,
    /// Display title.
    pub title: String,
    /// Owning area.
    pub area: String,
    /// Workflow status.
    pub status: RecordStatus,
    /// Priority.
    pub priority: u32,
    /// Deterministic modification ordinal.
    pub modified: u32,
    /// Whether this row owns the table cursor.
    pub selected: bool,
}

/// Table projection with the model-owned visible window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableView {
    /// Stable column labels.
    pub columns: Vec<String>,
    /// Visible rows in model order.
    pub rows: Vec<RecordRowView>,
    /// Cursor position in the filtered result list.
    pub cursor: usize,
    /// Half-open visible start.
    pub visible_start: usize,
    /// Half-open visible end.
    pub visible_end: usize,
    /// Total filtered record count.
    pub total: usize,
    /// Selected record identity, if any.
    pub selected: Option<RecordId>,
}

/// One tree navigator row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRowView {
    /// Stable node identity.
    pub node: u32,
    /// Display label.
    pub label: String,
    /// Depth from a root.
    pub depth: usize,
    /// Whether the node has children.
    pub has_children: bool,
    /// Whether the node is expanded.
    pub expanded: bool,
    /// Whether the node owns the navigator cursor.
    pub selected: bool,
}

/// Navigator projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeView {
    /// Visible flattened rows.
    pub rows: Vec<TreeRowView>,
    /// Cursor index into `rows`.
    pub cursor: usize,
    /// Selected node identity.
    pub selected: Option<u32>,
}

/// Query projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryView {
    /// Current text.
    pub text: String,
    /// Optional status filter.
    pub status: Option<RecordStatus>,
    /// Whether the query owns focus.
    pub active: bool,
    /// Number of matching records.
    pub match_count: usize,
}

/// One palette row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteRowView {
    /// Stable action identity.
    pub action: String,
    /// Display label.
    pub label: String,
    /// Whether the row is active.
    pub active: bool,
}

/// Palette projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteView {
    /// Whether the palette is open.
    pub open: bool,
    /// Current query text.
    pub query: String,
    /// Filtered command rows.
    pub rows: Vec<PaletteRowView>,
    /// Active action identity.
    pub active: Option<String>,
}

/// One dialog control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogControlView {
    /// Control identity.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Whether the control is focused.
    pub focused: bool,
    /// Whether the control is enabled.
    pub enabled: bool,
}

/// Modal dialog projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogView {
    /// Whether the dialog is open.
    pub open: bool,
    /// Dialog title.
    pub title: String,
    /// Controls in catalog order.
    pub controls: Vec<DialogControlView>,
    /// Focused control identity.
    pub focused: Option<String>,
}

/// One docked panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelView {
    /// Stable panel identity.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Whether the panel owns focus.
    pub active: bool,
    /// Frame bounds.
    pub frame: ShellRect,
    /// Client content bounds after chrome.
    pub client: ShellRect,
}

/// Docking projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockView {
    /// Split orientation.
    pub orientation: DockOrientation,
    /// Navigator share of the primary axis.
    pub split_percent: u16,
    /// Panels in deterministic order.
    pub panels: Vec<PanelView>,
    /// Docking diagnostics, if any.
    pub diagnostics: Vec<String>,
}

/// One semantic theme color pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeColorView {
    /// Semantic role.
    pub role: String,
    /// Hex value.
    pub hex: String,
}

/// Theme projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeView {
    /// Selected theme.
    pub id: ThemeId,
    /// Generated preset name.
    pub preset: String,
    /// Semantic colors.
    pub colors: Vec<ThemeColorView>,
}

/// One shortcut help row derived from the canonical binding table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutView {
    /// Action identity.
    pub action: String,
    /// Canonical stroke.
    pub key: String,
}

/// One pending effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEffectView {
    /// Canonical effect encoding.
    pub effect: String,
}

/// Immutable view model handed to a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchView {
    /// Product title.
    pub title: String,
    /// Accepted-state revision.
    pub revision: u64,
    /// Focused panel.
    pub focus: PanelFocus,
    /// Status line.
    pub status: String,
    /// Theme projection.
    pub theme: ThemeView,
    /// Docking projection.
    pub dock: DockView,
    /// Table projection.
    pub table: TableView,
    /// Navigator projection.
    pub tree: TreeView,
    /// Query projection.
    pub query: QueryView,
    /// Palette projection.
    pub palette: PaletteView,
    /// Dialog projection.
    pub dialog: DialogView,
    /// Shortcut help derived from the binding catalog.
    pub shortcuts: Vec<ShortcutView>,
    /// Pending effects.
    pub pending: Vec<PendingEffectView>,
}

impl AppModel {
    /// Projects the current model for any shell.
    #[must_use]
    pub fn view(&self) -> WorkbenchView {
        project(self)
    }
}

/// Projects the complete view model.
#[must_use]
pub fn project(model: &AppModel) -> WorkbenchView {
    WorkbenchView {
        title: "Rats Workbench".to_string(),
        revision: model.revision(),
        focus: model.focus(),
        status: model.status().to_string(),
        theme: project_theme(model.theme()),
        dock: project_dock(model),
        table: project_table(model),
        tree: project_tree(model),
        query: QueryView {
            text: model.query().text.clone(),
            status: model.query().status,
            active: model.query().active,
            match_count: model.query().matches.len(),
        },
        palette: project_palette(model),
        dialog: project_dialog(model),
        shortcuts: project_shortcuts(),
        pending: model
            .pending_effects()
            .iter()
            .map(|effect| PendingEffectView {
                effect: effect.encode(),
            })
            .collect(),
    }
}

fn project_theme(theme: ThemeId) -> ThemeView {
    let preset = ratcore::generated_theme_tokens::GENERATED_THEME_PRESETS
        .iter()
        .find(|preset| preset.name == theme.preset_name());
    ThemeView {
        id: theme,
        preset: theme.preset_name().to_string(),
        colors: preset
            .map(|preset| {
                preset
                    .colors
                    .iter()
                    .map(|color| ThemeColorView {
                        role: color.role.to_string(),
                        hex: color.hex.to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn project_table(model: &AppModel) -> TableView {
    let range = model.table().viewport.visible_range();
    let start = range.start as usize;
    let end = range.end as usize;
    let cursor = model.table().viewport.cursor() as usize;
    let selected = model.selected_record();
    let rows = model
        .query()
        .matches
        .iter()
        .enumerate()
        .skip(start)
        .take(end.saturating_sub(start))
        .map(|(position, index)| {
            let record = &model.dataset().records()[*index];
            RecordRowView {
                id: record.id(),
                position,
                visible_index: position.saturating_sub(start),
                title: record.title().to_string(),
                area: record.area().to_string(),
                status: record.status(),
                priority: record.priority(),
                modified: record.modified(),
                selected: position == cursor,
            }
        })
        .collect();
    TableView {
        columns: TABLE_COLUMNS.iter().map(|column| (*column).to_string()).collect(),
        rows,
        cursor,
        visible_start: start,
        visible_end: end,
        total: model.query().matches.len(),
        selected,
    }
}

fn project_tree(model: &AppModel) -> TreeView {
    let visible: Vec<VisibleRow> = model.visible_tree_rows();
    let selected = model.selected_tree_node();
    let tree_data = model.tree_data();
    let tree = tree_data.tree();
    TreeView {
        rows: visible
            .iter()
            .enumerate()
            .map(|(index, row)| TreeRowView {
                node: row.node_id.get(),
                label: tree.node_label(row.node_id).to_string(),
                depth: row.depth,
                has_children: row.has_children,
                expanded: row.is_expanded,
                selected: index == model.tree().cursor,
            })
            .collect(),
        cursor: model.tree().cursor,
        selected: selected.map(|node| node.get()),
    }
}

fn project_palette(model: &AppModel) -> PaletteView {
    let palette = model.palette();
    let rows = palette
        .matches()
        .iter()
        .filter_map(|matched| {
            let candidate = palette.candidates().get(matched.candidate_index())?;
            Some(PaletteRowView {
                action: candidate.action_id().as_str().to_string(),
                label: candidate.label().to_string(),
                active: palette.active_action_id() == Some(candidate.action_id()),
            })
        })
        .collect();
    PaletteView {
        open: palette.is_open(),
        query: palette.query().to_string(),
        rows,
        active: palette
            .active_action_id()
            .map(|action| action.as_str().to_string()),
    }
}

fn project_dialog(model: &AppModel) -> DialogView {
    let projection = ratcore::headless_components::project_dialog(model.dialog());
    DialogView {
        open: projection.open,
        title: projection.title,
        controls: projection
            .controls
            .iter()
            .map(|control| DialogControlView {
                id: control.id.as_str().to_string(),
                label: control.label.clone(),
                focused: control.focused,
                enabled: control.enabled,
            })
            .collect(),
        focused: projection
            .focused
            .as_ref()
            .map(|id| id.as_str().to_string()),
    }
}

fn project_dock(model: &AppModel) -> DockView {
    let viewport = model.viewport();
    let orientation = model.docking().orientation;
    let split = model.docking().split_percent;
    if viewport.columns == 0 || viewport.rows == 0 {
        return DockView {
            orientation,
            split_percent: split,
            panels: Vec::new(),
            diagnostics: Vec::new(),
        };
    }
    let frames = dock_frames(viewport.columns, viewport.rows, orientation, split);
    let mut panels = vec![
        PanelShell::new(PanelId::new("navigator"), "Navigator", frames.0),
        PanelShell::new(PanelId::new("records"), "Records", frames.1),
        PanelShell::new(PanelId::new("detail"), "Detail", frames.2),
    ];
    let focused = match model.focus() {
        PanelFocus::Table => Some(PanelId::new("records")),
        PanelFocus::Tree | PanelFocus::Query | PanelFocus::Palette | PanelFocus::Dialog => {
            Some(PanelId::new("navigator"))
        }
    };
    for panel in &mut panels {
        panel.active = focused.as_ref() == Some(&panel.panel_id);
    }
    let shell = WindowPanelShellModel::new(panels, focused);
    let renderer = project_window_panel_shell_renderer(ShellRenderer::Subwayrat, &shell);
    let projection = renderer.projection;
    DockView {
        orientation,
        split_percent: split,
        panels: projection
            .panels
            .iter()
            .map(|panel| PanelView {
                id: panel.panel_id.as_str().to_string(),
                title: panel.title.clone(),
                active: panel.active,
                frame: panel.geometry.frame,
                client: panel.geometry.client,
            })
            .collect(),
        diagnostics: projection
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{:?}", diagnostic.code))
            .collect(),
    }
}

fn dock_frames(
    columns: u16,
    rows: u16,
    orientation: DockOrientation,
    split_percent: u16,
) -> (ShellRect, ShellRect, ShellRect) {
    let split = u32::from(split_percent.min(80));
    match orientation {
        DockOrientation::Horizontal => {
            let navigator = u16::try_from(
                u32::from(columns).saturating_mul(split) / 100,
            )
            .unwrap_or(columns)
            .max(1)
            .min(columns.saturating_sub(2).max(1));
            let detail = (columns / 4).max(1).min(columns.saturating_sub(navigator).saturating_sub(1).max(1));
            let records = columns.saturating_sub(navigator).saturating_sub(detail).max(1);
            (
                ShellRect::new(0, 0, navigator, rows),
                ShellRect::new(navigator, 0, records, rows),
                ShellRect::new(navigator.saturating_add(records), 0, detail, rows),
            )
        }
        DockOrientation::Vertical => {
            let navigator = u16::try_from(
                u32::from(rows).saturating_mul(split) / 100,
            )
            .unwrap_or(rows)
            .max(1)
            .min(rows.saturating_sub(2).max(1));
            let detail = (rows / 4).max(1).min(rows.saturating_sub(navigator).saturating_sub(1).max(1));
            let records = rows.saturating_sub(navigator).saturating_sub(detail).max(1);
            (
                ShellRect::new(0, 0, columns, navigator),
                ShellRect::new(0, navigator, columns, records),
                ShellRect::new(0, navigator.saturating_add(records), columns, detail),
            )
        }
    }
}

fn project_shortcuts() -> Vec<ShortcutView> {
    [
        WorkbenchAction::PanelNext,
        WorkbenchAction::MoveNext,
        WorkbenchAction::MovePrevious,
        WorkbenchAction::Activate,
        WorkbenchAction::Cancel,
        WorkbenchAction::Toggle,
        WorkbenchAction::QueryBegin,
        WorkbenchAction::PaletteOpen,
        WorkbenchAction::ThemeNext,
        WorkbenchAction::DockToggle,
    ]
    .into_iter()
    .filter_map(|action| {
        binding_hint(action).map(|key| ShortcutView {
            action: action.action_id().to_string(),
            key,
        })
    })
    .collect()
}

/// Returns the palette command labels in catalog order.
#[must_use]
pub fn command_labels() -> Vec<(String, String)> {
    COMMANDS
        .iter()
        .map(|spec| {
            (
                spec.command.action_id().to_string(),
                format!("{} / {}", spec.category, spec.label),
            )
        })
        .collect()
}

/// Returns the pending subscription effect encodings.
#[must_use]
pub fn pending_subscriptions(model: &AppModel) -> Vec<String> {
    subscriptions(model)
        .into_iter()
        .map(|subscription| match subscription {
            crate::model::Subscription::Execute(effect) => effect.encode(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_projection_lists_every_record_and_keeps_focus_in_table() {
        let view = AppModel::new().view();
        assert_eq!(view.table.total, 12);
        assert_eq!(view.table.rows.len(), 8);
        assert_eq!(view.table.rows[0].title, "Effect ledger");
        assert_eq!(view.tree.rows.len(), 4);
        assert_eq!(view.focus, PanelFocus::Table);
        assert_eq!(view.dock.panels.len(), 3);
        assert!(view.dock.diagnostics.is_empty());
        assert_eq!(view.theme.colors.len(), 9);
    }

    #[test]
    fn table_window_never_exceeds_the_model_visible_range() {
        let model = AppModel::new();
        let view = model.view();
        assert_eq!(view.table.visible_start, 0);
        assert_eq!(view.table.visible_end, 8);
        assert!(view.table.rows.iter().all(|row| row.visible_index < 8));
    }
}
