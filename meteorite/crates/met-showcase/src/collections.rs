//! Collection components: both data tables and the controlled tree.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use met_layout::HStack;
use met_layout::VStack;
use met_table::Column;
use met_table::TableGeneration;
use met_table::TableRowId;
use met_table::table::CellEdit;
use met_tree::Tree;
use met_tree::TreeItem;
use met_widgets::DataTable;
use met_widgets::TableColumn;
use met_widgets::TableRow;

/// The simple table component with sortable column headers.
#[component]
pub fn BasicDataTableDemo() -> Element {
    let mut sorted_by = use_signal(|| "name".to_string());
    let columns = vec![
        TableColumn {
            key: "name".to_string(),
            label: "Name".to_string(),
            sortable: true,
            width: None,
            header: None,
            class: String::new(),
        },
        TableColumn {
            key: "language".to_string(),
            label: "Language".to_string(),
            sortable: true,
            width: None,
            header: None,
            class: String::new(),
        },
        TableColumn {
            key: "stars".to_string(),
            label: "Stars".to_string(),
            sortable: true,
            width: Some("80px".to_string()),
            header: None,
            class: String::new(),
        },
    ];
    let rows = vec![
        TableRow {
            id: "ratatui".to_string(),
            cells: vec!["ratatui".into(), "Rust".into(), "12.4k".into()],
            selected: false,
            class: String::new(),
        },
        TableRow {
            id: "textual".to_string(),
            cells: vec!["textual".into(), "Python".into(), "26.1k".into()],
            selected: true,
            class: String::new(),
        },
        TableRow {
            id: "bubbletea".to_string(),
            cells: vec!["bubbletea".into(), "Go".into(), "28.9k".into()],
            selected: false,
            class: String::new(),
        },
    ];

    rsx! {
        div {
            "data-met-showcase-component": "data-table-basic",
            VStack {
                DataTable {
                    columns,
                    rows,
                    sort_by: sorted_by(),
                    on_sort: move |key| sorted_by.set(key),
                }
                span { style: "font-size: var(--met-font-size-sm); color: var(--met-muted);",
                    "sorted by: {sorted_by()}"
                }
            }
        }
    }
}

/// The edit-session table: controlled rows, stable row ids, and a commit callback.
#[component]
pub fn EditDataTableDemo() -> Element {
    let mut generation = use_signal(|| TableGeneration::new(1));
    let mut rows = use_signal(|| {
        vec![
            vec!["Alpha".to_string(), "3".to_string()],
            vec!["Beta".to_string(), "5".to_string()],
        ]
    });
    let mut last_edit = use_signal(|| "none".to_string());
    let row_ids = vec![
        TableRowId::new("row-alpha").expect("fixture identity is valid"),
        TableRowId::new("row-beta").expect("fixture identity is valid"),
    ];

    rsx! {
        div {
            "data-met-showcase-component": "data-table-edit",
            VStack {
                met_table::DataTable {
                    columns: vec![
                        Column::new("name", "Name").editable().sortable(),
                        Column::new("count", "Count").editable(),
                    ],
                    rows: rows(),
                    row_ids: row_ids.clone(),
                    snapshot_generation: generation(),
                    on_cell_edit: move |edit: CellEdit| {
                        last_edit.set(format!("{}={}", edit.column, edit.value));
                        let mut next = rows();
                        let row_index = usize::try_from(edit.row.get()).unwrap_or(0);
                        let column_index = match edit.column.as_str() {
                            "name" => Some(0),
                            "count" => Some(1),
                            _ => None,
                        };
                        if let (Some(row), Some(column)) =
                            (next.get_mut(row_index), column_index)
                            && let Some(cell) = row.get_mut(column)
                        {
                            *cell = edit.value;
                        }
                        rows.set(next);
                        generation.set(TableGeneration::new(generation().get().saturating_add(1)));
                    },
                }
                span { style: "font-size: var(--met-font-size-sm); color: var(--met-muted);",
                    "last commit: {last_edit()}"
                }
            }
        }
    }
}

/// The controlled tree: expansion and selection leave through callbacks.
#[component]
pub fn TreeDemo() -> Element {
    let items = vec![
        TreeItem::new("root", "src/"),
        TreeItem::new("main", "main.rs").parent("root"),
        TreeItem::new("lib", "lib.rs").parent("root"),
        TreeItem::new("model", "model/").parent("root"),
        TreeItem::new("tree", "tree.rs").parent("model"),
        TreeItem::new("state", "state.rs").parent("model"),
        TreeItem::new("tests", "tests/"),
    ];
    let mut expanded = use_signal(|| BTreeSet::from(["root".to_string()]));
    let mut selected = use_signal(|| None::<String>);

    rsx! {
        div {
            "data-met-showcase-component": "tree",
            HStack { gap: "var(--met-space-lg)".to_string(),
                Tree {
                    items,
                    expanded: expanded(),
                    selected: selected(),
                    on_toggle: move |next| expanded.set(next),
                    on_select: move |id| selected.set(Some(id)),
                }
                VStack {
                    span { "expanded: {expanded().len()}" }
                    span { "selected: {selected().unwrap_or_default()}" }
                }
            }
        }
    }
}
