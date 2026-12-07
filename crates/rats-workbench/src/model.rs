//! One authoritative Workbench model and its pure reducer.
//!
//! `update` follows the accepted Rats transition shape: effects are values,
//! rejected messages leave the previous model byte for byte, and every external
//! fact (resize, pointer, text, effect completion) enters as a message.

use std::collections::BTreeSet;

use ratcore::command_palette::{
    CommandPaletteCandidate, CommandPaletteMessage, CommandPaletteModel, CommandPaletteNavigationPolicy,
    CommandPaletteOutput, reduce_command_palette,
};
use ratcore::headless_components::{
    DialogActionId, DialogCatalog, DialogControlDescriptor, DialogControlId, DialogControlKind,
    DialogInteractionModel, DialogMessage, DialogPolicy, OverlayDisposition, OverlayGeneration,
    OverlayIntent, update_dialog,
};
use ratcore::query::{
    Predicate, Query, QueryOperator, QueryValue, SortDirection, SortKey, evaluate_records,
};
use ratcore::tree::{NodeId, compute_visible_rows};
use ratcore::viewport::{Movement, Viewport, ViewportParts, ViewportState};

use crate::bindings::{
    COMMANDS, WorkbenchAction, WorkbenchCommand, resolve_binding,
};
use crate::dataset::{AREAS, RecordId, RecordStatus, WorkbenchDataset, WorkbenchTree, area_node_id};
use crate::message::{
    Diagnostic, DiagnosticCode, Effect, EffectOutcome, SurfaceInput, SurfaceKey,
    Transition,
};

/// Theme presets the Workbench exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeId {
    /// Terminal dark preset.
    Dark,
    /// Light preset.
    Light,
}

impl ThemeId {
    /// Stable label matching the generated theme preset name suffix.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// Returns the generated preset name.
    #[must_use]
    pub const fn preset_name(self) -> &'static str {
        match self {
            Self::Dark => "rats-terminal-dark",
            Self::Light => "rats-light",
        }
    }

    /// Cycles to the other preset.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Focused area of the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PanelFocus {
    /// Virtualized record table.
    Table,
    /// Area/record tree.
    Tree,
    /// Query input.
    Query,
    /// Command palette.
    Palette,
    /// Modal dialog.
    Dialog,
}

impl PanelFocus {
    /// Stable label used by receipts and pointer input.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Tree => "tree",
            Self::Query => "query",
            Self::Palette => "palette",
            Self::Dialog => "dialog",
        }
    }

    /// Parses a pointer panel label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "table" => Some(Self::Table),
            "tree" => Some(Self::Tree),
            "query" => Some(Self::Query),
            "palette" => Some(Self::Palette),
            "dialog" => Some(Self::Dialog),
            _ => None,
        }
    }
}

/// Docking orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DockOrientation {
    /// Panels side by side.
    Horizontal,
    /// Panels stacked.
    Vertical,
}

impl DockOrientation {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// Parses a stable label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "horizontal" => Some(Self::Horizontal),
            "vertical" => Some(Self::Vertical),
            _ => None,
        }
    }

    /// Cycles the other orientation.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

/// Docking layout state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockState {
    /// Split orientation.
    pub orientation: DockOrientation,
    /// Navigator share of the primary axis, in percent.
    pub split_percent: u16,
}

impl Default for DockState {
    fn default() -> Self {
        Self {
            orientation: DockOrientation::Horizontal,
            split_percent: 24,
        }
    }
}

/// Query filter state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryState {
    /// Current title search text.
    pub text: String,
    /// Optional status filter.
    pub status: Option<RecordStatus>,
    /// Whether the query input owns keyboard focus.
    pub active: bool,
    /// Matching dataset indices in deterministic result order.
    pub matches: Vec<usize>,
}

impl QueryState {
    fn unfiltered(record_count: usize) -> Self {
        Self {
            text: String::new(),
            status: None,
            active: false,
            matches: (0..record_count).collect(),
        }
    }
}

/// Table viewport state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableState {
    /// Shared viewport cursor and scroll state.
    pub viewport: ViewportState,
}

/// Tree navigator state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeState {
    /// Cursor index into visible rows.
    pub cursor: usize,
    /// Expanded area nodes.
    pub expanded: BTreeSet<NodeId>,
}

