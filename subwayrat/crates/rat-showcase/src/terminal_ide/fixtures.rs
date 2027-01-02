use ratcore::action_registry::{ActionDescriptor, ActionEnablement, ActionSource};
use ratcore::terminal_ide_kit::{IdeAdapterSet, IdeShellConfig, build_ide_shell};

use super::model::{
    TERMINAL_IDE_ACTION_SOURCE, TERMINAL_IDE_COMMAND_CATEGORY, TERMINAL_IDE_DISABLED_ACTION,
    TERMINAL_IDE_DISABLED_REASON, TERMINAL_IDE_DOCS_CATEGORY, TERMINAL_IDE_FILE_CATEGORY,
    TERMINAL_IDE_OPEN_ACTION, TERMINAL_IDE_PALETTE_ACTION, TERMINAL_IDE_PREVIEW_ACTION,
    TERMINAL_IDE_PROJECT_DOCS_ID, TERMINAL_IDE_PROJECT_MAIN_ID, TERMINAL_IDE_PROJECT_README_ID,
    TERMINAL_IDE_PROJECT_REPLAY_ID, TERMINAL_IDE_PROJECT_ROOT_ID, TERMINAL_IDE_PROJECT_SRC_ID,
    TERMINAL_IDE_PROJECT_TESTS_ID, TERMINAL_IDE_SAVE_ACTION, TERMINAL_IDE_TASK_CATEGORY,
    TERMINAL_IDE_TEST_ACTION, TERMINAL_IDE_VIEW_CATEGORY, TREE_RENAME_ACTION, TerminalIdeDiffKind,
    TerminalIdeDiffLine, TerminalIdeProjectId, TerminalIdeShowcaseModel,
};

pub(crate) fn build_terminal_ide_showcase_model(
    config: IdeShellConfig,
    adapters: IdeAdapterSet,
) -> TerminalIdeShowcaseModel {
    let shell = build_ide_shell(
        &config,
        &adapters,
        terminal_ide_showcase_actions(),
        terminal_ide_binding_defaults(),
        &ratcore::action_registry::RendererKeyCapabilities::subwayrat(),
    );
    TerminalIdeShowcaseModel {
        shell,
        project_entries: terminal_ide_project_entries(),
        editor_lines: terminal_ide_editor_lines(),
        preview_markdown: terminal_ide_preview_markdown(),
        diff_lines: terminal_ide_diff_lines(),
        task_output: terminal_ide_task_output(),
    }
}

pub(crate) fn terminal_ide_showcase_config(width: u16, height: u16) -> IdeShellConfig {
    IdeShellConfig {
        width,
        height,
        ..IdeShellConfig::default()
    }
}

fn terminal_ide_showcase_actions() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            TERMINAL_IDE_OPEN_ACTION,
            "Open file",
            terminal_ide_action_source(),
        )
        .with_description("Open the selected project file")
        .with_category(TERMINAL_IDE_FILE_CATEGORY),
        ActionDescriptor::new(
            TERMINAL_IDE_PALETTE_ACTION,
            "Command palette",
            terminal_ide_action_source(),
        )
        .with_description("Search every registered IDE action")
        .with_category(TERMINAL_IDE_COMMAND_CATEGORY),
        ActionDescriptor::new(
            TERMINAL_IDE_TEST_ACTION,
            "Run focused tests",
            terminal_ide_action_source(),
        )
        .with_description("Run the selected package test target")
        .with_category(TERMINAL_IDE_TASK_CATEGORY),
        ActionDescriptor::new(
            TERMINAL_IDE_PREVIEW_ACTION,
            "Toggle preview",
            terminal_ide_action_source(),
        )
        .with_description("Show or hide the markdown preview panel")
        .with_category(TERMINAL_IDE_VIEW_CATEGORY),
        ActionDescriptor::new(
            TERMINAL_IDE_SAVE_ACTION,
            "Save workspace",
            terminal_ide_action_source(),
        )
        .with_description("Persist the workspace shell state")
        .with_category(TERMINAL_IDE_FILE_CATEGORY),
        ActionDescriptor::new(
            TERMINAL_IDE_DISABLED_ACTION,
            "Publish docs",
            terminal_ide_action_source(),
        )
        .with_description("Publish snapshot-backed documentation")
        .with_category(TERMINAL_IDE_DOCS_CATEGORY)
        .with_enablement(ActionEnablement::Disabled {
            reason: TERMINAL_IDE_DISABLED_REASON.to_string(),
        }),
    ]
}

fn terminal_ide_action_source() -> ActionSource {
    ActionSource::new(TERMINAL_IDE_ACTION_SOURCE)
}

