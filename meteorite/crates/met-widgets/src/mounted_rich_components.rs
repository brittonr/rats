//! Closed mounted-browser fixtures for the production rich icon, status and
//! data-table components.
//!
//! The fixtures expose stable ids and bounded `data-*` facts only. They render
//! the real components with caller-owned state and never provide an automation
//! API or downstream effects.

use dioxus::prelude::*;

use crate::DataTable;
use crate::Icon;
use crate::IconName;
use crate::StatusBadge;
use crate::StatusVariant;
use crate::SvgContent;
use crate::SvgShape;
use crate::TableCell;
use crate::TableColumn;
use crate::TableGroup;
use crate::TableRow;

const RICH_ICON_FIXTURE_ID: &str = "mounted-rich-icon.meteorite.v1";
const DATA_TABLE_FIXTURE_ID: &str = "mounted-data-table.meteorite.v1";
const LONG_CELL_TEXT_CHARS: usize = 220;

fn reviewed_content() -> SvgContent {
    SvgContent::new("0 0 24 24", vec![
        SvgShape::path("M4 4h16v16H4z"),
        SvgShape::circle("12", "12", "3"),
        SvgShape::line("12", "2", "12", "6"),
    ])
    .with_fill("none")
    .with_stroke("currentColor")
}

/// Mounts multi-shape SVG, decoration/label and caller-status behavior.
#[component]
pub fn BrowserMountedRichIconFixture() -> Element {
    let mut quarantined_tone = use_signal(|| true);
    let content = reviewed_content();
    let incomplete = SvgContent::new("", vec![]);
    let tone = if quarantined_tone() {
        "kiln-outcome--quarantined"
    } else {
        "kiln-outcome--success"
    };

    rsx! {
        section {
            id: "mounted-rich-icon-runtime-fixture",
            "data-mounted-rich-icon-fixture": RICH_ICON_FIXTURE_ID,
            "data-mounted-rich-icon-ready": "true",
            "data-mounted-rich-icon-tone": tone,
            div { id: "rich-icon-inherited-color", style: "color: rgb(12, 34, 56);",
                Icon {
                    icon: IconName::Info,
                    content: content.clone(),
                    label: "Reviewed multi-shape mark",
                    testid: Some("rich-icon-labelled"),
                }
            }
            Icon {
                icon: IconName::Info,
                content: content.clone(),
                decorative: true,
                testid: Some("rich-icon-decorative"),
            }
            button {
                id: "rich-icon-control",
                "aria-label": "Run status",
                Icon { icon: IconName::Info, content: content.clone(), decorative: true }
                span { "Run status" }
            }
            StatusBadge {
                variant: StatusVariant::Idle,
                text: "Quarantined",
                tone_class: tone,
                description: "Caller-classified application outcome",
                live: true,
                icon: rsx! { span { "data-supplied-status-icon": "true", "◆" } },
                testid: Some("rich-icon-status"),
            }
            button {
                id: "rich-icon-tone-toggle",
                r#type: "button",
                onclick: move |_| quarantined_tone.toggle(),
                "Change caller tone"
            }
            Icon {
                icon: IconName::Info,
                content: incomplete.clone(),
                emoji_fallback: true,
                decorative: true,
                testid: Some("rich-icon-incomplete-emoji"),
            }
            Icon {
                icon: IconName::Info,
                content: incomplete,
                decorative: true,
                testid: Some("rich-icon-incomplete-svg"),
            }
            Icon {
                icon: IconName::Info,
                decorative: true,
                testid: Some("rich-icon-absent"),
            }
            Icon {
                icon: IconName::Info,
                label: "Absent content labelled icon",
                testid: Some("rich-icon-absent-labelled"),
            }
        }
    }
}

fn rich_columns() -> Vec<TableColumn> {
    vec![
        TableColumn {
            key: "run".into(),
            label: "Run".into(),
            sortable: true,
            width: None,
            header: Some(rsx! {
                span { "data-header-rich": "run",
                    Icon { icon: IconName::Search, decorative: true }
                    "Run"
                    a {
                        href: "/columns/run",
                        "data-header-link": "run",
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        event.prevent_default();
                    },
                        "docs"
                    }
                }
            }),
            class: "met-col-run".into(),
        },
        TableColumn {
            key: "status".into(),
            label: "Status".into(),
            sortable: false,
            width: Some("12rem".into()),
            header: Some(rsx! { strong { "data-header-rich": "status", "Status" } }),
            class: "met-col-status".into(),
        },
    ]
}