/// The Workbench application model.
#[derive(Debug, Clone)]
pub struct AppModel {
    dataset: WorkbenchDataset,
    table: TableState,
    tree: TreeState,
    query: QueryState,
    palette: CommandPaletteModel,
    dialog: DialogInteractionModel,
    theme: ThemeId,
    docking: DockState,
    focus: PanelFocus,
    viewport: Viewport,
    pending_effects: Vec<Effect>,
    status: String,
    revision: u64,
}

impl AppModel {
    /// Builds the deterministic initial model.
    #[must_use]
    pub fn new() -> Self {
        let dataset = WorkbenchDataset::builtin();
        let dialog = build_dialog_model();
        let palette_candidates = COMMANDS
            .iter()
            .map(|spec| {
                CommandPaletteCandidate::enabled(spec.command.action_id(), spec.label)
            })
            .collect();
        let palette = CommandPaletteModel::build(
            palette_candidates,
            CommandPaletteNavigationPolicy::Clamp,
            false,
        )
        .model;
        let query = QueryState::unfiltered(dataset.records().len());
        let table = TableState {
            viewport: ViewportState::new(
                u32::try_from(query.matches.len()).unwrap_or(u32::MAX),
                DEFAULT_TABLE_EXTENT,
            )
            .expect("built-in table extent is non-zero"),
        };
        Self {
            dataset,
            table,
            tree: TreeState {
                cursor: 0,
                expanded: BTreeSet::new(),
            },
            query,
            palette,
            dialog,
            theme: ThemeId::Dark,
            docking: DockState::default(),
            focus: PanelFocus::Table,
            viewport: Viewport::new(100, 30),
            pending_effects: Vec::new(),
            status: "ready".to_string(),
            revision: 0,
        }
    }

    /// Returns the immutable dataset.
    #[must_use]
    pub fn dataset(&self) -> &WorkbenchDataset {
        &self.dataset
    }

    /// Returns the tree adapter.
    #[must_use]
    pub fn tree_data(&self) -> WorkbenchTree {
        self.dataset.tree()
    }

    /// Returns table state.
    #[must_use]
    pub fn table(&self) -> &TableState {
        &self.table
    }

    /// Returns tree state.
    #[must_use]
    pub fn tree(&self) -> &TreeState {
        &self.tree
    }

    /// Returns query state.
    #[must_use]
    pub fn query(&self) -> &QueryState {
        &self.query
    }

    /// Returns the palette model.
    #[must_use]
    pub fn palette(&self) -> &CommandPaletteModel {
        &self.palette
    }

    /// Returns the dialog model.
    #[must_use]
    pub fn dialog(&self) -> &DialogInteractionModel {
        &self.dialog
    }

    /// Returns the active theme.
    #[must_use]
    pub const fn theme(&self) -> ThemeId {
        self.theme
    }

    /// Returns docking state.
    #[must_use]
    pub const fn docking(&self) -> DockState {
        self.docking
    }

    /// Returns the focused panel.
    #[must_use]
    pub const fn focus(&self) -> PanelFocus {
        self.focus
    }

    /// Returns the last renderer-measured viewport.
    #[must_use]
    pub const fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// Returns pending effects in deterministic order.
    #[must_use]
    pub fn pending_effects(&self) -> &[Effect] {
        &self.pending_effects
    }

    /// Returns the status line.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Returns the accepted-state revision.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the record identity at a table cursor, if any.
    #[must_use]
    pub fn selected_record(&self) -> Option<RecordId> {
        let index = *self.query.matches.get(self.table.viewport.cursor() as usize)?;
        Some(self.dataset.records()[index].id())
    }

    /// Returns the selected tree node, if any.
    #[must_use]
    pub fn selected_tree_node(&self) -> Option<NodeId> {
        self.visible_tree_rows()
            .get(self.tree.cursor)
            .map(|row| row.node_id)
    }

    /// Computes the visible tree rows from the shared tree adapter.
    #[must_use]
    pub fn visible_tree_rows(&self) -> Vec<ratcore::tree::VisibleRow> {
        compute_visible_rows(self.dataset.tree().tree(), &self.tree.expanded)
    }

}

const DEFAULT_TABLE_EXTENT: u32 = 8;

impl Default for AppModel {
    fn default() -> Self {
        Self::new()
    }
}

