use dioxus::prelude::*;

use crate::edit_session::CellEditProposed;
use crate::edit_session::TableColumnId;
use crate::edit_session::TableColumnSnapshot;
use crate::edit_session::TableEditDiagnostic;
use crate::edit_session::TableEditMessage;
use crate::edit_session::TableEditModel;
use crate::edit_session::TableEditPolicy;
use crate::edit_session::TableEditSnapshot;
use crate::edit_session::TableEditTarget;
use crate::edit_session::TableGeneration;
use crate::edit_session::TableRowId;
use crate::edit_session::TableRowSnapshot;
use crate::edit_session::TableSnapshotError;

// r[impl table_edit_session.adapter]
// r[impl table_edit_session.text_boundary]
// r[impl table_edit_session.ordering]
// r[impl table_edit_session.authority]

/// Position of one row in the table.
///
/// A row position is a distinct role from a column position
/// ([`TableColumnIndex`]); a column value may not be consumed where a row is
/// required (and vice-versa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableRowIndex(usize);

impl TableRowIndex {
    /// Creates a row position from a zero-based backing value.
    #[must_use]
    pub const fn from_zero_based(value: usize) -> Self {
        Self(value)
    }

    /// Returns the zero-based backing value for checked row access.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// Position of one column in the table.
///
/// A column position is a distinct role from a row position
/// ([`TableRowIndex`]); a row value may not be consumed where a column is
/// required (and vice-versa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableColumnIndex(usize);

impl TableColumnIndex {
    /// Creates a column position from a zero-based backing value.
    #[must_use]
    pub const fn from_zero_based(value: usize) -> Self {
        Self(value)
    }

    /// Returns the zero-based backing value for checked column access.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// Legacy commit callback value for the vector-based table API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEdit {
    pub row: TableRowIndex,
    pub column: String,
    pub value: String,
}

/// Optional draft observation value. This value is not a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellDraft {
    pub row: TableRowIndex,
    pub column: String,
    pub value: String,
}

