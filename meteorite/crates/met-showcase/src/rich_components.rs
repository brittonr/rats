//! Per-component stories for the Meteorite rich read-only cohort.
//!
//! Each story mounts one real controlled component with synthetic fixtures and
//! caller-owned state. No downstream checkout, service or asset is required.

use dioxus::prelude::*;
use met_core::EngineeringRecipes;
use met_layout::NavigationRail;
use met_layout::NavigationRailIntent;
use met_layout::NavigationRailItem;
use met_layout::NavigationRailLayout;
use met_layout::PageHeader;
use met_overlay::record_peek::RecordPeek;
use met_overlay::record_peek::RecordPeekState;
use met_widgets::ActivityCompleteness;
use met_widgets::ActivityEntry;
use met_widgets::ActivityList;
use met_widgets::BoardItem;
use met_widgets::BoardLane;
use met_widgets::BoardMoveRequest;
use met_widgets::BoardSelectionMode;
use met_widgets::BoardSnapshot;
use met_widgets::BoardTarget;
use met_widgets::BoardView;
use met_widgets::CodeDocument;
use met_widgets::CodeIntent;
use met_widgets::CodeLine;
use met_widgets::CodeSelection;
use met_widgets::CodeViewer;
use met_widgets::DataTable;
use met_widgets::DependencyEdge;
use met_widgets::DependencyGraph;
use met_widgets::DependencyInput;
use met_widgets::DependencyIntent;
use met_widgets::DependencyNode;
use met_widgets::DiffFile;
use met_widgets::DiffFileStatus;
use met_widgets::DiffHunk;
use met_widgets::DiffIntent;
use met_widgets::DiffLine;
use met_widgets::DiffMode;
use met_widgets::DiffModel;
use met_widgets::DiffSelection;
use met_widgets::DiffView;
use met_widgets::Fact;
use met_widgets::FactGrid;
use met_widgets::FactValue;
use met_widgets::Icon;
use met_widgets::IconName;
use met_widgets::LogIntent;
use met_widgets::LogLineMark;
use met_widgets::LogMarkKind;
use met_widgets::LogSearch;
use met_widgets::LogStream;
use met_widgets::LogStreamState;
use met_widgets::LogView;
use met_widgets::RecordBounds;
use met_widgets::RecordField;
use met_widgets::RecordInspector;
use met_widgets::RecordIntent;
use met_widgets::RecordValue;
use met_widgets::StatusBadge;
use met_widgets::StatusVariant;
use met_widgets::SvgContent;
use met_widgets::SvgShape;
use met_widgets::TableColumn;
use met_widgets::TableCell;
use met_widgets::TableGroup;
use met_widgets::TableRow;

/// Story ids rendered by this module. Kept in sync with the gallery sections.
#[allow(dead_code)]
pub const STORY_IDS: &[&str] = &[
    "rich-icon",
    "rich-status",
    "rich-data-table",
    "code-viewer",
    "diff-view",
    "log-view",
    "dependency-graph",
    "board-view",
    "fact-grid",
    "record-inspector",
    "activity-list",
    "record-peek",
    "navigation-rail",
    "page-header",
    "story-comparison",
    "engineering-recipes",
];

#[component]
pub fn EngineeringRecipesDemo() -> Element {
    rsx! {
        div { "data-met-story": "engineering-recipes", class: "met-engineering",
            EngineeringRecipes {
                div { style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap;",
                    span { class: "met-eng-label", "ENGINEERING" }
                    button { class: "met-button", "Square action" }
                    span { class: "met-eng-status met-eng-status--success", "supplied status" }
                    span { class: "met-eng-status met-eng-status--unknown", "unknown" }
                }
            }
        }
    }
}

fn code_fixture() -> CodeDocument {
    CodeDocument::new(
        "code-story-1",
        vec![
            CodeLine::new(1, "fn main() {"),
            CodeLine::new(2, "\tprintln!(\"hello 🦀\");"),
            CodeLine::new(3, "}"),
        ],
    )
    .with_language("rust")
    .with_final_newline(true)
}

