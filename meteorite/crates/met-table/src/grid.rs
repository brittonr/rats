use dioxus::prelude::*;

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

/// Cell edit event rows and columns carry distinct roles.
#[derive(Debug, Clone)]
pub struct CellEdit {
    pub row: TableRowIndex,
    pub column: String,
    pub value: String,
}

#[derive(Props, Clone, PartialEq)]
pub struct DataTableProps {
    pub columns: Vec<crate::schema::Column>,
    /// Each row is a Vec of cell strings, one per column.
    pub rows: Vec<Vec<String>>,
    /// Current sort state (controlled).
    #[props(default)]
    pub sort: Option<crate::schema::SortState>,
    /// Called when a column header is clicked for sorting.
    #[props(default)]
    pub on_sort: Option<EventHandler<crate::schema::SortState>>,
    /// Called when a cell is edited. The handler receives (row, col_key, new_value).
    #[props(default)]
    pub on_cell_edit: Option<EventHandler<CellEdit>>,
    /// Index of the currently selected row.
    #[props(default)]
    pub selected_row: Option<TableRowIndex>,
    /// Called when a row is clicked.
    #[props(default)]
    pub on_row_click: Option<EventHandler<TableRowIndex>>,
    /// Show row numbers.
    #[props(default = false)]
    pub has_row_numbers: bool,
    /// Striped rows.
    #[props(default = true)]
    pub is_striped: bool,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn DataTable(props: DataTableProps) -> Element {
    let mut editing = use_signal(|| None::<(TableRowIndex, TableColumnIndex)>); // (row, col)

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
                                    if let Some(ref h) = on_row_click {
                                        h.call(TableRowIndex::from_zero_based(ri));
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
                                        let is_editing = *editing.read()
                                            == Some((
                                                TableRowIndex::from_zero_based(ri),
                                                TableColumnIndex::from_zero_based(ci),
                                            ));
                                        let on_cell_edit = props.on_cell_edit;

                                        if is_editing && is_col_editable {
                                            rsx! {
                                                td { class: "met-table-cell met-table-cell-editing",
                                                    input {
                                                        class: "met-table-cell-input",
                                                        r#type: "text",
                                                        value: "{cell_val}",
                                                        autofocus: true,
                                                        onblur: move |_| editing.set(None),
                                                        onkeydown: move |evt: KeyboardEvent| {
                                                            match evt.key() {
                                                                Key::Enter => editing.set(None),
                                                                Key::Escape => editing.set(None),
                                                                _ => {}
                                                            }
                                                        },
                                                        oninput: {
                                                            let col_key = col_key.clone();
                                                            let on_edit = on_cell_edit;
                                                            move |evt: FormEvent| {
                                                                if let Some(ref h) = on_edit {
                                                                    h.call(CellEdit {
                                                                        row: TableRowIndex::from_zero_based(ri),
                                                                        column: col_key.clone(),
                                                                        value: evt.value().clone(),
                                                                    });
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
                                                    ondoubleclick: move |_| {
                                                        if is_col_editable {
                                                            editing.set(Some((
                                                                TableRowIndex::from_zero_based(ri),
                                                                TableColumnIndex::from_zero_based(ci),
                                                            )));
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