fn terminal_ide_binding_defaults() -> ratcore::action_registry::BindingCatalogBuilder {
    use ratcore::action_registry::{APPLICATION_DEFAULT_LAYER_ID, BindingCatalogBuilder};
    BindingCatalogBuilder::application_defaults(1)
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            TERMINAL_IDE_OPEN_ACTION,
            "Ctrl+o",
        )
        .expect("built-in open binding")
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            TERMINAL_IDE_PALETTE_ACTION,
            "Ctrl+p",
        )
        .expect("built-in palette binding")
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            TERMINAL_IDE_TEST_ACTION,
            "Ctrl+Enter",
        )
        .expect("built-in test binding")
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            TERMINAL_IDE_PREVIEW_ACTION,
            "Ctrl+m",
        )
        .expect("built-in preview binding")
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            TERMINAL_IDE_SAVE_ACTION,
            "Ctrl+s",
        )
        .expect("built-in save binding")
}

pub(crate) fn app_catalog_input() -> ratcore::action_registry::CatalogInput {
    let mut actions = terminal_ide_showcase_actions();
    actions.push(
        ActionDescriptor::new(
            TREE_RENAME_ACTION,
            "Rename node",
            terminal_ide_action_source(),
        )
        .with_description("Rename the selected tree node through shared dispatch")
        .with_category(TERMINAL_IDE_FILE_CATEGORY),
    );
    let defaults = terminal_ide_binding_defaults()
        .bind(
            ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
            TREE_RENAME_ACTION,
            "F2",
        )
        .expect("built-in tree rename binding");
    ratcore::action_registry::CatalogInput::new(
        actions,
        defaults,
        1,
        ratcore::action_registry::ActionRendererAdapter::Subwayrat,
    )
    .expect("built-in showcase catalog is valid")
}

fn terminal_ide_project_entries()
-> Vec<(TerminalIdeProjectId, Option<TerminalIdeProjectId>, String)> {
    vec![
        (TERMINAL_IDE_PROJECT_ROOT_ID, None, "rats/".to_string()),
        (
            TERMINAL_IDE_PROJECT_SRC_ID,
            Some(TERMINAL_IDE_PROJECT_ROOT_ID),
            "subwayrat/crates/rat-showcase".to_string(),
        ),
        (
            TERMINAL_IDE_PROJECT_MAIN_ID,
            Some(TERMINAL_IDE_PROJECT_SRC_ID),
            "src/main.rs".to_string(),
        ),
        (
            TERMINAL_IDE_PROJECT_DOCS_ID,
            Some(TERMINAL_IDE_PROJECT_ROOT_ID),
            "docs/".to_string(),
        ),
        (
            TERMINAL_IDE_PROJECT_README_ID,
            Some(TERMINAL_IDE_PROJECT_DOCS_ID),
            "terminal-ide-kit-showcase.md".to_string(),
        ),
        (
            TERMINAL_IDE_PROJECT_TESTS_ID,
            Some(TERMINAL_IDE_PROJECT_SRC_ID),
            "tests/export_typst.rs".to_string(),
        ),
        (
            TERMINAL_IDE_PROJECT_REPLAY_ID,
            Some(TERMINAL_IDE_PROJECT_DOCS_ID),
            "interaction-replay-fixtures.md".to_string(),
        ),
    ]
}

fn terminal_ide_editor_lines() -> Vec<String> {
    [
        "pub fn render_shell(adapters: &dyn IdeDataAdapters) {",
        "    let model = build_ide_shell(config, adapters.adapter_set(), actions);",
        "    assert!(model.regions.main.width > 0);",
        "    draw_panels(model);",
        "}",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn terminal_ide_preview_markdown() -> String {
    [
        "# Terminal IDE Kit",
        "",
        "- project tree supplied by the app",
        "- command metadata from `ratcore`",
        "- preview and diagnostics stay adapter-backed",
    ]
    .join("\n")
}

fn terminal_ide_diff_lines() -> Vec<TerminalIdeDiffLine> {
    [
        (TerminalIdeDiffKind::Header, "@@ terminal-ide-kit @@"),
        (TerminalIdeDiffKind::Context, " shell: chrome + panels"),
        (TerminalIdeDiffKind::Added, "+ preview: markdown snapshot"),
        (
            TerminalIdeDiffKind::Added,
            "+ task: cargo test -p ratcore terminal_ide_kit",
        ),
        (TerminalIdeDiffKind::Removed, "- copied command labels"),
    ]
    .into_iter()
    .map(|(kind, text)| TerminalIdeDiffLine {
        kind,
        text: text.to_string(),
    })
    .collect()
}

fn terminal_ide_task_output() -> Vec<String> {
    [
        "cargo test -p ratcore terminal_ide_kit",
        "cargo test -p rat-showcase terminal_ide",
        "cargo test -p met-showcase terminal_ide",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}
