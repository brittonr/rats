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
const EMPTY_MESSAGE: &str = "No data available";
const WIDTH_STYLE_PREFIX: &str = "width: ";
const ROW_NUMBER_OFFSET: usize = 1;
const ASCENDING_INDICATOR: &str = "▲";
const DESCENDING_INDICATOR: &str = "▼";

#[derive(Clone, PartialEq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub sortable: bool,
    pub width: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<String>,
    pub selected: bool,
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
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DataTableProps {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    #[props(default)]
    pub sort_by: String,
    #[props(default = true)]
    pub sort_ascending: bool,
    #[props(default)]
    pub on_sort: Option<EventHandler<String>>,
    #[props(default)]
    pub on_row_click: Option<EventHandler<String>>,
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
}

#[component]
pub fn DataTable(props: DataTableProps) -> Element {
    let container_class = table_container_classes(&props.classes, &props.class);
    let table_class = table_classes(&props.classes, props.variant);
    let empty_colspan = empty_colspan(props.columns.len(), props.row_numbers);

    rsx! {
        div {
            class: "{container_class}",
            "data-testid": props.testid.unwrap_or_default(),
            table { class: "{table_class}",
                thead { tr {
                    if props.row_numbers {
                        th { class: "{props.classes.row_number_header}", "#" }
                    }
                    for column in props.columns.iter() {
                        {
                            let column_key = column.key.clone();
                            let sortable = column.sortable;
                            let on_sort = props.on_sort;
                            rsx! {
                                th {
                                    key: "{column.key}",
                                    class: header_class(sortable, &props.classes),
                                    style: column_width_style(column.width.as_deref()),
                                    onclick: move |_| {
                                        if sortable {
                                            if let Some(handler) = &on_sort {
                                                handler.call(column_key.clone());
                                            }
                                        }
                                    },
                                    span { class: "{props.classes.column_label}", {column.label.clone()} }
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
                    for (index, row) in props.rows.iter().enumerate() {
                        {
                            let row_id = row.id.clone();
                            let on_row_click = props.on_row_click;
                            rsx! {
                                tr {
                                    key: "{row.id}",
                                    class: row_class(row.selected, &props.classes),
                                    onclick: move |_| {
                                        if let Some(handler) = &on_row_click {
                                            handler.call(row_id.clone());
                                        }
                                    },
                                    if props.row_numbers {
                                        td { class: "{props.classes.row_number}", "{index.saturating_add(ROW_NUMBER_OFFSET)}" }
                                    }
                                    for (col_index, cell) in row.cells.iter().enumerate() {
                                        td { key: "{row.id}-{col_index}", {cell.clone()} }
                                    }
                                }
                            }
                        }
                    }
                    if props.rows.is_empty() {
                        tr { td { colspan: empty_colspan, class: "{props.classes.empty}", {EMPTY_MESSAGE} } }
                    }
                }
            }
        }
    }
}

fn table_container_classes(classes: &DataTableClasses, extra_class: &str) -> String {
    join_classes(&[&classes.container, extra_class])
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
}
