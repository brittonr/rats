use rat_agenda::{AgendaItem, AgendaItemId, AgendaState, Date, Priority, Time};
use rat_datepicker::{
    CalendarGridState, RepeaterAction, RepeaterInputState, TimeInputState, calendar::CalDate,
    repeater::handle_repeater_action,
};
use rat_editor::Editor;
use rat_keymap::Keymap;
use rat_outline::OutlineState;
use rat_spreadsheet::{CellAddr, CellValue, SpreadsheetState};
use rat_table::DataTable;
use rat_tree::{NodeId, SimpleTree, TreeAction, TreeState as RatTreeState, default_keymap};
use rat_widgets::{
    GridItem, GridSelect, ScrollableList, SelectList, TextInput, TreeNode, TreeView, WidgetTheme,
};
use ratatui::style::{Color, Modifier, Style};

pub(super) fn default_theme() -> WidgetTheme {
    WidgetTheme {
        primary: Color::Rgb(100, 149, 237),
        secondary: Color::Rgb(144, 238, 144),
        success: Color::Rgb(80, 200, 120),
        warning: Color::Rgb(255, 193, 7),
        error: Color::Rgb(220, 53, 69),
        text: Color::Rgb(220, 220, 220),
        text_muted: Color::Rgb(140, 140, 140),
        text_disabled: Color::Rgb(80, 80, 80),
        border_focused: Color::Rgb(100, 149, 237),
        border_normal: Color::Rgb(60, 60, 60),
        background: Color::Reset,
    }
}

pub(super) fn build_scrollable() -> ScrollableList {
    ScrollableList::new(
        (1..=30)
            .map(|i| format!("  Item #{i:02} — sample list entry"))
            .collect(),
    )
    .with_highlight_symbol("▸ ")
    .with_highlight_style(
        Style::default()
            .fg(Color::Rgb(100, 149, 237))
            .add_modifier(Modifier::BOLD),
    )
    .with_normal_style(Style::default().fg(Color::Rgb(160, 160, 160)))
}

pub(super) fn build_text_input() -> TextInput {
    TextInput::new()
        .with_placeholder("Type something here...")
        .with_focused(true)
        .with_focused_border(Color::Rgb(100, 149, 237))
}

pub(super) fn build_select_list() -> SelectList {
    SelectList::new(
        "Pick a Color",
        vec![
            "Red".into(),
            "Green".into(),
            "Blue".into(),
            "Yellow".into(),
            "Magenta".into(),
            "Cyan".into(),
        ],
    )
}

pub(super) fn build_grid() -> GridSelect {
    let grid_items = vec![
        GridItem::new("Rose").with_color(Color::Rgb(255, 100, 100)),
        GridItem::new("Lime").with_color(Color::Rgb(100, 255, 100)),
        GridItem::new("Sky").with_color(Color::Rgb(100, 100, 255)),
        GridItem::new("Gold").with_color(Color::Rgb(255, 215, 0)),
        GridItem::new("Plum").with_color(Color::Rgb(180, 100, 200)),
        GridItem::new("Teal").with_color(Color::Rgb(0, 200, 180)),
        GridItem::new("Coral").with_color(Color::Rgb(255, 127, 80)),
        GridItem::new("Slate").with_color(Color::Rgb(112, 128, 144)),
        GridItem::new("Peach").with_color(Color::Rgb(255, 200, 160)),
    ];
    GridSelect::new("Color Palette", grid_items, 3)
}

pub(super) fn build_data_table() -> DataTable {
    DataTable::new(
        vec![
            "Name".into(),
            "Language".into(),
            "Stars".into(),
            "License".into(),
        ],
        vec![
            vec![
                "ratatui".into(),
                "Rust".into(),
                "12.4k".into(),
                "MIT".into(),
            ],
            vec![
                "crossterm".into(),
                "Rust".into(),
                "3.2k".into(),
                "MIT".into(),
            ],
            vec!["tui-rs".into(), "Rust".into(), "10.1k".into(), "MIT".into()],
            vec![
                "blessed".into(),
                "JavaScript".into(),
                "11.3k".into(),
                "MIT".into(),
            ],
            vec![
                "textual".into(),
                "Python".into(),
                "26.1k".into(),
                "MIT".into(),
            ],
            vec![
                "bubbletea".into(),
                "Go".into(),
                "28.9k".into(),
                "MIT".into(),
            ],
            vec!["charm".into(), "Go".into(), "17.5k".into(), "MIT".into()],
            vec!["ftxui".into(), "C++".into(), "7.8k".into(), "MIT".into()],
        ],
    )
}