/// A semantic message accepted by [`update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMessage {
    /// Renderer-measured viewport.
    Resize {
        /// Columns.
        columns: u16,
        /// Rows.
        rows: u16,
    },
    /// A logical key stroke.
    Key(SurfaceKey),
    /// Committed text.
    Text(String),
    /// Pointer activation in a panel.
    Pointer {
        /// Panel the pointer landed in.
        panel: PanelFocus,
        /// Zero-based visible row.
        row: u32,
    },
    /// Effect completion from the shell.
    EffectCompleted {
        /// Effect that completed.
        effect: Effect,
        /// Typed outcome.
        outcome: EffectOutcome,
    },
    /// No-op.
    Noop,
}

/// Applies one message, committing state only when accepted.
pub fn update(model: &mut AppModel, message: AppMessage) -> Transition {
    let mut next = model.clone();
    let transition = apply_message(&mut next, &message);
    if transition.accepted {
        next.revision = next.revision.saturating_add(1);
        commit_effects(&mut next, &transition);
        *model = next;
    }
    transition
}

/// Applies one normalized surface input.
pub fn apply_input(model: &mut AppModel, input: SurfaceInput) -> Transition {
    match input {
        SurfaceInput::Key(key) => update(model, AppMessage::Key(key)),
        SurfaceInput::Text(text) => update(model, AppMessage::Text(text)),
        SurfaceInput::Resize { columns, rows } => {
            update(model, AppMessage::Resize { columns, rows })
        }
        SurfaceInput::Pointer { panel, row } => {
            update(model, AppMessage::Pointer { panel, row })
        }
        SurfaceInput::EffectCompleted { effect, outcome } => {
            update(model, AppMessage::EffectCompleted { effect, outcome })
        }
        SurfaceInput::Noop => update(model, AppMessage::Noop),
    }
}

fn apply_message(model: &mut AppModel, message: &AppMessage) -> Transition {
    match message {
        AppMessage::Resize { columns, rows } => {
            model.viewport = Viewport::new(*columns, *rows);
            model.status = format!("resize={columns}x{rows}");
            Transition::accepted()
        }
        AppMessage::Key(key) => apply_key(model, key),
        AppMessage::Text(text) => apply_text(model, text),
        AppMessage::Pointer { panel, row } => apply_pointer(model, *panel, *row),
        AppMessage::EffectCompleted { effect, outcome } => {
            apply_effect_completion(model, effect, outcome)
        }
        AppMessage::Noop => Transition::accepted(),
    }
}

fn apply_key(model: &mut AppModel, key: &SurfaceKey) -> Transition {
    let Some(action) = resolve_binding(key) else {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::UnboundKey,
            key.encode(),
        ));
    };
    match model.focus {
        PanelFocus::Dialog => apply_dialog_action(model, action),
        PanelFocus::Palette => apply_palette_action(model, action),
        PanelFocus::Query => apply_query_action(model, action),
        PanelFocus::Table | PanelFocus::Tree => apply_surface_action(model, action),
    }
}