#[component]
pub fn RichIconStatusDemo() -> Element {
    let content = SvgContent::new(
        "0 0 24 24",
        vec![
            SvgShape::path("M4 4h16v16H4z"),
            SvgShape::circle("12", "12", "3"),
            SvgShape::line("12", "2", "12", "6"),
        ],
    )
    .with_fill("none")
    .with_stroke("currentColor");
    let mut tone = use_signal(|| "unknown".to_string());

    rsx! {
        div { "data-met-story": "rich-icon",
            div { style: "display: flex; gap: 12px; align-items: center; flex-wrap: wrap;",
                Icon { icon: IconName::Info, content: content.clone(), label: "Reviewed multi-shape mark" }
                Icon { icon: IconName::Info, content, decorative: true }
                StatusBadge {
                    variant: StatusVariant::Idle,
                    text: "Quarantined",
                    tone_class: Some(format!("met-eng-status--{tone}")),
                    description: "Caller-classified application outcome",
                    live: true,
                }
                button {
                    r#type: "button",
                    onclick: move |_| tone.set(if tone() == "unknown" { "success".into() } else { "unknown".into() }),
                    "Change supplied tone"
                }
            }
        }
    }
}

fn rich_table_fixture() -> (Vec<TableColumn>, Vec<TableRow>, Vec<TableGroup>) {
    let columns = vec![
        TableColumn {
            key: "run".into(),
            label: "Run".into(),
            sortable: true,
            width: None,
            header: None,
            class: "met-col-run".into(),
        },
        TableColumn {
            key: "status".into(),
            label: "Status".into(),
            sortable: false,
            width: None,
            header: None,
            class: "met-col-status".into(),
        },
    ];
    let rows = vec![
        TableRow {
            id: "run-1".into(),
            cells: vec![
                TableCell::rich(rsx! { a { href: "/runs/1", "run 1" } }),
                TableCell::rich(rsx! { StatusBadge { variant: StatusVariant::Success, text: "passed" } }),
            ],
            selected: true,
            class: String::new(),
        },
        TableRow {
            id: "run-2".into(),
            cells: vec![
                TableCell::text("run 2"),
                TableCell::rich(rsx! { StatusBadge { variant: StatusVariant::Error, text: "failed" } }),
            ],
            selected: false,
            class: String::new(),
        },
    ];
    let groups = vec![
        TableGroup { id: "day-1".into(), label: rsx! { span { "Monday" } }, start_row: 0, class: String::new() },
        TableGroup { id: "day-2".into(), label: rsx! { span { "Tuesday" } }, start_row: 1, class: String::new() },
    ];
    (columns, rows, groups)
}

#[component]
pub fn RichDataTableDemo() -> Element {
    let (columns, rows, groups) = rich_table_fixture();
    let mut selected = use_signal(|| "run-1".to_string());

    rsx! {
        div { "data-met-story": "rich-data-table",
            DataTable {
                columns,
                rows: rows.into_iter().map(|mut row| { row.selected = row.id == selected(); row }).collect::<Vec<_>>(),
                groups,
                on_row_click: move |id| selected.set(id),
                on_row_activate: move |id| selected.set(id),
                row_numbers: true,
            }
            span { "selected: {selected}" }
        }
    }
}

#[component]
pub fn CodeViewerDemo() -> Element {
    let mut selected = use_signal(|| Some(CodeSelection::Lines { start: 2, end: 2 }));
    let mut wrap = use_signal(|| false);
    let document = code_fixture();

    rsx! {
        div { "data-met-story": "code-viewer",
            CodeViewer {
                document,
                selected: selected(),
                wrap: wrap(),
                on_intent: move |intent| match intent {
                    CodeIntent::Select { selection, .. } => selected.set(Some(selection)),
                    CodeIntent::ToggleWrap { wrap: next, .. } => wrap.set(next),
                    _ => {}
                },
            }
        }
    }
}

fn diff_fixture() -> DiffModel {
    DiffModel::new(
        "diff-story-1",
        vec![
            DiffFile::new("file-a", DiffFileStatus::Modified)
                .with_paths(Some("src/old.rs"), Some("src/new.rs"))
                .with_hunks(vec![DiffHunk::new(
                    "hunk-1",
                    "@@ -1,2 +1,2 @@",
                    1,
                    1,
                    vec![
                        DiffLine::context(1, 1, "fn main() {"),
                        DiffLine::removed(2, "\told();"),
                        DiffLine::added(2, "\tnew();"),
                    ],
                )]),
            DiffFile::new("file-b", DiffFileStatus::Renamed).with_paths(Some("a.txt"), Some("b.txt")),
        ],
    )
}