fn set_sheet_cell(state: &mut SpreadsheetState, column: u64, row: u64, value: CellValue) {
    if let Ok(addr) = CellAddr::from_zero_based_u64(column, row) {
        state.grid.set(addr, value);
    }
}

pub(super) fn build_sheet_state() -> SpreadsheetState {
    let mut sheet_state = SpreadsheetState::from_zero_based_u64(8, 20).expect("test dimensions");
    let headers = ["Item", "Category", "Q1", "Q2", "Q3", "Q4", "Total", "Avg"];
    for (col, h) in (0_u64..).zip(headers.iter()) {
        set_sheet_cell(&mut sheet_state, col, 0, CellValue::Text(h.to_string()));
    }
    const SHEET_DISPLAY_ROW_OFFSET: u64 = 1;
    const SHEET_QUARTER_VALUE_COUNT: f64 = 4.0;
    let sample = [
        ("Widget A", "Hardware", 120.0, 135.0, 142.0, 158.0),
        ("Widget B", "Hardware", 85.0, 92.0, 88.0, 96.0),
        ("Service X", "Software", 200.0, 210.0, 225.0, 240.0),
        ("Service Y", "Software", 150.0, 148.0, 155.0, 162.0),
        ("Part C", "Hardware", 45.0, 50.0, 48.0, 52.0),
    ];
    for (r, (name, cat, q1, q2, q3, q4)) in (0_u64..).zip(sample.iter()) {
        let row = r.saturating_add(SHEET_DISPLAY_ROW_OFFSET);
        let sheet_row_label = row.saturating_add(SHEET_DISPLAY_ROW_OFFSET);
        set_sheet_cell(&mut sheet_state, 0, row, CellValue::Text(name.to_string()));
        set_sheet_cell(&mut sheet_state, 1, row, CellValue::Text(cat.to_string()));
        set_sheet_cell(&mut sheet_state, 2, row, CellValue::Number(*q1));
        set_sheet_cell(&mut sheet_state, 3, row, CellValue::Number(*q2));
        set_sheet_cell(&mut sheet_state, 4, row, CellValue::Number(*q3));
        set_sheet_cell(&mut sheet_state, 5, row, CellValue::Number(*q4));
        let total = q1 + q2 + q3 + q4;
        let average = total / SHEET_QUARTER_VALUE_COUNT;
        set_sheet_cell(
            &mut sheet_state,
            6,
            row,
            CellValue::Formula {
                expr: format!(
                    "C{sheet_row_label}+D{sheet_row_label}+E{sheet_row_label}+F{sheet_row_label}"
                ),
                cached: Box::new(CellValue::Number(total)),
            },
        );
        set_sheet_cell(
            &mut sheet_state,
            7,
            row,
            CellValue::Formula {
                expr: format!("G{sheet_row_label}/{SHEET_QUARTER_VALUE_COUNT}"),
                cached: Box::new(CellValue::Number(average)),
            },
        );
    }
    if let Ok(column) = rat_spreadsheet::ColumnIndex::try_from(0_u64) {
        sheet_state.set_col_width(column, 12);
    }
    if let Ok(column) = rat_spreadsheet::ColumnIndex::try_from(1_u64) {
        sheet_state.set_col_width(column, 10);
    }
    if let Ok(rows) = rat_spreadsheet::RowCount::try_from(1_u64) {
        sheet_state.frozen_rows = rows;
    }
    sheet_state
}