fn apply_surface_action(model: &mut AppModel, action: WorkbenchAction) -> Transition {
    match action {
        WorkbenchAction::PanelNext => {
            model.focus = if model.focus == PanelFocus::Table {
                PanelFocus::Tree
            } else {
                PanelFocus::Table
            };
            model.status = format!("focus={}", model.focus.label());
            Transition::accepted()
        }
        WorkbenchAction::PanelPrevious => {
            model.focus = if model.focus == PanelFocus::Table {
                PanelFocus::Tree
            } else {
                PanelFocus::Table
            };
            model.status = format!("focus={}", model.focus.label());
            Transition::accepted()
        }
        WorkbenchAction::MoveNext
        | WorkbenchAction::MovePrevious
        | WorkbenchAction::MoveFirst
        | WorkbenchAction::MoveLast
        | WorkbenchAction::PageNext
        | WorkbenchAction::PagePrevious => move_surface_cursor(model, action),
        WorkbenchAction::Activate => match model.focus {
            PanelFocus::Table => open_dialog(model),
            PanelFocus::Tree => toggle_tree_node(model),
            _ => Transition::rejected(Diagnostic::new(
                DiagnosticCode::WrongPanel,
                format!("activate in {}", model.focus.label()),
            )),
        },
        WorkbenchAction::Toggle => match model.focus {
            PanelFocus::Tree => toggle_tree_node(model),
            PanelFocus::Table => {
                model.status = model
                    .selected_record()
                    .map_or_else(|| "selected=none".to_string(), |id| format!("selected={id}"));
                Transition::accepted()
            }
            _ => Transition::rejected(Diagnostic::new(
                DiagnosticCode::WrongPanel,
                format!("toggle in {}", model.focus.label()),
            )),
        },
        WorkbenchAction::QueryBegin => {
            model.query.active = true;
            model.focus = PanelFocus::Query;
            model.status = "query=begin".to_string();
            Transition::accepted()
        }
        WorkbenchAction::PaletteOpen => open_palette(model),
        WorkbenchAction::ThemeNext => {
            model.theme = model.theme.next();
            model.status = format!("theme={}", model.theme.label());
            Transition::accepted()
        }
        WorkbenchAction::DockToggle => toggle_dock(model),
        WorkbenchAction::Cancel => {
            model.query.active = false;
            if !model.query.text.is_empty() || model.query.status.is_some() {
                let transition = set_query_text(model, String::new());
                if transition.accepted {
                    model.status = "query=cleared".to_string();
                }
                return transition;
            }
            model.status = "cancelled".to_string();
            Transition::accepted()
        }
        WorkbenchAction::Backspace | WorkbenchAction::Delete => Transition::rejected(
            Diagnostic::new(DiagnosticCode::WrongPanel, "text edit outside query"),
        ),
    }
}

fn move_surface_cursor(model: &mut AppModel, action: WorkbenchAction) -> Transition {
    let movement = match action {
        WorkbenchAction::MoveNext => Movement::Next,
        WorkbenchAction::MovePrevious => Movement::Previous,
        WorkbenchAction::MoveFirst => Movement::First,
        WorkbenchAction::MoveLast => Movement::Last,
        WorkbenchAction::PageNext => Movement::PageDown,
        WorkbenchAction::PagePrevious => Movement::PageUp,
        _ => Movement::Next,
    };
    if model.focus == PanelFocus::Table {
        model.table.viewport = model.table.viewport.clone().move_cursor(movement);
        model.status = format!(
            "table.cursor={}",
            model.table.viewport.cursor()
        );
    } else {
        let visible = model.visible_tree_rows().len();
        model.tree.cursor = moved_index(model.tree.cursor, visible, movement);
        model.status = format!("tree.cursor={}", model.tree.cursor);
    }
    Transition::accepted()
}

fn moved_index(current: usize, count: usize, movement: Movement) -> usize {
    if count == 0 {
        return 0;
    }
    let last = count.saturating_sub(1);
    match movement {
        Movement::First => 0,
        Movement::Last => last,
        Movement::Previous => current.saturating_sub(1),
        Movement::Next => current.saturating_add(1).min(last),
        Movement::PageUp => current.saturating_sub(DEFAULT_TABLE_EXTENT as usize),
        Movement::PageDown => current
            .saturating_add(DEFAULT_TABLE_EXTENT as usize)
            .min(last),
        Movement::Delta(delta) => {
            let base = i64::try_from(current).unwrap_or(i64::MAX);
            let target = base.saturating_add(i64::from(delta)).clamp(0, i64::try_from(last).unwrap_or(i64::MAX));
            usize::try_from(target).unwrap_or(last)
        }
    }
}

