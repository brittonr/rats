use ratcore::terminal_ide_kit::{IdeAdapterSet, IdeIssueCode};

use crate::App;
use crate::application::{KeyCode, KeyModifiers};
use crate::tab_shell;
use crate::terminal_ide::fixtures::{
    app_catalog_input, build_terminal_ide_showcase_model, terminal_ide_showcase_config,
};
use crate::terminal_ide::model::{
    TERMINAL_IDE_DISABLED_ACTION, TERMINAL_IDE_DISABLED_COMMAND_PREFIX,
    TERMINAL_IDE_DISABLED_REASON, TERMINAL_IDE_FALLBACK_STATUS, TERMINAL_IDE_OPEN_ACTION,
    TERMINAL_IDE_OPENED_PROJECT_PREFIX, TERMINAL_IDE_PALETTE_ACTION, TERMINAL_IDE_PALETTE_CHAR,
    TERMINAL_IDE_PREVIEW_HIDDEN_STATUS, TERMINAL_IDE_PROJECT_TESTS_ID, TERMINAL_IDE_READY_STATUS,
    TERMINAL_IDE_SAVE_ACTION, TerminalIdeDiffKind, TerminalIdeInteraction, TerminalIdePanel,
    TerminalIdeShowcaseModel, TerminalIdeShowcaseState, apply_terminal_ide_action,
    terminal_ide_action_index, terminal_ide_key_interaction,
};

const TERMINAL_IDE_TEST_WIDTH: u16 = 120;
const TERMINAL_IDE_TEST_HEIGHT: u16 = 36;

fn terminal_ide_test_model() -> TerminalIdeShowcaseModel {
    build_terminal_ide_showcase_model(
        terminal_ide_showcase_config(TERMINAL_IDE_TEST_WIDTH, TERMINAL_IDE_TEST_HEIGHT),
        IdeAdapterSet::all_available(),
    )
}

#[test]
fn terminal_ide_showcase_model_uses_complete_adapters() {
    let model = build_terminal_ide_showcase_model(
        terminal_ide_showcase_config(TERMINAL_IDE_TEST_WIDTH, TERMINAL_IDE_TEST_HEIGHT),
        IdeAdapterSet::all_available(),
    );

    assert!(model.shell.is_valid());
    assert_eq!(model.status_label(), TERMINAL_IDE_READY_STATUS);
    assert!(
        model
            .project_entries
            .iter()
            .any(|(_, _, label)| label == "src/main.rs")
    );
    assert!(
        model
            .shell
            .commands
            .palette
            .iter()
            .any(|item| item.action_id == TERMINAL_IDE_OPEN_ACTION)
    );
    assert!(
        model
            .diff_lines
            .iter()
            .any(|line| line.kind == TerminalIdeDiffKind::Added)
    );
}

#[test]
fn terminal_ide_showcase_model_reports_missing_adapters() {
    let adapters = IdeAdapterSet {
        project_tree: false,
        buffers: true,
        diagnostics: false,
        preview: true,
        tasks: true,
    };
    let model = build_terminal_ide_showcase_model(
        terminal_ide_showcase_config(TERMINAL_IDE_TEST_WIDTH, TERMINAL_IDE_TEST_HEIGHT),
        adapters,
    );

    assert!(!model.shell.is_valid());
    assert_eq!(model.status_label(), TERMINAL_IDE_FALLBACK_STATUS);
    assert!(model.has_issue(IdeIssueCode::MissingAdapter));
}

#[test]
fn tree_navigation_stays_local_while_rename_uses_catalog_dispatch() {
    let mut app = App::new();
    app.switch_tab(7);
    let before = app.rat_tree_state.cursor;
    let down = ratcore::action_registry::LogicalKeystroke::try_new(
        ratcore::action_registry::LogicalKey::ArrowDown,
        Vec::new(),
    )
    .expect("down stroke");
    app.handle_tree_key(&down);
    assert_ne!(app.rat_tree_state.cursor, before);

    app.terminal_ide_state.task_status.clear();
    let rename = ratcore::action_registry::LogicalKeystroke::try_new(
        ratcore::action_registry::LogicalKey::Function(2),
        Vec::new(),
    )
    .expect("rename stroke");
    app.handle_key(
        KeyCode::F(2),
        KeyModifiers::empty(),
        &rename,
        std::time::Instant::now(),
    );
    assert_eq!(app.terminal_ide_state.task_status, "tree rename requested");
}