pub(super) fn build_editor() -> Editor {
    let mut editor = Editor::new();
    for c in
        "Hello from rat-editor!\nMulti-line editing works.\nTry arrow keys to navigate.".chars()
    {
        editor.insert_char(c);
    }
    editor
}

pub(super) fn build_tree_view() -> TreeView {
    let tree = vec![
        TreeNode {
            label: "src/".into(),
            id: "src".into(),
            depth: 0,
            expanded: true,
            children: vec![
                TreeNode {
                    label: "main.rs".into(),
                    id: "main".into(),
                    depth: 1,
                    expanded: false,
                    children: vec![],
                },
                TreeNode {
                    label: "lib.rs".into(),
                    id: "lib".into(),
                    depth: 1,
                    expanded: false,
                    children: vec![],
                },
                TreeNode {
                    label: "utils/".into(),
                    id: "utils".into(),
                    depth: 1,
                    expanded: true,
                    children: vec![TreeNode {
                        label: "helpers.rs".into(),
                        id: "helpers".into(),
                        depth: 2,
                        expanded: false,
                        children: vec![],
                    }],
                },
            ],
        },
        TreeNode {
            label: "Cargo.toml".into(),
            id: "cargo".into(),
            depth: 0,
            expanded: false,
            children: vec![],
        },
        TreeNode {
            label: "README.md".into(),
            id: "readme".into(),
            depth: 0,
            expanded: false,
            children: vec![],
        },
    ];
    let mut tree_view = TreeView::new("File Tree", tree);
    tree_view.model.visible = true;
    tree_view
}

pub(super) fn build_rat_tree() -> (SimpleTree, RatTreeState, Keymap<TreeAction, ()>) {
    let rat_tree_data = SimpleTree::new(vec![
        (NodeId::new(0), None, "src/".into()),
        (NodeId::new(1), Some(NodeId::new(0)), "main.rs".into()),
        (NodeId::new(2), Some(NodeId::new(0)), "lib.rs".into()),
        (NodeId::new(3), Some(NodeId::new(0)), "model/".into()),
        (NodeId::new(4), Some(NodeId::new(3)), "tree.rs".into()),
        (NodeId::new(5), Some(NodeId::new(3)), "state.rs".into()),
        (NodeId::new(6), Some(NodeId::new(0)), "render/".into()),
        (NodeId::new(7), Some(NodeId::new(6)), "widget.rs".into()),
        (NodeId::new(8), Some(NodeId::new(6)), "style.rs".into()),
        (NodeId::new(9), Some(NodeId::new(6)), "guides.rs".into()),
        (NodeId::new(10), None, "tests/".into()),
        (
            NodeId::new(11),
            Some(NodeId::new(10)),
            "model_test.rs".into(),
        ),
        (NodeId::new(12), Some(NodeId::new(10)), "nav_test.rs".into()),
        (
            NodeId::new(13),
            Some(NodeId::new(10)),
            "render_test.rs".into(),
        ),
        (NodeId::new(14), None, "Cargo.toml".into()),
        (NodeId::new(15), None, "README.md".into()),
        (NodeId::new(16), None, "LICENSE".into()),
    ]);
    let mut rat_tree_state = RatTreeState::new(&rat_tree_data);
    rat_tree_state.expanded.insert(NodeId::new(0));
    rat_tree_state.expanded.insert(NodeId::new(3));
    rat_tree_state.expanded.insert(NodeId::new(10));
    rat_tree_state.recompute(&rat_tree_data);
    let rat_tree_keymap = default_keymap();
    (rat_tree_data, rat_tree_state, rat_tree_keymap)
}

pub(super) fn build_outline_state() -> OutlineState {
    let mut outline_state = OutlineState::new();
    outline_state.load_text(
        "* TODO Project Alpha\nDesign the new widget system.\n\
         ** IN_PROGRESS [#A] Core engine :code:rust:\n\
         Implement the parser and state machine.\n\
         ** TODO [#B] Tests :test:\nWrite property-based tests.\n\
         *** TODO Unit tests\n*** TODO Integration tests\n\
         * DONE Project Beta :archived:\nShipped in v0.9.\n\
         ** DONE Documentation\n** DONE Release notes\n\
         * TODO Backlog\n- Review PRs\n- Update deps\n",
    );
    outline_state
}