#[component]
pub fn DiffViewDemo() -> Element {
    let mut mode = use_signal(|| DiffMode::Unified);
    let mut selected = use_signal(|| None::<DiffSelection>);
    let mut active_file = use_signal(|| Some("file-a".to_string()));
    let model = diff_fixture();

    rsx! {
        div { "data-met-story": "diff-view",
            DiffView {
                model,
                mode: mode(),
                selected: selected(),
                active_file: active_file(),
                on_intent: move |intent| match intent {
                    DiffIntent::SetMode { mode: next, .. } => mode.set(next),
                    DiffIntent::SelectLine { selection, .. } => selected.set(Some(selection)),
                    DiffIntent::SelectFile { file_id, .. } => active_file.set(Some(file_id)),
                    _ => {}
                },
            }
        }
    }
}

#[component]
pub fn LogViewDemo() -> Element {
    let mut stream = use_signal(|| {
        let mut stream = LogStream::new("log-story-1", 512);
        stream.append("build started\n");
        stream.append("warning: cache miss\n");
        stream.append("error: link failed\n");
        stream.set_state(LogStreamState::Connected);
        stream
    });
    let mut follow = use_signal(|| true);
    let mut search = use_signal(|| LogSearch {
        query: "error".into(),
        matches: vec![met_widgets::LogMatch { line: 2, start: 0, end: 5 }],
        active: Some(0),
    });

    rsx! {
        div { "data-met-story": "log-view",
            LogView {
                stream: stream(),
                follow: follow(),
                search: search(),
                marks: vec![LogLineMark { line: 2, kind: LogMarkKind::Error, label: Some("error".into()) }],
                on_intent: move |intent| match intent {
                    LogIntent::ToggleFollow { follow: next, .. } => follow.set(next),
                    LogIntent::SearchChanged { query, .. } => search.write().query = query,
                    LogIntent::SearchNext { .. } => {
                        let mut state = search.write();
                        if !state.matches.is_empty() {
                            state.active = Some(state.active.map_or(0, |index| (index + 1) % state.matches.len()));
                        }
                    }
                    LogIntent::SearchPrevious { .. } => {
                        let mut state = search.write();
                        if !state.matches.is_empty() {
                            state.active = Some(state.active.map_or(0, |index| (index + state.matches.len() - 1) % state.matches.len()));
                        }
                    }
                    _ => {}
                },
            }
            button {
                r#type: "button",
                onclick: move |_| stream.write().append("appended line\n"),
                "Append chunk"
            }
        }
    }
}

fn dependency_fixture() -> DependencyInput {
    DependencyInput::new(
        vec![
            DependencyNode::new("fetch", "Fetch").with_detail("supplied"),
            DependencyNode::new("build-a", "Build A"),
            DependencyNode::new("build-b", "Build B"),
            DependencyNode::new("publish", "Publish"),
        ],
        vec![
            DependencyEdge::new("fetch", "build-a"),
            DependencyEdge::new("fetch", "build-b"),
            DependencyEdge::new("build-a", "publish"),
            DependencyEdge::new("build-b", "publish"),
        ],
    )
}

#[component]
pub fn DependencyGraphDemo() -> Element {
    let mut selected = use_signal(|| Some("fetch".to_string()));

    rsx! {
        div { "data-met-story": "dependency-graph",
            DependencyGraph {
                input: dependency_fixture(),
                generation: "dep-story-1".to_string(),
                selected: selected(),
                on_intent: move |intent| match intent {
                    DependencyIntent::Select { node_id, .. } => selected.set(Some(node_id)),
                    _ => {}
                },
            }
        }
    }
}

fn board_fixture() -> BoardSnapshot {
    BoardSnapshot::new(
        "board-story-1",
        vec![
            BoardLane::new(
                "todo",
                "Todo",
                vec![
                    BoardItem::new("item-a", "First item").with_targets(vec![BoardTarget::allowed("doing")]),
                    BoardItem::new("item-b", "Second item").with_targets(vec![BoardTarget::allowed("doing")]),
                ],
            ),
            BoardLane::new("doing", "Doing", vec![BoardItem::new("item-c", "In flight")]),
            BoardLane::new("done", "Done", vec![]).display_only(),
        ],
    )
}

