use dioxus::prelude::*;

const TABLE_CONTAINER_CLASS: &str = "met-table-container";
const DATA_TABLE_CLASS: &str = "met-data-table";
const STRIPED_CLASS: &str = "met-table-striped";
const BORDERED_CLASS: &str = "met-table-bordered";
const COMPACT_CLASS: &str = "met-table-compact";
const SORTABLE_CLASS: &str = "met-sortable";
const SELECTED_CLASS: &str = "met-selected";
const ROW_NUMBER_HEADER_CLASS: &str = "met-row-number-header";
const ROW_NUMBER_CLASS: &str = "met-row-number";
const COLUMN_LABEL_CLASS: &str = "met-column-label";
const SORT_INDICATOR_CLASS: &str = "met-sort-indicator";
const TABLE_EMPTY_CLASS: &str = "met-table-empty";
const TABLE_GROUP_CLASS: &str = "met-table-group";
const TABLE_DIAGNOSTICS_CLASS: &str = "met-table-diagnostics";
const TABLE_CELL_CLASS: &str = "met-table-cell";
const EMPTY_MESSAGE: &str = "No data available";
const WIDTH_STYLE_PREFIX: &str = "width: ";
const ROW_NUMBER_OFFSET: usize = 1;
const ASCENDING_INDICATOR: &str = "▲";
const DESCENDING_INDICATOR: &str = "▼";

/// Cell content supplied by the caller.
///
/// `Rich` content is rendered as-is; the renderer never parses HTML strings.
/// Nested links and buttons keep their own behavior. A row-level click handler
/// also fires for bubbled child clicks, so interactive cell content should call
/// `event.stop_propagation()` when it must not activate the row.
#[derive(Clone, PartialEq)]
pub enum TableCellContent {
    Text(String),
    Rich(Element),
}

#[derive(Clone, PartialEq)]
pub struct TableCell {
    pub content: TableCellContent,
    pub class: String,
}

impl TableCell {
    pub fn text(value: impl Into<String>) -> Self {
        Self { content: TableCellContent::Text(value.into()), class: String::new() }
    }

    pub fn rich(content: Element) -> Self {
        Self { content: TableCellContent::Rich(content), class: String::new() }
    }

    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }
}

impl From<&str> for TableCell {
    fn from(value: &str) -> Self {
        Self::text(value)
    }
}

impl From<String> for TableCell {
    fn from(value: String) -> Self {
        Self::text(value)
    }
}

impl From<Element> for TableCell {
    fn from(value: Element) -> Self {
        Self::rich(value)
    }
}

#[derive(Clone, PartialEq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub sortable: bool,
    pub width: Option<String>,
    /// Optional rich header content. When present it replaces `label`, which
    /// remains the accessible fallback and sort identity.
    pub header: Option<Element>,
    /// Extra class on this column's header and body cells.
    pub class: String,
}

#[derive(Clone, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<TableCell>,
    pub selected: bool,
    /// Extra class on the row.
    pub class: String,
}

/// A caller-supplied group header inserted before `start_row`.
///
/// Row ordering and membership remain caller-owned; the group only supplies a
/// valid spanning header row at an explicit position.
#[derive(Clone, PartialEq)]
pub struct TableGroup {
    pub id: String,
    pub label: Element,
    pub start_row: usize,
    pub class: String,
}

/// Explicit structural diagnostics. The table still renders a usable fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataTableDiagnostic {
    EmptyColumnKey(usize),
    DuplicateColumnKey(String),
    EmptyRowId(usize),
    DuplicateRowId(String),
    EmptyGroupId(usize),
    DuplicateGroupId(String),
    DuplicateGroupStart(String),
    GroupOutOfBounds { group: String, start_row: usize },
    CellCountMismatch { row: String, expected: usize, actual: usize },
}