/// Mounts rich, grouped, numbered and diagnostic data tables.
#[component]
pub fn BrowserMountedDataTableFixture() -> Element {
    let mut reversed = use_signal(|| false);
    let mut version = use_signal(|| 1_u32);
    let mut selected = use_signal(|| "run-1".to_string());
    let mut row_clicks = use_signal(|| 0_usize);
    let mut row_activations = use_signal(|| 0_usize);
    let mut link_clicks = use_signal(|| 0_usize);
    let mut modified_clicks = use_signal(|| 0_usize);
    let mut button_clicks = use_signal(|| 0_usize);
    let mut sort_calls = use_signal(|| 0_usize);

    let link_cell = |row_id: &str| -> Element {
        let href = format!("/runs/{row_id}?copy=exact");
        let mut link_clicks = link_clicks;
        let mut modified_clicks = modified_clicks;
        rsx! {
            a {
                href: "{href}",
                "data-run-link": "{row_id}",
                onclick: move |event: MouseEvent| {
                    event.stop_propagation();
                    event.prevent_default();
                    if event.modifiers().ctrl() || event.modifiers().meta() {
                        modified_clicks += 1;
                    } else {
                        link_clicks += 1;
                    }
                },
                "{row_id}"
            }
        }
    };
    let button_cell = |row_id: &str| -> Element {
        let mut button_clicks = button_clicks;
        rsx! {
            button {
                r#type: "button",
                "data-run-button": "{row_id}",
                onclick: move |event: MouseEvent| {
                    event.stop_propagation();
                    button_clicks += 1;
                },
                "Edit"
            }
        }
    };
    let status_cell = |row_id: &str, version: u32| -> Element {
        rsx! {
            span { class: "met-table-rich-status", "data-status-version": "{version}",
                Icon { icon: IconName::Check, decorative: true }
                if row_id == "run-1" { "synced v{version}" } else { "queued" }
            }
        }
    };

    let mut rows = vec![
        TableRow {
            id: "run-1".into(),
            cells: vec![
                TableCell::rich(link_cell("run-1")),
                TableCell::rich(rsx! {
                    {status_cell("run-1", version())}
                    {button_cell("run-1")}
                }),
            ],
            selected: selected() == "run-1",
            class: "met-row-run-1".into(),
        },
        TableRow {
            id: "run-2".into(),
            cells: vec![
                TableCell::rich(link_cell("run-2")),
                TableCell::rich(rsx! {
                    {status_cell("run-2", version())}
                    {button_cell("run-2")}
                }),
            ],
            selected: selected() == "run-2",
            class: String::new(),
        },
    ];
    if reversed() {
        rows.reverse();
    }
    let order = if reversed() { "run-2,run-1" } else { "run-1,run-2" };
    let groups = vec![
        TableGroup {
            id: "day-1".into(),
            label: rsx! { span { "data-group-label": "day-1", "Monday" } },
            start_row: 0,
            class: String::new(),
        },
        TableGroup {
            id: "day-2".into(),
            label: rsx! { span { "data-group-label": "day-2", "Tuesday" } },
            start_row: 1,
            class: String::new(),
        },
    ];
    let diagnostics_rows = vec![
        TableRow {
            id: "dup".into(),
            cells: vec![TableCell::text("first"), TableCell::text("ok")],
            selected: false,
            class: String::new(),
        },
        TableRow {
            id: "dup".into(),
            cells: vec![TableCell::text("second"), TableCell::text("ok")],
            selected: false,
            class: String::new(),
        },
        TableRow {
            id: String::new(),
            cells: vec![TableCell::text("missing id")],
            selected: false,
            class: String::new(),
        },
    ];
    let diagnostics_groups = vec![
        TableGroup {
            id: "bad-out-of-bounds".into(),
            label: rsx! { span { "outside" } },
            start_row: 9,
            class: String::new(),
        },
        TableGroup {
            id: "bad-start".into(),
            label: rsx! { span { "start" } },
            start_row: 0,
            class: String::new(),
        },
        TableGroup {
            id: "bad-start-two".into(),
            label: rsx! { span { "start two" } },
            start_row: 0,
            class: String::new(),
        },
    ];
    let long_text = "long content segment ".repeat(LONG_CELL_TEXT_CHARS / 21 + 1);

    rsx! {
        section {
            id: "mounted-data-table-runtime-fixture",
            "data-mounted-data-table-fixture": DATA_TABLE_FIXTURE_ID,
            "data-mounted-data-table-ready": "true",
            "data-mounted-data-table-selected": selected(),
            "data-mounted-data-table-row-clicks": row_clicks(),
            "data-mounted-data-table-row-activations": row_activations(),
            "data-mounted-data-table-link-clicks": link_clicks(),
            "data-mounted-data-table-modified-clicks": modified_clicks(),
            "data-mounted-data-table-button-clicks": button_clicks(),
            "data-mounted-data-table-sort-calls": sort_calls(),
            "data-mounted-data-table-version": version(),
            "data-mounted-data-table-order": order,
            div { id: "mounted-data-table-primary", style: "width: 100%;",
                DataTable {
                    columns: rich_columns(),
                    rows,
                    groups,
                    row_numbers: true,
                    sort_by: "run".to_string(),
                    testid: Some("mounted-data-table-rich"),
                    on_sort: move |_| sort_calls += 1,
                    on_row_click: move |row_id| {
                        row_clicks += 1;
                        selected.set(row_id);
                    },
                    on_row_activate: move |row_id| {
                        row_activations += 1;
                        selected.set(row_id);
                    },
                }
            }
            button {
                id: "mounted-data-table-reorder",
                r#type: "button",
                "data-action": "reorder",
                onclick: move |_| reversed.toggle(),
                "Reorder rows"
            }
            button {
                id: "mounted-data-table-replace-cell",
                r#type: "button",
                "data-action": "replace-cell",
                onclick: move |_| version += 1,
                "Replace run cell"
            }
            div { id: "mounted-data-table-empty",
                DataTable {
                    columns: vec![
                        TableColumn { key: "name".into(), label: "Name".into(), sortable: false, width: None, header: None, class: String::new() },
                        TableColumn { key: "status".into(), label: "Status".into(), sortable: false, width: None, header: None, class: String::new() },
                    ],
                    rows: Vec::new(),
                    testid: Some("mounted-data-table-empty-state"),
                }
            }
            div { id: "mounted-data-table-long",
                DataTable {
                    columns: vec![
                        TableColumn { key: "name".into(), label: "Name".into(), sortable: false, width: None, header: None, class: String::new() },
                        TableColumn { key: "detail".into(), label: "Detail".into(), sortable: false, width: None, header: None, class: String::new() },
                    ],
                    rows: vec![TableRow {
                        id: "long".into(),
                        cells: vec![
                            TableCell::text("long content").with_class("met-cell-long"),
                            TableCell::text(long_text).with_class("met-cell-long-detail"),
                        ],
                        selected: false,
                        class: String::new(),
                    }],
                    testid: Some("mounted-data-table-long-content"),
                }
            }
            div { id: "mounted-data-table-diagnostics",
                DataTable {
                    columns: vec![
                        TableColumn { key: "name".into(), label: "Name".into(), sortable: false, width: None, header: None, class: String::new() },
                        TableColumn { key: "status".into(), label: "Status".into(), sortable: false, width: None, header: None, class: String::new() },
                    ],
                    rows: diagnostics_rows,
                    groups: diagnostics_groups,
                    testid: Some("mounted-data-table-diagnostics"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_long_text_exceeds_the_bound() {
        assert!(LONG_CELL_TEXT_CHARS > 200);
        assert_eq!("x".repeat(LONG_CELL_TEXT_CHARS).len(), LONG_CELL_TEXT_CHARS);
    }

    #[test]
    fn reviewed_content_declares_every_shape() {
        let content = reviewed_content();

        assert_eq!(content.shapes.len(), 3);
        assert_eq!(content.stroke.as_deref(), Some("currentColor"));
        assert!(content.is_complete());
    }
}