fn toggle_tree_node(model: &mut AppModel) -> Transition {
    let rows = model.visible_tree_rows();
    let Some(row) = rows.get(model.tree.cursor) else {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::PointerOutOfRange,
            "tree cursor",
        ));
    };
    if !row.has_children {
        model.status = format!("tree.leaf={}", row.node_id);
        return Transition::accepted();
    }
    let node = row.node_id;
    if !model.tree.expanded.remove(&node) {
        model.tree.expanded.insert(node);
    }
    let visible = model.visible_tree_rows().len();
    model.tree.cursor = model.tree.cursor.min(visible.saturating_sub(1));
    model.status = format!(
        "tree.expanded={}",
        model
            .tree
            .expanded
            .iter()
            .map(|node| node.get().to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    Transition::accepted()
}

fn apply_text(model: &mut AppModel, text: &str) -> Transition {
    match model.focus {
        PanelFocus::Query => {
            let mut next = model.query.text.clone();
            next.push_str(text);
            set_query_text(model, next)
        }
        PanelFocus::Palette => {
            let mut next = model.palette.query().to_string();
            next.push_str(text);
            let transition = reduce_command_palette(
                &model.palette,
                CommandPaletteMessage::ReplaceQuery(next),
            );
            model.palette = transition.model;
            if transition.accepted {
                model.status = format!("palette.query={}", model.palette.query());
                Transition::accepted()
            } else {
                reject_palette(model, transition.diagnostics)
            }
        }
        _ => Transition::rejected(Diagnostic::new(
            DiagnosticCode::TextRejected,
            model.focus.label(),
        )),
    }
}

fn apply_query_action(model: &mut AppModel, action: WorkbenchAction) -> Transition {
    match action {
        WorkbenchAction::Backspace | WorkbenchAction::Delete => {
            let mut text = model.query.text.clone();
            text.pop();
            set_query_text(model, text)
        }
        WorkbenchAction::Activate => {
            model.query.active = false;
            model.focus = PanelFocus::Table;
            model.status = format!(
                "query.applied={} matches={}",
                model.query.text,
                model.query.matches.len()
            );
            Transition::accepted()
        }
        WorkbenchAction::Cancel => {
            model.query.active = false;
            model.focus = PanelFocus::Table;
            set_query_text(model, String::new())
        }
        WorkbenchAction::PaletteOpen => open_palette(model),
        WorkbenchAction::ThemeNext => {
            model.theme = model.theme.next();
            model.status = format!("theme={}", model.theme.label());
            Transition::accepted()
        }
        WorkbenchAction::DockToggle => toggle_dock(model),
        WorkbenchAction::PanelNext | WorkbenchAction::PanelPrevious => {
            model.query.active = false;
            model.focus = PanelFocus::Table;
            Transition::accepted()
        }
        _ => Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            format!("{} in query", action.action_id()),
        )),
    }
}

fn set_query_text(model: &mut AppModel, text: String) -> Transition {
    if text.chars().any(char::is_control) {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::MalformedQuery,
            "control character",
        ));
    }
    let predicates = query_predicates(&text, model.query.status);
    let query = Query::new()
        .with_predicate(predicates)
        .with_sort(SortKey::new("modified", SortDirection::Descending));
    match evaluate_records(
        &crate::dataset::record_schema(),
        &query,
        model.dataset.records(),
    ) {
        Ok(evaluation) => {
            model.query.text = text;
            model.query.matches = evaluation.rows.iter().map(|row| row.index).collect();
            rebuild_table_viewport(model);
            model.status = format!(
                "query.text={} matches={}",
                model.query.text,
                model.query.matches.len()
            );
            Transition::accepted()
        }
        Err(error) => Transition::rejected(Diagnostic::new(
            DiagnosticCode::MalformedQuery,
            format!("{error:?}"),
        )),
    }
}

fn query_predicates(text: &str, status: Option<RecordStatus>) -> Predicate {
    let mut predicates = Vec::new();
    if !text.is_empty() {
        predicates.push(Predicate::field(
            "title",
            QueryOperator::Contains,
            QueryValue::Text(text.to_string()),
        ));
    }
    if let Some(status) = status {
        predicates.push(Predicate::field(
            "status",
            QueryOperator::Equals,
            QueryValue::Text(status.label().to_string()),
        ));
    }
    match predicates.len() {
        0 => Predicate::Always,
        1 => predicates.pop().unwrap_or(Predicate::Always),
        _ => Predicate::And(predicates),
    }
}

fn rebuild_table_viewport(model: &mut AppModel) {
    let item_count = u32::try_from(model.query.matches.len()).unwrap_or(u32::MAX);
    let cursor = model.table.viewport.cursor().min(item_count.saturating_sub(1));
    let scroll = model.table.viewport.scroll_offset().min(cursor);
    let parts = ViewportParts {
        item_count,
        viewport_extent: DEFAULT_TABLE_EXTENT,
        cursor,
        scroll_offset: scroll,
        anchor: None,
        selection: None,
    };
    model.table.viewport =
        ViewportState::from_parts(parts).unwrap_or_else(|_| {
            ViewportState::new(item_count, DEFAULT_TABLE_EXTENT)
                .expect("built-in table extent is non-zero")
        });
}