impl DataTableDiagnostic {
    pub fn message(&self) -> String {
        match self {
            Self::EmptyColumnKey(index) => format!("Column at index {index} has no key"),
            Self::DuplicateColumnKey(key) => format!("Duplicate column key: {key}"),
            Self::EmptyRowId(index) => format!("Row at index {index} has no id"),
            Self::DuplicateRowId(id) => format!("Duplicate row id: {id}"),
            Self::EmptyGroupId(index) => format!("Group at index {index} has no id"),
            Self::DuplicateGroupId(id) => format!("Duplicate group id: {id}"),
            Self::DuplicateGroupStart(group) => format!("Group {group} shares a start row with another group"),
            Self::GroupOutOfBounds { group, start_row } => {
                format!("Group {group} starts outside the supplied rows: {start_row}")
            }
            Self::CellCountMismatch { row, expected, actual } => {
                format!("Row {row} has {actual} cells; the table declares {expected} columns")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableVariant {
    #[default]
    Default,
    Striped,
    Bordered,
    Compact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableClasses {
    pub container: String,
    pub table: String,
    pub striped: String,
    pub bordered: String,
    pub compact: String,
    pub sortable: String,
    pub selected: String,
    pub row_number_header: String,
    pub row_number: String,
    pub column_label: String,
    pub sort_indicator: String,
    pub empty: String,
    pub group: String,
    pub diagnostics: String,
    pub cell: String,
}

impl Default for DataTableClasses {
    fn default() -> Self {
        Self {
            container: TABLE_CONTAINER_CLASS.to_string(),
            table: DATA_TABLE_CLASS.to_string(),
            striped: STRIPED_CLASS.to_string(),
            bordered: BORDERED_CLASS.to_string(),
            compact: COMPACT_CLASS.to_string(),
            sortable: SORTABLE_CLASS.to_string(),
            selected: SELECTED_CLASS.to_string(),
            row_number_header: ROW_NUMBER_HEADER_CLASS.to_string(),
            row_number: ROW_NUMBER_CLASS.to_string(),
            column_label: COLUMN_LABEL_CLASS.to_string(),
            sort_indicator: SORT_INDICATOR_CLASS.to_string(),
            empty: TABLE_EMPTY_CLASS.to_string(),
            group: TABLE_GROUP_CLASS.to_string(),
            diagnostics: TABLE_DIAGNOSTICS_CLASS.to_string(),
            cell: TABLE_CELL_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DataTableProps {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    /// Ordered group headers inserted before their `start_row`.
    #[props(default)]
    pub groups: Vec<TableGroup>,
    #[props(default)]
    pub sort_by: String,
    #[props(default = true)]
    pub sort_ascending: bool,
    #[props(default)]
    pub on_sort: Option<EventHandler<String>>,
    #[props(default)]
    pub on_row_click: Option<EventHandler<String>>,
    /// Explicit row activation (Enter/Space or double click). Pointer
    /// activation continues through `on_row_click`.
    #[props(default)]
    pub on_row_activate: Option<EventHandler<String>>,
    #[props(default)]
    pub variant: TableVariant,
    #[props(default = false)]
    pub row_numbers: bool,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub classes: DataTableClasses,
    /// Replaces the default empty message when `rows` is empty.
    #[props(default)]
    pub empty_state: Option<Element>,
}

#[component]
pub fn DataTable(props: DataTableProps) -> Element {
    let container_class = table_container_classes(&props.classes, &props.class);
    let table_class = table_classes(&props.classes, props.variant);
    let empty_colspan = empty_colspan(props.columns.len(), props.row_numbers);
    let diagnostics = validate_data_table(&props.columns, &props.rows, &props.groups);

    rsx! {
        div {
            class: "{container_class}",
            "data-testid": props.testid.unwrap_or_default(),
            if !diagnostics.is_empty() {
                div { class: "{props.classes.diagnostics}", role: "alert",
                    for diagnostic in diagnostics.iter() {
                        p { key: "{diagnostic.message()}", {diagnostic.message()} }
                    }
                }
            }
            table { class: "{table_class}",
                thead { tr {
                    if props.row_numbers {
                        th { class: "{props.classes.row_number_header}", scope: "col", "#" }
                    }
                    for column in props.columns.iter() {
                        {
                            let column_key = column.key.clone();
                            let sortable = column.sortable;
                            let on_sort = props.on_sort;
                            let header_accessible_label =
                                column.header.is_some().then(|| column.label.clone());
                            rsx! {
                                th {
                                    key: "{column.key}",
                                    class: header_class(sortable, &props.classes),
                                    style: column_width_style(column.width.as_deref()),
                                    scope: "col",
                                    "aria-label": header_accessible_label,
                                    onclick: move |_| {
                                        if sortable {
                                            if let Some(handler) = &on_sort {
                                                handler.call(column_key.clone());
                                            }
                                        }
                                    },
                                    if let Some(header) = column.header.clone() {
                                        {header}
                                    } else {
                                        span { class: "{props.classes.column_label}",
                                            "aria-label": "{column.label}",
                                            {column.label.clone()}
                                        }
                                    }
                                    if column.sortable && props.sort_by == column.key {
                                        span {
                                            class: "{props.classes.sort_indicator}",
                                            {sort_indicator(props.sort_ascending)}
                                        }
                                    }
                                }
                            }
                        }
                    }
                } }
                tbody {
                    for item in table_body_items(&props.rows, &props.groups) {
                        {
                            match item {
                                TableBodyItem::Group(group) => rsx! {
                                    tr { key: "group-{group.id}", class: join_classes(&[&props.classes.group, &group.class]),
                                        th {
                                            colspan: empty_colspan,
                                            scope: "colgroup",
                                            {group.label.clone()}
                                        }
                                    }
                                },
                                TableBodyItem::Row(index, row) => {
                                    let row_id = row.id.clone();
                                    let on_row_click = props.on_row_click;
                                    let on_row_activate = props.on_row_activate;
                                    let double_click_id = row_id.clone();
                                    let keyboard_id = row_id.clone();
                                    let row_activation = props.on_row_activate.is_some();
                                    let row_class = join_classes(&[
                                        &row_class(row.selected, &props.classes),
                                        &row.class,
                                    ]);
                                    rsx! {
                                        tr {
                                            key: "{row.id}",
                                            class: "{row_class}",
                                            tabindex: if row_activation { "0" } else { "-1" },
                                            "aria-selected": if row_activation { if row.selected { "true" } else { "false" } } else { "" },
                                            onclick: move |_| {
                                                if let Some(handler) = &on_row_click {
                                                    handler.call(row_id.clone());
                                                }
                                            },
                                            ondoubleclick: move |_| {
                                                if let Some(handler) = &on_row_activate {
                                                    handler.call(double_click_id.clone());
                                                }
                                            },
                                            onkeydown: move |event: KeyboardEvent| {
                                                let key = event.key();
                                                if is_row_activation_key(&key)
                                                    && let Some(handler) = &on_row_activate
                                                {
                                                    event.prevent_default();
                                                    handler.call(keyboard_id.clone());
                                                }
                                            },
                                            if props.row_numbers {
                                                td { class: "{props.classes.row_number}", "{index.saturating_add(ROW_NUMBER_OFFSET)}" }
                                            }
                                            for (col_index, cell) in row.cells.iter().enumerate() {
                                                {
                                                    let column_class = props.columns.get(col_index).map(|column| column.class.as_str()).unwrap_or("");
                                                    let cell_class = join_classes(&[&props.classes.cell, column_class, &cell.class]);
                                                    rsx! {
                                                        td { key: "{row.id}-{col_index}", class: "{cell_class}",
                                                            match &cell.content {
                                                                TableCellContent::Text(value) => rsx! { "{value}" },
                                                                TableCellContent::Rich(content) => rsx! { {content.clone()} },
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
                    if props.rows.is_empty() {
                        tr { td { colspan: empty_colspan, class: "{props.classes.empty}",
                            if let Some(empty_state) = props.empty_state.clone() {
                                {empty_state}
                            } else {
                                {EMPTY_MESSAGE}
                            }
                        } }
                    }
                }
            }
        }
    }
}

fn table_container_classes(classes: &DataTableClasses, extra_class: &str) -> String {
    join_classes(&[&classes.container, extra_class])
}

/// Validate stable identities and group spans before rendering.
///
/// Duplicate rows or groups, out-of-bounds or duplicate group starts, and cell
/// count mismatches are reported explicitly. Rendering still proceeds with a
/// usable fallback so a diagnostic never hides the supplied data.
pub fn validate_data_table(
    columns: &[TableColumn],
    rows: &[TableRow],
    groups: &[TableGroup],
) -> Vec<DataTableDiagnostic> {
    use std::collections::BTreeSet;

    let mut diagnostics = Vec::new();
    let mut column_keys = BTreeSet::new();
    let mut row_ids = BTreeSet::new();
    let mut group_ids = BTreeSet::new();
    let mut group_starts = BTreeSet::new();

    for (index, column) in columns.iter().enumerate() {
        if column.key.trim().is_empty() {
            diagnostics.push(DataTableDiagnostic::EmptyColumnKey(index));
        } else if !column_keys.insert(column.key.as_str()) {
            diagnostics.push(DataTableDiagnostic::DuplicateColumnKey(column.key.clone()));
        }
    }

    for (index, row) in rows.iter().enumerate() {
        if row.id.trim().is_empty() {
            diagnostics.push(DataTableDiagnostic::EmptyRowId(index));
        } else if !row_ids.insert(row.id.as_str()) {
            diagnostics.push(DataTableDiagnostic::DuplicateRowId(row.id.clone()));
        }
        if row.cells.len() != columns.len() {
            diagnostics.push(DataTableDiagnostic::CellCountMismatch {
                row: row.id.clone(),
                expected: columns.len(),
                actual: row.cells.len(),
            });
        }
    }

    for (index, group) in groups.iter().enumerate() {
        if group.id.trim().is_empty() {
            diagnostics.push(DataTableDiagnostic::EmptyGroupId(index));
        } else if !group_ids.insert(group.id.as_str()) {
            diagnostics.push(DataTableDiagnostic::DuplicateGroupId(group.id.clone()));
        }
        if group.start_row >= rows.len() {
            diagnostics.push(DataTableDiagnostic::GroupOutOfBounds {
                group: group.id.clone(),
                start_row: group.start_row,
            });
        }
        if !group_starts.insert(group.start_row) {
            diagnostics.push(DataTableDiagnostic::DuplicateGroupStart(group.id.clone()));
        }
    }

    diagnostics
}

fn table_classes(classes: &DataTableClasses, variant: TableVariant) -> String {
    join_classes(&[&classes.table, table_variant_class(classes, variant)])
}

fn table_variant_class(classes: &DataTableClasses, variant: TableVariant) -> &str {
    match variant {
        TableVariant::Default => "",
        TableVariant::Striped => &classes.striped,
        TableVariant::Bordered => &classes.bordered,
        TableVariant::Compact => &classes.compact,
    }
}

fn header_class(sortable: bool, classes: &DataTableClasses) -> String {
    if sortable {
        classes.sortable.clone()
    } else {
        String::new()
    }
}

fn row_class(selected: bool, classes: &DataTableClasses) -> String {
    if selected {
        classes.selected.clone()
    } else {
        String::new()
    }
}

fn column_width_style(width: Option<&str>) -> Option<String> {
    width.map(|value| format!("{WIDTH_STYLE_PREFIX}{value}"))
}

fn sort_indicator(sort_ascending: bool) -> &'static str {
    if sort_ascending {
        ASCENDING_INDICATOR
    } else {
        DESCENDING_INDICATOR
    }
}

fn is_row_activation_key(key: &Key) -> bool {
    matches!(key, Key::Enter) || matches!(key, Key::Character(value) if value == " ")
}

enum TableBodyItem<'a> {
    Group(&'a TableGroup),
    Row(usize, &'a TableRow),
}

/// Interleave groups with rows once, so every body row is one keyed sibling.
fn table_body_items<'a>(rows: &'a [TableRow], groups: &'a [TableGroup]) -> Vec<TableBodyItem<'a>> {
    let mut items = Vec::new();
    for group in groups.iter().filter(|group| group.start_row == 0) {
        items.push(TableBodyItem::Group(group));
    }
    for (index, row) in rows.iter().enumerate() {
        items.push(TableBodyItem::Row(index, row));
        for group in groups.iter().filter(|group| group.start_row == index.saturating_add(1)) {
            items.push(TableBodyItem::Group(group));
        }
    }
    items
}

fn empty_colspan(column_count: usize, row_numbers: bool) -> usize {
    column_count.saturating_add(if row_numbers { ROW_NUMBER_OFFSET } else { 0 })
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-table";
    const WIDTH_VALUE: &str = "10rem";
    const TWO_COLUMNS: usize = 2;
    const THREE_COLUMNS: usize = 3;

    #[test]
    fn table_container_classes_append_extra_class() {
        let classes = table_container_classes(&DataTableClasses::default(), EXTRA_CLASS);

        assert_eq!(classes, "met-table-container consumer-table");
    }

    #[test]
    fn table_classes_include_variant() {
        let classes = table_classes(&DataTableClasses::default(), TableVariant::Compact);

        assert_eq!(classes, "met-data-table met-table-compact");
    }

    #[test]
    fn empty_colspan_includes_row_number_column_when_enabled() {
        assert_eq!(empty_colspan(TWO_COLUMNS, true), THREE_COLUMNS);
    }

    #[test]
    fn empty_colspan_handles_zero_columns_without_row_numbers() {
        assert_eq!(empty_colspan(0, false), 0);
    }

    #[test]
    fn column_width_style_prefixes_width_value() {
        assert_eq!(column_width_style(Some(WIDTH_VALUE)), Some("width: 10rem".to_string()));
    }

    #[test]
    fn sort_indicator_matches_direction() {
        assert_eq!(sort_indicator(true), ASCENDING_INDICATOR);
        assert_eq!(sort_indicator(false), DESCENDING_INDICATOR);
    }

    fn column(key: &str) -> TableColumn {
        TableColumn {
            key: key.to_string(),
            label: key.to_string(),
            sortable: false,
            width: None,
            header: None,
            class: String::new(),
        }
    }

    fn row(id: &str, cells: &[&str]) -> TableRow {
        TableRow {
            id: id.to_string(),
            cells: cells.iter().map(|cell| TableCell::text(*cell)).collect(),
            selected: false,
            class: String::new(),
        }
    }

    fn group(id: &str, start_row: usize) -> TableGroup {
        TableGroup {
            id: id.to_string(),
            label: rsx! { span { "group" } },
            start_row,
            class: String::new(),
        }
    }

    #[test]
    fn valid_groups_and_rows_have_no_diagnostics() {
        let columns = vec![column("name")];
        let rows = vec![row("a", &["A"]), row("b", &["B"])];
        let groups = vec![group("day-one", 0), group("day-two", 1)];

        assert!(validate_data_table(&columns, &rows, &groups).is_empty());
    }

    #[test]
    fn duplicate_rows_and_cell_mismatches_are_reported() {
        let columns = vec![column("name"), column("status")];
        let rows = vec![row("a", &["A"]), row("a", &["B"])];
        let diagnostics = validate_data_table(&columns, &rows, &[]);

        assert_eq!(
            diagnostics,
            vec![
                DataTableDiagnostic::CellCountMismatch {
                    row: "a".to_string(),
                    expected: 2,
                    actual: 1,
                },
                DataTableDiagnostic::DuplicateRowId("a".to_string()),
                DataTableDiagnostic::CellCountMismatch {
                    row: "a".to_string(),
                    expected: 2,
                    actual: 1,
                },
            ]
        );
    }

    #[test]
    fn missing_and_duplicate_identities_are_reported() {
        let columns = vec![column("name"), column("")];
        let rows = vec![row("", &["A", "B"]), row("", &["C", "D"])];
        let groups = vec![group("", 0), group("", 1)];
        let diagnostics = validate_data_table(&columns, &rows, &groups);

        assert!(diagnostics.contains(&DataTableDiagnostic::EmptyColumnKey(1)));
        assert!(diagnostics.contains(&DataTableDiagnostic::EmptyRowId(0)));
        assert!(diagnostics.contains(&DataTableDiagnostic::EmptyRowId(1)));
        assert!(!diagnostics.contains(&DataTableDiagnostic::DuplicateRowId(String::new())));
        assert!(diagnostics.contains(&DataTableDiagnostic::EmptyGroupId(0)));
        assert!(diagnostics.contains(&DataTableDiagnostic::EmptyGroupId(1)));
        assert!(diagnostics.iter().all(|diagnostic| !diagnostic.message().is_empty()));
    }

    #[test]
    fn duplicate_column_keys_are_reported() {
        let columns = vec![column("name"), column("name")];
        let diagnostics = validate_data_table(&columns, &[], &[]);

        assert_eq!(
            diagnostics,
            vec![DataTableDiagnostic::DuplicateColumnKey("name".to_string())]
        );
    }

    #[test]
    fn duplicate_and_out_of_bounds_group_starts_are_reported() {
        let columns = vec![column("name")];
        let rows = vec![row("a", &["A"])];
        let groups = vec![group("g1", 0), group("g2", 0), group("g3", 9)];
        let diagnostics = validate_data_table(&columns, &rows, &groups);

        assert!(diagnostics.contains(&DataTableDiagnostic::DuplicateGroupStart("g2".to_string())));
        assert!(diagnostics.contains(&DataTableDiagnostic::GroupOutOfBounds {
            group: "g3".to_string(),
            start_row: 9,
        }));
    }

    #[test]
    fn rich_cells_preserve_supplied_content_and_class() {
        let cell = TableCell::rich(rsx! { a { href: "/run/1", "run" } }).with_class("run-cell");

        assert!(matches!(cell.content, TableCellContent::Rich(_)));
        assert_eq!(cell.class, "run-cell");
        assert!(matches!(TableCell::from("plain").content, TableCellContent::Text(_)));
    }

    #[test]
    fn row_replacement_and_reordering_keep_caller_identity() {
        let columns = vec![column("name"), column("status")];
        let mut rows = vec![row("run-1", &["run 1", "queued"]), row("run-2", &["run 2", "queued"])];
        let selected_id = "run-1";

        rows.reverse();
        rows[1].cells[1] = TableCell::text("synced v2");

        assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), vec!["run-2", "run-1"]);
        assert_eq!(
            rows.iter().find(|row| row.id == selected_id).map(|row| match &row.cells[1].content {
                TableCellContent::Text(value) => value.as_str(),
                TableCellContent::Rich(_) => "",
            }),
            Some("synced v2")
        );
        assert!(validate_data_table(&columns, &rows, &[]).is_empty());
    }

    #[test]
    fn keyboard_activation_is_enter_or_space_only() {
        assert!(is_row_activation_key(&Key::Enter));
        assert!(is_row_activation_key(&Key::Character(" ".into())));
        assert!(!is_row_activation_key(&Key::Character("x".into())));
        assert!(!is_row_activation_key(&Key::Escape));
        assert!(!is_row_activation_key(&Key::Tab));
    }

    #[test]
    fn body_items_interleave_groups_once_and_skip_out_of_bounds() {
        let rows = vec![row("a", &["A", "a"]), row("b", &["B", "b"])];
        let groups = vec![group("g0", 0), group("g1", 1), group("out", 9), group("g0b", 0)];
        let summary = table_body_items(&rows, &groups)
            .iter()
            .map(|item| match item {
                TableBodyItem::Group(group) => format!("G:{}", group.id),
                TableBodyItem::Row(index, row) => format!("R:{index}:{}", row.id),
            })
            .collect::<Vec<_>>()
            .join(",");

        assert_eq!(summary, "G:g0,G:g0b,R:0:a,G:g1,R:1:b");
    }
}