#[test]
fn two_stroke_workspace_save_rebinding_retires_the_old_chord() {
    let mut app = App::new();
    let binding = app
        .catalog_input
        .catalog()
        .bindings()
        .iter()
        .find(|binding| binding.action_id.as_str() == TERMINAL_IDE_SAVE_ACTION)
        .expect("save binding")
        .id
        .clone();
    let outcome = app.catalog_input.rebind(
        &binding,
        ratcore::action_registry::parse_key_sequence("g s").expect("two-stroke sequence"),
    );
    assert!(outcome.accepted, "{:?}", outcome.diagnostics);

    let observed_at = std::time::Instant::now();
    let old = ratcore::action_registry::parse_logical_stroke("Ctrl+s").expect("old chord");
    app.terminal_ide_state.task_status.clear();
    app.handle_key(KeyCode::Char('s'), KeyModifiers::CONTROL, &old, observed_at);
    assert_eq!(app.terminal_ide_state.task_status, "");

    let g = ratcore::action_registry::parse_logical_stroke("g").expect("g stroke");
    app.handle_key(KeyCode::Char('g'), KeyModifiers::empty(), &g, observed_at);
    assert_eq!(app.terminal_ide_state.task_status, "");

    let s = ratcore::action_registry::parse_logical_stroke("s").expect("s stroke");
    app.handle_key(KeyCode::Char('s'), KeyModifiers::empty(), &s, observed_at);
    assert_eq!(app.terminal_ide_state.task_status, "workspace saved");
}

#[test]
fn terminal_ide_reducer_navigates_project_and_toggles_preview() {
    let model = terminal_ide_test_model();
    let state = TerminalIdeShowcaseState::default();

    let moved = apply_terminal_ide_action(&state, &model, TerminalIdeInteraction::ProjectDown);
    assert_eq!(moved.focus, TerminalIdePanel::Project);
    assert_eq!(moved.selected_project, TERMINAL_IDE_PROJECT_TESTS_ID);
    assert!(moved.task_status.contains("tests/export_typst.rs"));

    let hidden = apply_terminal_ide_action(&moved, &model, TerminalIdeInteraction::TogglePreview);
    assert_eq!(hidden.focus, TerminalIdePanel::Preview);
    assert!(!hidden.preview_visible);
    assert_eq!(hidden.task_status, TERMINAL_IDE_PREVIEW_HIDDEN_STATUS);
}

#[test]
fn terminal_ide_reducer_blocks_disabled_command() {
    let model = terminal_ide_test_model();
    let disabled_index = terminal_ide_action_index(&model, TERMINAL_IDE_DISABLED_ACTION)
        .expect("disabled action exists");
    let state = TerminalIdeShowcaseState {
        selected_command: disabled_index,
        ..TerminalIdeShowcaseState::default()
    };

    let next = apply_terminal_ide_action(
        &state,
        &model,
        TerminalIdeInteraction::InvokeSelectedCommand,
    );

    assert_eq!(next.focus, TerminalIdePanel::Diagnostics);
    assert_eq!(next.selected_command, disabled_index);
    assert_eq!(
        next.task_status,
        format!("{TERMINAL_IDE_DISABLED_COMMAND_PREFIX}: {TERMINAL_IDE_DISABLED_REASON}"),
    );
}

#[test]
fn terminal_ide_keymap_projects_keys_to_reducer_actions() {
    assert_eq!(
        terminal_ide_key_interaction(
            TerminalIdePanel::Project,
            KeyCode::Char(TERMINAL_IDE_PALETTE_CHAR),
            KeyModifiers::CONTROL,
        ),
        None,
    );
    let mut input = app_catalog_input();
    let palette = ratcore::action_registry::parse_logical_stroke("Ctrl+p").expect("palette stroke");
    assert!(matches!(
        input.push_stroke(&palette),
        ratcore::action_registry::CatalogInputOutcome::Invoked { ref action_id, .. }
            if action_id.as_str() == TERMINAL_IDE_PALETTE_ACTION
    ));
    assert_eq!(
        terminal_ide_key_interaction(TerminalIdePanel::Project, KeyCode::Tab, KeyModifiers::SHIFT,),
        Some(TerminalIdeInteraction::FocusPrevious),
    );
    assert_eq!(
        terminal_ide_key_interaction(
            TerminalIdePanel::Commands,
            KeyCode::Down,
            KeyModifiers::empty(),
        ),
        Some(TerminalIdeInteraction::SelectNextCommand),
    );
    assert_eq!(
        terminal_ide_key_interaction(
            TerminalIdePanel::Project,
            KeyCode::Esc,
            KeyModifiers::empty(),
        ),
        None,
    );
}

#[test]
fn ctrl_o_opens_the_selected_project_file_as_the_palette_action_does() {
    let mut app = App::new();
    app.switch_tab(tab_shell::TERMINAL_IDE_TAB_INDEX);
    let stroke = ratcore::action_registry::LogicalKeystroke::try_new(
        ratcore::action_registry::LogicalKey::Character('o'),
        vec![ratcore::action_registry::KeyModifier::Control],
    )
    .expect("Ctrl+o is a valid stroke");
    assert_ne!(app.terminal_ide_state.focus, TerminalIdePanel::Editor);

    // The palette lists "Open file" with this shortcut; the keymap used to ignore it.
    let observed_at = app.notification_epoch;
    app.handle_key(
        KeyCode::Char('o'),
        KeyModifiers::CONTROL,
        &stroke,
        observed_at,
    );

    assert_eq!(app.terminal_ide_state.focus, TerminalIdePanel::Editor);
    assert!(
        app.terminal_ide_state
            .task_status
            .starts_with(TERMINAL_IDE_OPENED_PROJECT_PREFIX)
    );
}