fn apply_pointer(model: &mut AppModel, panel: PanelFocus, row: u32) -> Transition {
    match panel {
        PanelFocus::Table => {
            let range = model.table.viewport.visible_range();
            let absolute = range.start.saturating_add(row);
            if absolute >= range.end || absolute >= model.query.matches.len() as u32 {
                return Transition::rejected(Diagnostic::new(
                    DiagnosticCode::PointerOutOfRange,
                    format!("table:{row}"),
                ));
            }
            let delta = i64::from(absolute) - i64::from(model.table.viewport.cursor());
            let delta = i32::try_from(delta).unwrap_or(if delta < 0 { i32::MIN } else { i32::MAX });
            model.table.viewport = model
                .table
                .viewport
                .clone()
                .move_cursor(Movement::Delta(delta));
            model.focus = PanelFocus::Table;
            model.query.active = false;
            model.status = model
                .selected_record()
                .map_or_else(|| "pointer=table".to_string(), |id| format!("selected={id}"));
            Transition::accepted()
        }
        PanelFocus::Tree => {
            let visible = model.visible_tree_rows().len();
            let index = row as usize;
            if index >= visible {
                return Transition::rejected(Diagnostic::new(
                    DiagnosticCode::PointerOutOfRange,
                    format!("tree:{row}"),
                ));
            }
            model.tree.cursor = index;
            model.focus = PanelFocus::Tree;
            model.status = format!("tree.cursor={index}");
            Transition::accepted()
        }
        _ => Transition::rejected(Diagnostic::new(
            DiagnosticCode::PointerOutOfRange,
            panel.label(),
        )),
    }
}

fn apply_effect_completion(
    model: &mut AppModel,
    effect: &Effect,
    outcome: &EffectOutcome,
) -> Transition {
    let Some(index) = model.pending_effects.iter().position(|pending| pending == effect) else {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::UnknownEffect,
            effect.encode(),
        ));
    };
    let _ = model.pending_effects.remove(index);
    model.status = format!("effect={} outcome={}", effect.encode(), outcome.label());
    Transition::accepted()
}

fn open_palette(model: &mut AppModel) -> Transition {
    if model.dialog.is_open() {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            "palette under dialog",
        ));
    }
    let transition = reduce_command_palette(&model.palette, CommandPaletteMessage::Open);
    model.palette = transition.model;
    model.query.active = false;
    model.focus = PanelFocus::Palette;
    model.status = "palette=open".to_string();
    Transition::accepted()
}

fn apply_palette_action(model: &mut AppModel, action: WorkbenchAction) -> Transition {
    match action {
        WorkbenchAction::PanelNext
        | WorkbenchAction::MoveNext
        | WorkbenchAction::MoveLast
        | WorkbenchAction::PageNext => {
            let transition = reduce_command_palette(
                &model.palette,
                CommandPaletteMessage::Move(
                    ratcore::command_palette::CommandPaletteDirection::Next,
                ),
            );
            model.palette = transition.model;
            model.status = format!(
                "palette.active={}",
                model
                    .palette
                    .active_action_id()
                    .map_or("none".to_string(), |id| id.as_str().to_string())
            );
            Transition::accepted()
        }
        WorkbenchAction::PanelPrevious
        | WorkbenchAction::MovePrevious
        | WorkbenchAction::MoveFirst
        | WorkbenchAction::PagePrevious => {
            let transition = reduce_command_palette(
                &model.palette,
                CommandPaletteMessage::Move(
                    ratcore::command_palette::CommandPaletteDirection::Previous,
                ),
            );
            model.palette = transition.model;
            model.status = format!(
                "palette.active={}",
                model
                    .palette
                    .active_action_id()
                    .map_or("none".to_string(), |id| id.as_str().to_string())
            );
            Transition::accepted()
        }
        WorkbenchAction::Backspace | WorkbenchAction::Delete => {
            let mut text = model.palette.query().to_string();
            text.pop();
            let transition = reduce_command_palette(
                &model.palette,
                CommandPaletteMessage::ReplaceQuery(text),
            );
            model.palette = transition.model;
            if transition.accepted {
                Transition::accepted()
            } else {
                reject_palette(model, transition.diagnostics)
            }
        }
        WorkbenchAction::Activate => activate_palette(model),
        WorkbenchAction::Cancel => {
            let transition =
                reduce_command_palette(&model.palette, CommandPaletteMessage::Cancel);
            model.palette = transition.model;
            model.focus = PanelFocus::Table;
            model.status = "palette=closed".to_string();
            Transition::accepted()
        }
        WorkbenchAction::PaletteOpen => {
            let transition =
                reduce_command_palette(&model.palette, CommandPaletteMessage::Cancel);
            model.palette = transition.model;
            model.focus = PanelFocus::Table;
            model.status = "palette=closed".to_string();
            Transition::accepted()
        }
        WorkbenchAction::ThemeNext => {
            model.theme = model.theme.next();
            model.status = format!("theme={}", model.theme.label());
            Transition::accepted()
        }
        WorkbenchAction::DockToggle => toggle_dock(model),
        _ => Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            format!("{} in palette", action.action_id()),
        )),
    }
}

