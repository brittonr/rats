//! Mounted browser fixture for table edit-session ordering.

use dioxus::prelude::*;

use crate::CellEditProposed;
use crate::Column;
use crate::DataTable;
use crate::TableGeneration;
use crate::TableRowId;

// r[verify table_edit_session.adapter]
// r[verify table_edit_session.text_boundary]
// r[verify table_edit_session.ordering]
// r[verify table_edit_session.authority]
// r[verify table_edit_session.verification]
use crate::grid::CellEdit;

/// Mounts the production table adapter with observable aggregate outcomes.
///
/// The fixture exposes no raw event data or caller payloads.
#[component]
pub fn BrowserTableEditFixture() -> Element {
    let mut rows = use_signal(|| vec![vec!["old".to_string()]]);
    let mut generation = use_signal(|| TableGeneration::new(1));
    let mut commit_count = use_signal(|| 0_u64);
    let mut draft_count = use_signal(|| 0_u64);
    let mut events = use_signal(String::new);
    let mut last_proposal = use_signal(|| "none".to_string());
    let mut diagnostic = use_signal(|| "none".to_string());

    let accepted_rows = rows.read().clone();
    let accepted_value = accepted_rows.first().and_then(|row| row.first()).cloned().unwrap_or_default();

    rsx! {
        div {
            id: "mounted-table-edit-runtime-fixture",
            "data-table-ready": "true",
            "data-table-value": accepted_value,
            "data-table-commit-count": commit_count(),
            "data-table-draft-count": draft_count(),
            "data-table-events": events(),
            "data-table-last-proposal": last_proposal(),
            "data-table-diagnostic": diagnostic(),
            DataTable {
                columns: vec![Column::new("name", "Name").editable()],
                rows: accepted_rows,
                row_ids: vec![TableRowId::new("row-a").expect("fixture identity is valid")],
                snapshot_generation: generation(),
                on_cell_draft: move |_| {
                    draft_count += 1;
                    append_event(&mut events, "draft");
                },
                on_cell_edit_proposed: move |proposal: CellEditProposed| {
                    last_proposal.set(format!(
                        "{}:{}:{}",
                        proposal.target.row.as_str(),
                        proposal.target.column.as_str(),
                        proposal.draft
                    ));
                    append_event(&mut events, "proposal");
                },
                on_cell_edit: move |edit: CellEdit| {
                    commit_count += 1;
                    rows.set(vec![vec![edit.value]]);
                    generation.set(TableGeneration::new(generation().get().saturating_add(1)));
                    append_event(&mut events, "callback");
                },
                on_edit_diagnostic: move |value| diagnostic.set(format!("{value:?}")),
            }
        }
    }
}

fn append_event(events: &mut Signal<String>, event: &str) {
    let mut value = events.peek().clone();
    if !value.is_empty() {
        value.push(',');
    }
    value.push_str(event);
    events.set(value);
}