#[derive(Props, Clone, PartialEq)]
pub struct DataTableProps {
    pub columns: Vec<crate::schema::Column>,
    /// Each row is a vector of cell strings, one per column.
    pub rows: Vec<Vec<String>>,
    /// Stable row identities. If absent, edit identities expire on data replacement.
    #[props(default)]
    pub row_ids: Option<Vec<TableRowId>>,
    /// Caller generation for stable row identities.
    #[props(default)]
    pub snapshot_generation: Option<TableGeneration>,
    /// Edit close and external-update policy.
    #[props(default)]
    pub edit_policy: TableEditPolicy,
    /// Current sort state (controlled).
    #[props(default)]
    pub sort: Option<crate::schema::SortState>,
    /// Called when a column header is clicked for sorting.
    #[props(default)]
    pub on_sort: Option<EventHandler<crate::schema::SortState>>,
    /// Called once after the reducer returns an eligible commit proposal.
    #[props(default)]
    pub on_cell_edit: Option<EventHandler<CellEdit>>,
    /// Called with the stable proposal before the legacy position callback.
    #[props(default)]
    pub on_cell_edit_proposed: Option<EventHandler<CellEditProposed>>,
    /// Called for accepted draft replacement. This callback is not a commit.
    #[props(default)]
    pub on_cell_draft: Option<EventHandler<CellDraft>>,
    /// Called after each accepted or rejected semantic edit transition.
    #[props(default)]
    pub on_edit_diagnostic: Option<EventHandler<TableEditDiagnostic>>,
    /// Called when table facts cannot form an atomic edit snapshot.
    #[props(default)]
    pub on_snapshot_error: Option<EventHandler<TableSnapshotError>>,
    /// Index of the currently selected row.
    #[props(default)]
    pub selected_row: Option<TableRowIndex>,
    /// Called when a row is clicked.
    #[props(default)]
    pub on_row_click: Option<EventHandler<TableRowIndex>>,
    /// Show row numbers.
    #[props(default = false)]
    pub has_row_numbers: bool,
    /// Show striped rows.
    #[props(default = true)]
    pub is_striped: bool,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn DataTable(props: DataTableProps) -> Element {
    let content_generations = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(ContentGenerations::default())));
    let generation = props.snapshot_generation.unwrap_or_else(|| {
        let fingerprint = content_fingerprint(&props.columns, &props.rows, props.row_ids.as_deref());
        content_generations.borrow_mut().generation_for(fingerprint)
    });
    let snapshot_result = edit_snapshot(&props.columns, &props.rows, props.row_ids.as_deref(), generation);
    let initial_snapshot = snapshot_result.clone().ok();
    let initial_policy = props.edit_policy;
    let mut edit_model =
        use_signal(move || initial_snapshot.map(|snapshot| TableEditModel::new(snapshot, initial_policy)));
    let mut composition_is_active = use_signal(|| false);

    use_effect(use_reactive((&snapshot_result, &props.edit_policy), {
        let on_edit_diagnostic = props.on_edit_diagnostic;
        let on_snapshot_error = props.on_snapshot_error;
        move |(snapshot_result, policy)| match snapshot_result {
            Ok(snapshot) => {
                let current = edit_model.peek().clone();
                let Some(current) = current else {
                    edit_model.set(Some(TableEditModel::new(snapshot, policy)));
                    return;
                };

                let snapshot_transition = current.dispatch(TableEditMessage::ReplaceSnapshot(snapshot));
                let mut next = snapshot_transition.model;
                let mut diagnostics = Vec::new();
                if next != current {
                    diagnostics.push(snapshot_transition.diagnostic);
                }
                let policy_transition = next.dispatch(TableEditMessage::ReplacePolicy(policy));
                if policy_transition.model != next {
                    diagnostics.push(policy_transition.diagnostic);
                }
                next = policy_transition.model;

                if next != current {
                    edit_model.set(Some(next));
                    if let Some(handler) = on_edit_diagnostic {
                        for diagnostic in diagnostics {
                            handler.call(diagnostic);
                        }
                    }
                }
            }
            Err(error) => {
                edit_model.set(None);
                if let Some(handler) = on_snapshot_error {
                    handler.call(error);
                }
            }
        }
    }));

    let snapshot = snapshot_result.ok();
    let mut table_class = format!("met-table {}", props.class);
    if props.is_striped {
        table_class.push_str(" met-table-striped");
    }

    rsx! {
        table { class: "{table_class}",
            thead {
                tr {
                    if props.has_row_numbers {
                        th { class: "met-table-rownum-header", "#" }
                    }
                    for col in props.columns.iter() {
                        {
                            let key = col.key.clone();
                            let label = col.label.clone();
                            let is_sortable = col.sortable;
                            let on_sort = props.on_sort;
                            let current_sort = props.sort.clone();

                            let is_sorted = current_sort.as_ref().map(|s| s.column_key == key).unwrap_or(false);
                            let sort_dir = current_sort.as_ref().filter(|s| s.column_key == key).map(|s| s.direction);

                            let mut th_class = String::from("met-table-th");
                            if is_sortable { th_class.push_str(" met-table-th-sortable"); }
                            if is_sorted { th_class.push_str(" met-table-th-sorted"); }

                            let w = col.width.as_ref().map(|w| format!("width: {w};")).unwrap_or_default();
                            let mw = col.min_width.as_ref().map(|w| format!("min-width: {w};")).unwrap_or_default();
                            let style = format!("{w}{mw}");

                            rsx! {
                                th {
                                    class: "{th_class}",
                                    style: "{style}",
                                    onclick: move |_| {
                                        if is_sortable && let Some(handler) = on_sort {
                                            let dir = sort_dir
                                                .map(|d| d.toggle())
                                                .unwrap_or(crate::schema::SortDirection::Ascending);
                                            handler.call(crate::schema::SortState {
                                                column_key: key.clone(),
                                                direction: dir,
                                            });
                                        }
                                    },
                                    span { "{label}" }
                                    if is_sortable {
                                        span { class: "met-table-sort-icon",
                                            if let Some(dir) = sort_dir {
                                                " {dir.icon()}"
                                            } else {
                                                " ↕"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            tbody {
                for (ri, row) in props.rows.iter().enumerate() {
                    {
                        let is_selected = props.selected_row == Some(TableRowIndex::from_zero_based(ri));
                        let mut row_class = String::from("met-table-row");
                        if is_selected { row_class.push_str(" met-table-row-selected"); }

                        let on_row_click = props.on_row_click;

                        rsx! {
                            tr {
                                class: "{row_class}",
                                onclick: move |_| {
                                    if let Some(ref handler) = on_row_click {
                                        handler.call(TableRowIndex::from_zero_based(ri));
                                    }
                                },

                                if props.has_row_numbers {
                                    td { class: "met-table-rownum", "{ri + 1}" }
                                }

                                for (ci, cell) in row.iter().enumerate() {
                                    {
                                        let cell_val = cell.clone();
                                        let is_col_editable = props.columns.get(ci).map(|c| c.editable).unwrap_or(false);
                                        let col_key = props.columns.get(ci).map(|c| c.key.clone()).unwrap_or_default();
                                        let target = snapshot.as_ref().and_then(|snapshot| snapshot.target_at(ri, ci));
                                        let editing = target
                                            .as_ref()
                                            .and_then(|target| edit_model.read().as_ref()?.editing(target).cloned());
                                        let is_editing = editing.is_some();
                                        let input_value = editing.map_or_else(|| cell_val.clone(), |editing| editing.draft);
                                        let on_cell_edit = props.on_cell_edit;
                                        let on_cell_edit_proposed = props.on_cell_edit_proposed;
                                        let on_cell_draft = props.on_cell_draft;
                                        let on_edit_diagnostic = props.on_edit_diagnostic;

                                        if is_editing && is_col_editable {
                                            let input_target = target.clone().expect("an editing cell has a target");
                                            rsx! {
                                                td { class: "met-table-cell met-table-cell-editing",
                                                    input {
                                                        class: "met-table-cell-input",
                                                        "data-table-row": "{ri}",
                                                        "data-table-column": "{ci}",
                                                        r#type: "text",
                                                        value: "{input_value}",
                                                        autofocus: true,
                                                        oncompositionstart: move |_| composition_is_active.set(true),
                                                        oncompositionend: move |_| composition_is_active.set(false),
                                                        onblur: {
                                                            let target = input_target.clone();
                                                            let col_key = col_key.clone();
                                                            move |_| {
                                                                let current = edit_model.peek().clone();
                                                                let transition = dispatch_current(
                                                                    current,
                                                                    TableEditMessage::Blur { target: target.clone() },
                                                                );
                                                                if let Some(transition) = transition {
                                                                    let proposal = transition.proposal.clone();
                                                                    let diagnostic = transition.diagnostic;
                                                                    edit_model.set(Some(transition.model));
                                                                    if let Some(handler) = on_edit_diagnostic {
                                                                        handler.call(diagnostic);
                                                                    }
                                                                    report_proposal(
                                                                        proposal,
                                                                        TableRowIndex::from_zero_based(ri),
                                                                        &col_key,
                                                                        on_cell_edit_proposed,
                                                                        on_cell_edit,
                                                                    );
                                                                }
                                                            }
                                                        },
                                                        onkeydown: {
                                                            let target = input_target.clone();
                                                            let col_key = col_key.clone();
                                                            move |evt: KeyboardEvent| {
                                                                let message = match evt.key() {
                                                                    Key::Enter => Some(TableEditMessage::Commit {
                                                                        target: target.clone(),
                                                                    }),
                                                                    Key::Escape => Some(TableEditMessage::Cancel {
                                                                        target: target.clone(),
                                                                    }),
                                                                    _ => None,
                                                                };
                                                                let current = edit_model.peek().clone();
                                                                if let Some(message) = message
                                                                    && let Some(transition) = dispatch_current(current, message)
                                                                {
                                                                    let proposal = transition.proposal.clone();
                                                                    let diagnostic = transition.diagnostic;
                                                                    edit_model.set(Some(transition.model));
                                                                    if let Some(handler) = on_edit_diagnostic {
                                                                        handler.call(diagnostic);
                                                                    }
                                                                    report_proposal(
                                                                        proposal,
                                                                        TableRowIndex::from_zero_based(ri),
                                                                        &col_key,
                                                                        on_cell_edit_proposed,
                                                                        on_cell_edit,
                                                                    );
                                                                }
                                                            }
                                                        },
                                                        oninput: {
                                                            let target = input_target.clone();
                                                            let col_key = col_key.clone();
                                                            move |evt: FormEvent| {
                                                                let Some(message) = draft_message(
                                                                    target.clone(),
                                                                    evt.value(),
                                                                    *composition_is_active.peek(),
                                                                ) else {
                                                                    return;
                                                                };
                                                                let current = edit_model.peek().clone();
                                                                if let Some(transition) = dispatch_current(current, message) {
                                                                    let accepted = transition.accepted;
                                                                    let diagnostic = transition.diagnostic;
                                                                    edit_model.set(Some(transition.model));
                                                                    if let Some(handler) = on_edit_diagnostic {
                                                                        handler.call(diagnostic);
                                                                    }
                                                                    if accepted && let Some(handler) = on_cell_draft {
                                                                        handler.call(CellDraft {
                                                                            row: TableRowIndex::from_zero_based(ri),
                                                                            column: col_key.clone(),
                                                                            value: evt.value(),
                                                                        });
                                                                    }
                                                                }
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                        } else {
                                            rsx! {
                                                td {
                                                    class: "met-table-cell",
                                                    "data-table-row": "{ri}",
                                                    "data-table-column": "{ci}",
                                                    ondoubleclick: move |_| {
                                                        let current = edit_model.peek().clone();
                                                        if is_col_editable
                                                            && let Some(target) = target.clone()
                                                            && let Some(transition) = dispatch_current(
                                                                current,
                                                                TableEditMessage::Begin { target },
                                                            )
                                                        {
                                                            let diagnostic = transition.diagnostic;
                                                            edit_model.set(Some(transition.model));
                                                            if let Some(handler) = on_edit_diagnostic {
                                                                handler.call(diagnostic);
                                                            }
                                                        }
                                                    },
                                                    "{cell_val}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn dispatch_current(
    model: Option<TableEditModel>,
    message: TableEditMessage,
) -> Option<crate::edit_session::TableEditTransition> {
    Some(model?.dispatch(message))
}

fn report_proposal(
    proposal: Option<CellEditProposed>,
    row: TableRowIndex,
    column: &str,
    on_proposed: Option<EventHandler<CellEditProposed>>,
    on_legacy_edit: Option<EventHandler<CellEdit>>,
) {
    let Some(proposal) = proposal else {
        return;
    };
    if let Some(handler) = on_proposed {
        handler.call(proposal.clone());
    }
    if let Some(handler) = on_legacy_edit {
        handler.call(CellEdit {
            row,
            column: column.to_string(),
            value: proposal.draft,
        });
    }
}

fn draft_message(target: TableEditTarget, value: String, composition_is_active: bool) -> Option<TableEditMessage> {
    if composition_is_active {
        return None;
    }
    Some(TableEditMessage::ReplaceDraft { target, draft: value })
}

fn edit_snapshot(
    columns: &[crate::schema::Column],
    rows: &[Vec<String>],
    row_ids: Option<&[TableRowId]>,
    generation: TableGeneration,
) -> Result<TableEditSnapshot, TableSnapshotError> {
    if let Some(row_ids) = row_ids {
        if row_ids.len() != rows.len() {
            return Err(TableSnapshotError::RowIdentityCountMismatch);
        }
        let columns = columns
            .iter()
            .map(|column| {
                Ok(TableColumnSnapshot {
                    id: TableColumnId::new(column.key.clone())?,
                    is_editable: column.editable,
                })
            })
            .collect::<Result<Vec<_>, TableSnapshotError>>()?;
        let rows = rows
            .iter()
            .zip(row_ids)
            .map(|(values, id)| TableRowSnapshot {
                id: id.clone(),
                values: values.clone(),
            })
            .collect();
        TableEditSnapshot::stable(generation, columns, rows)
    } else {
        let keys = columns.iter().map(|column| column.key.clone()).collect::<Vec<_>>();
        let editability = columns.iter().map(|column| column.editable).collect::<Vec<_>>();
        TableEditSnapshot::positional_compatibility(generation, &keys, &editability, rows)
    }
}

/// Numbers the snapshots of a table whose caller supplies no generation.
///
/// The edit model rejects a replacement snapshot with a lower generation as stale, but a
/// content fingerprint has no order, so roughly half of all content changes were rejected
/// and editing silently stopped. Each change of content takes the next number instead; the
/// fingerprint only detects the change.
#[derive(Debug, Default)]
struct ContentGenerations {
    last: Option<(u64, u64)>,
}

impl ContentGenerations {
    fn generation_for(&mut self, fingerprint: u64) -> TableGeneration {
        let generation = match self.last {
            Some((last_fingerprint, generation)) if last_fingerprint == fingerprint => generation,
            Some((_, generation)) => generation.saturating_add(1),
            None => 1,
        };
        self.last = Some((fingerprint, generation));
        TableGeneration::new(generation)
    }
}

fn content_fingerprint(columns: &[crate::schema::Column], rows: &[Vec<String>], row_ids: Option<&[TableRowId]>) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

    fn add(hash: &mut u64, bytes: &[u8]) {
        for byte in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(FNV_PRIME);
        }
    }

    let mut hash = FNV_OFFSET;
    for column in columns {
        add(&mut hash, column.key.as_bytes());
        add(&mut hash, &[u8::from(column.editable)]);
    }
    for row in rows {
        for value in row {
            add(&mut hash, value.as_bytes());
        }
    }
    for row_id in row_ids.unwrap_or_default() {
        add(&mut hash, row_id.as_str().as_bytes());
    }
    hash
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    thread_local! {
        static CALLBACK_ORDER: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn editable_column() -> crate::schema::Column {
        crate::schema::Column::new("name", "Name").editable()
    }

    // r[verify table_edit_session.adapter.scenario]
    #[test]
    fn compatibility_snapshot_changes_generation_with_accepted_rows() {
        let columns = vec![editable_column()];
        let mut generations = ContentGenerations::default();
        let first_rows = [vec!["first".to_string()]];
        let second_rows = [vec!["second".to_string()]];
        let first = edit_snapshot(
            &columns,
            &first_rows,
            None,
            generations.generation_for(content_fingerprint(&columns, &first_rows, None)),
        )
        .unwrap();
        let second = edit_snapshot(
            &columns,
            &second_rows,
            None,
            generations.generation_for(content_fingerprint(&columns, &second_rows, None)),
        )
        .unwrap();

        assert_ne!(first.generation(), second.generation());
        assert_eq!(first.identity_kind(), crate::edit_session::TableIdentityKind::PositionalCompatibility);
    }

    #[test]
    fn content_changes_are_accepted_in_either_order() {
        let columns = vec![editable_column()];
        let mut generations = ContentGenerations::default();
        let first = [vec!["first".to_string()]];
        let second = [vec!["second".to_string()]];
        let mut snapshot = |rows: &[Vec<String>]| {
            let generation = generations.generation_for(content_fingerprint(&columns, rows, None));
            edit_snapshot(&columns, rows, None, generation).unwrap()
        };
        // The content returns to its first value: that is still a later snapshot.
        let (a, b, a_again) = (snapshot(&first), snapshot(&second), snapshot(&first));

        for (from, to) in [(a, b.clone()), (b, a_again)] {
            let transition = TableEditModel::new(from, TableEditPolicy::default())
                .dispatch(TableEditMessage::ReplaceSnapshot(to.clone()));
            assert!(transition.accepted, "{:?}", transition.diagnostic);
            let target = to.target_at(0, 0).unwrap();
            assert_eq!(
                transition.model.dispatch(TableEditMessage::Begin { target }).diagnostic,
                TableEditDiagnostic::EditBegan
            );
        }
    }

    // r[verify table_edit_session.text_boundary.scenario]
    #[test]
    fn composition_input_does_not_create_a_draft_message() {
        let snapshot =
            edit_snapshot(&[editable_column()], &[vec!["old".to_string()]], None, TableGeneration::new(1)).unwrap();
        let target = snapshot.target_at(0, 0).unwrap();

        assert!(draft_message(target.clone(), "partial".to_string(), true).is_none());
        assert_eq!(
            draft_message(target.clone(), "committed".to_string(), false),
            Some(TableEditMessage::ReplaceDraft {
                target,
                draft: "committed".to_string(),
            })
        );
    }

    #[component]
    fn callback_order_harness() -> Element {
        let snapshot =
            edit_snapshot(&[editable_column()], &[vec!["old".to_string()]], None, TableGeneration::new(1)).unwrap();
        let target = snapshot.target_at(0, 0).unwrap();
        let model = TableEditModel::new(snapshot, TableEditPolicy::default());
        let begun = model.dispatch(TableEditMessage::Begin { target: target.clone() });
        let drafted = begun.model.dispatch(TableEditMessage::ReplaceDraft {
            target: target.clone(),
            draft: "new".to_string(),
        });
        CALLBACK_ORDER.with(|order| order.borrow_mut().push("dispatch"));
        let committed = drafted.model.dispatch(TableEditMessage::Commit { target });
        report_proposal(
            committed.proposal,
            TableRowIndex::from_zero_based(0),
            "name",
            Some(EventHandler::new(|_| {
                CALLBACK_ORDER.with(|order| order.borrow_mut().push("proposal"));
            })),
            Some(EventHandler::new(|_| {
                CALLBACK_ORDER.with(|order| order.borrow_mut().push("legacy-callback"));
            })),
        );
        rsx! { span { "mounted" } }
    }

    // r[verify table_edit_session.ordering]
    #[test]
    fn mounted_component_runs_dispatch_before_proposal_and_legacy_callback() {
        CALLBACK_ORDER.with(|order| order.borrow_mut().clear());
        let mut dom = VirtualDom::new(callback_order_harness);
        dom.rebuild_in_place();

        assert_eq!(
            CALLBACK_ORDER.with(|order| order.borrow().clone()),
            vec!["dispatch", "proposal", "legacy-callback"]
        );
    }
}