fn activate_palette(model: &mut AppModel) -> Transition {
    let transition = reduce_command_palette(&model.palette, CommandPaletteMessage::Activate);
    model.palette = transition.model;
    let Some(CommandPaletteOutput::Select(action_id)) = transition.output else {
        return reject_palette(model, transition.diagnostics);
    };
    let Some(command) = WorkbenchCommand::from_action_id(&action_id) else {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::UnknownCommand,
            action_id.as_str(),
        ));
    };
    model.palette =
        reduce_command_palette(&model.palette, CommandPaletteMessage::Cancel).model;
    model.focus = PanelFocus::Table;
    let mut result = execute_command(model, command);
    model.status = format!("command={}", command.action_id());
    if !result.accepted {
        result.accepted = true;
    }
    result
}

fn execute_command(model: &mut AppModel, command: WorkbenchCommand) -> Transition {
    match command {
        WorkbenchCommand::CycleTheme => {
            model.theme = model.theme.next();
            Transition::accepted()
        }
        WorkbenchCommand::OpenDialog => open_dialog(model),
        WorkbenchCommand::ToggleDock => toggle_dock(model),
        WorkbenchCommand::ClearQuery => set_query_text(model, String::new()),
        WorkbenchCommand::ExpandAll => {
            model.tree.expanded = (0..AREAS.len()).map(area_node_id).collect();
            let visible = model.visible_tree_rows().len();
            model.tree.cursor = model.tree.cursor.min(visible.saturating_sub(1));
            Transition::accepted()
        }
        WorkbenchCommand::CollapseAll => {
            model.tree.expanded.clear();
            model.tree.cursor = 0;
            Transition::accepted()
        }
        WorkbenchCommand::FirstRecord => {
            model.focus = PanelFocus::Table;
            model.table.viewport = model.table.viewport.clone().move_cursor(Movement::First);
            Transition::accepted()
        }
        WorkbenchCommand::ExportReceipt => {
            Transition::accepted().with_effect(Effect::ExportReceipt)
        }
    }
}

fn build_dialog_model() -> DialogInteractionModel {
    let catalog = DialogCatalog {
        generation: OverlayGeneration::new(1),
        title: "Rename record".to_string(),
        controls: vec![
            DialogControlDescriptor {
                id: DialogControlId::new("accept"),
                order: 0,
                label: "Rename".to_string(),
                kind: DialogControlKind::Accept(DialogActionId::new("dialog.confirm")),
                enabled: true,
            },
            DialogControlDescriptor {
                id: DialogControlId::new("cancel"),
                order: 1,
                label: "Cancel".to_string(),
                kind: DialogControlKind::Cancel(Some(DialogActionId::new("dialog.cancel"))),
                enabled: true,
            },
        ],
    };
    DialogInteractionModel::try_new(catalog, DialogPolicy::default())
        .expect("built-in dialog catalog is valid")
}

fn open_dialog(model: &mut AppModel) -> Transition {
    if model.palette.is_open() {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            "dialog under palette",
        ));
    }
    let Some(record) = model.selected_record() else {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::PointerOutOfRange,
            "selected record",
        ));
    };
    let transition = update_dialog(
        &model.dialog,
        DialogMessage::SyncOpen {
            open: true,
            trigger: None,
        },
    );
    if transition.disposition == OverlayDisposition::Rejected {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            "dialog open rejected",
        ));
    }
    model.dialog = transition.model;
    model.focus = PanelFocus::Dialog;
    model.status = format!("dialog=open record={record}");
    Transition::accepted()
}