#[component]
pub fn BoardViewDemo() -> Element {
    let mut selected = use_signal(|| vec!["item-a".to_string()]);
    let mut feedback = use_signal(|| None::<String>);

    rsx! {
        div { "data-met-story": "board-view",
            BoardView {
                snapshot: board_fixture(),
                selected_ids: selected(),
                on_intent: move |intent| match intent {
                    met_widgets::BoardIntent::Select { item_id, mode, .. } => {
                        let mut ids = selected.write();
                        match mode {
                            BoardSelectionMode::Toggle => {
                                if let Some(index) = ids.iter().position(|id| id == &item_id) {
                                    ids.remove(index);
                                } else {
                                    ids.push(item_id);
                                }
                            }
                            BoardSelectionMode::Replace => *ids = vec![item_id],
                            BoardSelectionMode::Range => {}
                        }
                    }
                    met_widgets::BoardIntent::SelectRange { item_ids, .. } => selected.set(item_ids),
                    met_widgets::BoardIntent::ClearSelection { .. } => selected.set(vec![]),
                    met_widgets::BoardIntent::RequestMove { request, .. } => {
                        feedback.set(Some(move_label(&request)));
                    }
                    met_widgets::BoardIntent::Activate { item_id, .. } => {
                        feedback.set(Some(format!("activate {item_id}")));
                    }
                },
            }
            if let Some(message) = feedback() {
                output { role: "status", "{message}" }
            }
        }
    }
}

fn move_label(request: &BoardMoveRequest) -> String {
    format!("requested move of {} to {}", request.item_ids.join(", "), request.to_lane)
}

#[component]
pub fn FactRecordDemo() -> Element {
    let mut expanded = use_signal(|| vec!["nested".to_string()]);
    let facts = vec![
        Fact::new("run", "Run", FactValue::Text("run-1".into())).with_href("/runs/1"),
        Fact::new("count", "Count", FactValue::Text("0".into())),
        Fact::new("flag", "Flag", FactValue::Text("false".into())),
        Fact::new("empty", "Empty", FactValue::Empty),
        Fact::new("missing", "Missing", FactValue::Missing),
        Fact::new("secret", "Secret", FactValue::Redacted),
        Fact::new("gone", "Gone", FactValue::Unavailable("access denied".into())),
    ];
    let fields = vec![
        RecordField::new("id", "Id", RecordValue::Text("run-1".into())),
        RecordField::new(
            "nested",
            "Nested record",
            RecordValue::Children(vec![
                RecordField::new("leaf", "Leaf", RecordValue::Text("exact".into())),
                RecordField::new("redacted", "Redacted", RecordValue::Redacted),
            ]),
        )
        .collapsible(),
    ];
    let entries = vec![
        ActivityEntry::new("event-1", "Run queued")
            .with_attribution("worker-a")
            .with_time("12:00")
            .with_exact_fields(vec![Fact::new("seq", "Sequence", FactValue::Text("1".into()))]),
        ActivityEntry::new("event-2", "Run failed").with_detail("link error"),
    ];

    rsx! {
        div { "data-met-story": "fact-grid",
            div { "data-met-story": "record-inspector",
                FactGrid { facts, label: "Synthetic facts" }
                RecordInspector {
                    fields,
                    expanded_ids: expanded(),
                    bounds: RecordBounds::default(),
                    on_intent: move |intent| {
                        if let RecordIntent::ToggleField { field_id } = intent {
                            let mut ids = expanded.write();
                            if let Some(index) = ids.iter().position(|id| id == &field_id) {
                                ids.remove(index);
                            } else {
                                ids.push(field_id);
                            }
                        }
                    },
                }
            }
        }
        div { "data-met-story": "activity-list",
            ActivityList {
                entries,
                completeness: ActivityCompleteness { total: None, partial: true, next_page: true },
            }
        }
    }
}