struct ShowcaseAgendaSpec<'a> {
    id: &'a str,
    title: &'a str,
    status: &'a str,
    priority: Option<Priority>,
    tag: &'a str,
    scheduled: Date,
    deadline: Option<Date>,
    time_start: Option<(u8, u8)>,
    time_end: Option<(u8, u8)>,
}

fn showcase_agenda_item(spec: ShowcaseAgendaSpec<'_>) -> Option<AgendaItem> {
    let id = AgendaItemId::new(spec.id.into()).ok()?;
    let time_start = match spec.time_start {
        Some((hour, minute)) => Some(Time::new(hour, minute).ok()?),
        None => None,
    };
    let time_end = match spec.time_end {
        Some((hour, minute)) => Some(Time::new(hour, minute).ok()?),
        None => None,
    };
    Some(AgendaItem {
        id,
        title: spec.title.into(),
        status: Some(spec.status.into()),
        priority: spec.priority,
        tags: vec![spec.tag.into()],
        scheduled: Some(spec.scheduled),
        deadline: spec.deadline,
        time_start,
        time_end,
        source_file: None,
        source_line: None,
    })
}

pub(super) fn build_agenda() -> (AgendaState, Vec<AgendaItem>) {
    let today = Date::new(2026, 3, 26).expect("showcase date is valid");
    let agenda_items: Vec<AgendaItem> = [
        ShowcaseAgendaSpec {
            id: "1",
            title: "Team standup",
            status: "TODO",
            priority: Some(Priority::new_unchecked('A')),
            tag: "work",
            scheduled: today,
            deadline: None,
            time_start: Some((9, 30)),
            time_end: Some((9, 45)),
        },
        ShowcaseAgendaSpec {
            id: "2",
            title: "Code review",
            status: "TODO",
            priority: Some(Priority::new_unchecked('B')),
            tag: "work",
            scheduled: today,
            deadline: None,
            time_start: Some((14, 0)),
            time_end: None,
        },
        ShowcaseAgendaSpec {
            id: "3",
            title: "Write tests",
            status: "IN_PROGRESS",
            priority: None,
            tag: "code",
            scheduled: today,
            deadline: Some(today.add_days(2)),
            time_start: None,
            time_end: None,
        },
        ShowcaseAgendaSpec {
            id: "4",
            title: "Grocery shopping",
            status: "TODO",
            priority: Some(Priority::new_unchecked('C')),
            tag: "personal",
            scheduled: today.next_day(),
            deadline: None,
            time_start: Some((18, 0)),
            time_end: None,
        },
        ShowcaseAgendaSpec {
            id: "5",
            title: "Dentist appointment",
            status: "TODO",
            priority: Some(Priority::new_unchecked('A')),
            tag: "personal",
            scheduled: today.add_days(3),
            deadline: None,
            time_start: Some((10, 0)),
            time_end: Some((11, 0)),
        },
    ]
    .into_iter()
    .filter_map(showcase_agenda_item)
    .collect();
    let mut agenda_state = AgendaState::new(today);
    agenda_state
        .refresh(&agenda_items)
        .expect("showcase agenda range is valid");
    (agenda_state, agenda_items)
}

pub(super) fn build_datepicker() -> (CalendarGridState, TimeInputState, RepeaterInputState) {
    let cal_today = CalDate::new(2026, 3, 26).expect("showcase date is valid");
    let calendar_state = CalendarGridState::new(cal_today);
    let time_state = TimeInputState::new(14, 30).expect("showcase time is valid");
    let mut repeater_state = RepeaterInputState::new();
    handle_repeater_action(&mut repeater_state, RepeaterAction::Toggle);
    handle_repeater_action(&mut repeater_state, RepeaterAction::IncrementCount);
    (calendar_state, time_state, repeater_state)
}