fn apply_dialog_action(model: &mut AppModel, action: WorkbenchAction) -> Transition {
    match action {
        WorkbenchAction::PanelNext
        | WorkbenchAction::MoveNext
        | WorkbenchAction::MoveLast
        | WorkbenchAction::PageNext => {
            let transition = update_dialog(&model.dialog, DialogMessage::Next);
            model.dialog = transition.model;
            Transition::accepted()
        }
        WorkbenchAction::PanelPrevious
        | WorkbenchAction::MovePrevious
        | WorkbenchAction::MoveFirst
        | WorkbenchAction::PagePrevious => {
            let transition = update_dialog(&model.dialog, DialogMessage::Previous);
            model.dialog = transition.model;
            Transition::accepted()
        }
        WorkbenchAction::Activate => activate_dialog(model),
        WorkbenchAction::Cancel => {
            let transition = update_dialog(&model.dialog, DialogMessage::Cancel);
            model.dialog = transition.model;
            model.focus = PanelFocus::Table;
            model.status = "dialog=cancelled".to_string();
            Transition::accepted()
        }
        _ => Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            format!("{} in dialog", action.action_id()),
        )),
    }
}

fn activate_dialog(model: &mut AppModel) -> Transition {
    let selected = model.selected_record();
    let transition = update_dialog(&model.dialog, DialogMessage::Activate);
    if transition.disposition == OverlayDisposition::Rejected {
        return Transition::rejected(Diagnostic::new(
            DiagnosticCode::WrongPanel,
            "dialog activation rejected",
        ));
    }
    let mut confirm = false;
    for intent in &transition.intents {
        if let OverlayIntent::DialogActivation { action, .. } = intent
            && action.as_str() == "dialog.confirm"
        {
            confirm = true;
        }
    }
    model.dialog = transition.model;
    let close = update_dialog(
        &model.dialog,
        DialogMessage::SyncOpen {
            open: false,
            trigger: None,
        },
    );
    model.dialog = close.model;
    model.focus = PanelFocus::Table;
    if confirm {
        let Some(record) = selected else {
            return Transition::rejected(Diagnostic::new(
                DiagnosticCode::PointerOutOfRange,
                "dialog record",
            ));
        };
        model.status = format!("dialog=confirmed record={record}");
        Transition::accepted().with_effect(Effect::ConfirmRecord { record })
    } else {
        model.status = "dialog=cancelled".to_string();
        Transition::accepted()
    }
}

fn toggle_dock(model: &mut AppModel) -> Transition {
    model.docking.orientation = model.docking.orientation.next();
    model.status = format!("dock={}", model.docking.orientation.label());
    Transition::accepted().with_effect(Effect::PersistLayout {
        orientation: model.docking.orientation,
        split_percent: model.docking.split_percent,
    })
}

fn reject_palette(
    model: &mut AppModel,
    diagnostics: Vec<ratcore::command_palette::CommandPaletteDiagnostic>,
) -> Transition {
    let detail = diagnostics
        .first()
        .map_or("palette rejected".to_string(), |diagnostic| {
            format!("{:?}", diagnostic.code)
        });
    model.status = format!("palette.rejected={detail}");
    Transition::rejected(Diagnostic::new(DiagnosticCode::MalformedQuery, detail))
}

/// A subscription the shell should own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subscription {
    /// Execute a pending effect and feed its outcome back.
    Execute(Effect),
}

/// Returns the effects the shell must execute next.
#[must_use]
pub fn subscriptions(model: &AppModel) -> Vec<Subscription> {
    model
        .pending_effects()
        .iter()
        .cloned()
        .map(Subscription::Execute)
        .collect()
}

/// Appends a pending effect after an accepted transition.
pub(crate) fn queue_effect(model: &mut AppModel, effect: Effect) {
    if !model.pending_effects.contains(&effect) {
        model.pending_effects.push(effect);
    }
}

/// Applies transition effects to the model's pending ledger.
pub(crate) fn commit_effects(model: &mut AppModel, transition: &Transition) -> Transition {
    for effect in &transition.effects {
        queue_effect(model, effect.clone());
    }
    transition.clone()
}

#[cfg(test)]
mod tests;