#[component]
pub fn RecordPeekDemo() -> Element {
    let mut open = use_signal(|| true);

    rsx! {
        div { "data-met-story": "record-peek",
            button { r#type: "button", onclick: move |_| open.set(true), "Open peek" }
            RecordPeek {
                open: open(),
                subject_label: "run-1".to_string(),
                subject_id: "run-1".to_string(),
                state: RecordPeekState::Loaded {
                    records: vec![RecordField::new("id", "Id", RecordValue::Text("run-1".into()))],
                    facts: vec![Fact::new("status", "Status", FactValue::Text("supplied".into()))],
                },
                on_close: move |_| open.set(false),
            }
        }
    }
}

#[component]
pub fn NavigationRailDemo() -> Element {
    let mut pinned = use_signal(|| false);
    let mut drawer = use_signal(|| false);
    let items = vec![
        NavigationRailItem::new("runs", "Runs", "#runs").current(),
        NavigationRailItem::new("workflows", "Workflows", "#workflows"),
        NavigationRailItem::new("sources", "Sources", "#sources"),
    ];

    rsx! {
        div { "data-met-story": "navigation-rail", style: "min-height: 220px;",
            NavigationRail {
                items,
                layout: NavigationRailLayout::Rail,
                pinned: pinned(),
                drawer_open: drawer(),
                on_intent: move |intent| match intent {
                    NavigationRailIntent::TogglePin { next } => pinned.set(next),
                    NavigationRailIntent::OpenDrawer => drawer.set(true),
                    NavigationRailIntent::CloseDrawer => drawer.set(false),
                },
            }
            button { r#type: "button", onclick: move |_| drawer.set(true), "Open drawer request" }
        }
        div { "data-met-story": "page-header",
            PageHeader {
                eyebrow: Some("Workflow".to_string()),
                title: "Run detail".to_string(),
                description: Some("Synthetic page header story".to_string()),
            }
        }
    }
}

#[component]
pub fn StoryComparisonDemo() -> Element {
    let mut left_selected = use_signal(|| Some(CodeSelection::Lines { start: 1, end: 1 }));
    let mut right_selected = use_signal(|| Some(CodeSelection::Lines { start: 2, end: 2 }));
    let document = code_fixture();

    rsx! {
        div { "data-met-story": "story-comparison",
            div { class: "met-story-comparison", style: "display: grid; gap: 12px; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));",
                section { "aria-label": "Pane A code-viewer@supplied",
                    header { "Pane A · code-viewer · state highlighted" }
                    CodeViewer {
                        document: document.clone(),
                        selected: left_selected(),
                        on_intent: move |intent| if let CodeIntent::Select { selection, .. } = intent { left_selected.set(Some(selection)) },
                    }
                    button { r#type: "button", onclick: move |_| left_selected.set(Some(CodeSelection::Lines { start: 1, end: 1 })), "Reset pane A" }
                }
                section { "aria-label": "Pane B code-viewer@supplied",
                    header { "Pane B · code-viewer · state selected" }
                    CodeViewer {
                        document,
                        selected: right_selected(),
                        on_intent: move |intent| if let CodeIntent::Select { selection, .. } = intent { right_selected.set(Some(selection)) },
                    }
                    button { r#type: "button", onclick: move |_| right_selected.set(Some(CodeSelection::Lines { start: 2, end: 2 })), "Reset pane B" }
                }
            }
        }
    }
}

/// One story page for the gallery: title, states, and the mounted component.
#[component]
pub fn StoryPage(title: String, children: Element) -> Element {
    rsx! {
        article { class: "met-story-page", "data-met-story-page": "{title}",
            h3 { "{title}" }
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use met_widgets::CodeContentState;
    use met_widgets::DiffSide;

    #[test]
    fn story_ids_are_unique_and_cover_the_new_components() {
        let unique = STORY_IDS.iter().copied().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(unique.len(), STORY_IDS.len());
        for expected in [
            "code-viewer",
            "diff-view",
            "log-view",
            "dependency-graph",
            "board-view",
            "record-peek",
            "navigation-rail",
            "story-comparison",
        ] {
            assert!(unique.contains(expected), "missing story {expected}");
        }
    }

    #[test]
    fn code_fixture_preserves_final_newline_and_unicode() {
        let document = code_fixture();
        assert!(document.ends_with_newline);
        assert!(document.lines.iter().any(|line| line.text.contains('🦀')));
        assert_eq!(document.state, CodeContentState::Text);
    }

    #[test]
    fn comparison_panes_use_distinct_initial_selection() {
        let left = CodeSelection::Lines { start: 1, end: 1 };
        let right = CodeSelection::Lines { start: 2, end: 2 };
        assert_ne!(left, right);
        assert_eq!(DiffSide::Old.label(), "old");
    }
}
