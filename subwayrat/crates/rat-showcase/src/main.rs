//! Interactive showcase of all subwayrat TUI widgets.
//!
//! Navigate between tabs with Ctrl+Left/Right or click them.
//! Cycle focus within a tab with Tab/Shift+Tab.
//! Press Ctrl+q to quit.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

mod application;
mod arlan_vault;
mod cli;
mod effects;
mod export;
mod extras;
mod interaction_surface;
mod splat;

mod tab_shell;
mod terminal;
#[cfg(feature = "typst")]
mod typst_panel;

use application::{KeyCode, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

use rat_spinner::{SpinnerPreset, SpinnerSpec, SpinnerState};
use rat_widgets::{
    ConfirmDialog, GridItem, GridSelect, Loader, Notification, NotificationMoment, ProgressBar,
    ScrollableList, SelectList, Slider, TabBar, TextInput, TreeNode, TreeView, WidgetTheme,
};

use rat_chrome::{
    BreadcrumbModel, BreadcrumbStyle, ContextMenuAnchor, ContextMenuModel, DialogModel, DialogSize,
    DialogStyle, DividerPos, DropdownStyle, MenuBarModel, MenuBarStyle, MenuItem, OverlayAnchor,
    OverlayModel, OverlaySize, OverlayStyle, SplitOrientation, SplitPaneModel, SplitPaneStyle,
    StatusBar, TitleAlignment, TitleBarModel, TitleBarStyle, ToolbarItem, ToolbarModel,
    ToolbarStyle, Tooltip, TooltipAnchor, TooltipBorder, TooltipStyle, dropdown_area_below,
    overlay_frame, render_breadcrumb, render_context_menu_with_min_width, render_dialog_frame,
    render_dropdown, render_menu_bar, render_split_pane, render_status_bar, render_title_bar,
    render_toolbar, render_tooltip,
};
use rat_editor::Editor;
use rat_keymap::Keymap;
use rat_markdown::{MarkdownStyle, PlainHighlighter, render_markdown};
use rat_scrolltile::{
    SizeConstraint, Strip, StripConfig, WindowId, compute_layout as tile_compute_layout,
    nav as tile_nav,
};
use rat_spreadsheet::{
    Action as SheetAction, CellAddr, CellValue, Clipboard as SheetClipboard, Spreadsheet,
    SpreadsheetState, SpreadsheetStyle as SheetStyle, handle_action,
};
use rat_table::{DataTable, DataTableStyle};
use rat_tree::{
    NodeId, SimpleTree, Tree as RatTree, TreeAction, TreeData, TreeState as RatTreeState,
    TreeStyle as RatTreeStyle, default_keymap,
};
use rat_typst::{TypstExportOptions, render_to_typst_with};
use ratcore::action_registry::{ActionDescriptor, ActionEnablement, ActionSource};
#[cfg(test)]
use ratcore::terminal_ide_kit::IdeIssueCode;
use ratcore::terminal_ide_kit::{
    IdeAdapterSet, IdeRect, IdeShellConfig, IdeShellModel, build_ide_shell,
};
use rats_verify::showcase_fixtures::{FixtureParitySummary, built_in_fixture_parity_summary};

use rat_agenda::{
    Action as AgendaAction, Agenda, AgendaItem, AgendaItemId, AgendaState, AgendaStyle, Date,
    Priority, Time, ViewMode, handle_action as agenda_handle_action,
};
use rat_datepicker::{
    CalendarAction, CalendarGrid, CalendarGridState, CalendarStyle, RepeaterAction, RepeaterInput,
    RepeaterInputState, TimeAction, TimeInput, TimeInputState, calendar::CalDate,
    calendar::handle_calendar_action, repeater::handle_repeater_action,
    time_input::handle_time_action,
};
use rat_outline::{
    Action as OutlineAction, Outline, OutlineState, OutlineStyle,
    handle_action as outline_handle_action,
};
// rat-fuzzy, rat-capture, rat-backlinks, rat-tags are available as library
// widgets — they work as overlay/popup components composed by the app.

// ── Demo tabs ────────────────────────────────────────────────────────────────

const LOADER_PRESETS: &[SpinnerPreset] = &[
    SpinnerPreset::Dots,
    SpinnerPreset::Line,
    SpinnerPreset::Pulse,
    SpinnerPreset::Arrow,
    SpinnerPreset::Bounce,
];

const CUSTOM_LOADER_FRAMES: &[&str] = &["[   ]", "[=  ]", "[== ]", "[===]", "[ ==]", "[  =]"];

/// Reads the terminal shell's reduced-motion observation.
///
/// Terminal hosts expose no standard reduced-motion API, so the launching
/// shell supplies the fact through `RATS_REDUCED_MOTION`. The runtime delivers
/// it once through the declared motion-preference subscription; no draw reads it.
pub(crate) fn observed_motion_preference() -> ratcore::animation_parity::AnimationMotionPreference {
    let value = std::env::var("RATS_REDUCED_MOTION").unwrap_or_default();
    if matches!(
        value.to_ascii_lowercase().as_str(),
        "1" | "true" | "reduce" | "reduced"
    ) {
        ratcore::animation_parity::AnimationMotionPreference::ReducedMotion
    } else {
        ratcore::animation_parity::AnimationMotionPreference::FullMotion
    }
}

const SHOWCASE_EXPORT_WIDTH: u16 = 120;
const SHOWCASE_EXPORT_HEIGHT: u16 = 36;
const PARITY_TAB_TITLE: &str = "Fixture Parity";
const PARITY_STATUS_OK: &str = "valid";
const PARITY_STATUS_ISSUES: &str = "diagnostics";

const CHROME_TAB_INDEX: usize = tab_shell::CHROME_TAB_INDEX;
const TERMINAL_IDE_TAB_INDEX: usize = tab_shell::TERMINAL_IDE_TAB_INDEX;
const PARITY_TAB_INDEX: usize = tab_shell::PARITY_TAB_INDEX;
const EXTRAS_TAB_INDEX: usize = tab_shell::EXTRAS_TAB_INDEX;
const OVERLAYS_TAB_INDEX: usize = tab_shell::OVERLAYS_TAB_INDEX;
const CHROME_HEADER_HEIGHT: u16 = 3;
const CHROME_TOP_ROW_HEIGHT: u16 = 10;
const CHROME_MIDDLE_ROW_HEIGHT: u16 = 9;
const CHROME_MIN_BOTTOM_ROW_HEIGHT: u16 = 8;
const CHROME_LEFT_COLUMN_PERCENT: u16 = 52;
const CHROME_RIGHT_COLUMN_PERCENT: u16 = 48;
const CHROME_MENU_BAR_HEIGHT: u16 = 1;
const CHROME_TITLE_BAR_HEIGHT: u16 = 1;
const CHROME_TOOLBAR_ROW_HEIGHT: u16 = 1;
const CHROME_STATUS_ROW_HEIGHT: u16 = 1;
const CHROME_BREADCRUMB_ROW_HEIGHT: u16 = 1;
const CHROME_MENU_DROPDOWN_MIN_WIDTH: u16 = 16;
const CHROME_CONTEXT_MIN_WIDTH: u16 = 18;
const CHROME_CONTEXT_ANCHOR_X_OFFSET: u16 = 2;
const CHROME_CONTEXT_ANCHOR_Y_OFFSET: u16 = 2;
const CHROME_TOOLTIP_ANCHOR_X_OFFSET: u16 = 4;
const CHROME_TOOLTIP_ANCHOR_Y_OFFSET: u16 = 3;
const CHROME_TOOLTIP_MAX_WIDTH: u16 = 24;
const CHROME_DIALOG_WIDTH_PERCENT: u16 = 84;
const CHROME_DIALOG_HEIGHT_PERCENT: u16 = 76;
const CHROME_SPLIT_RATIO: f64 = 0.42;
const CHROME_SPLIT_MIN_PANE: u16 = 8;
const CHROME_SPLIT_OVERLAY_WIDTH_PERCENT: u16 = 78;
const CHROME_SPLIT_OVERLAY_HEIGHT: u16 = 5;
const CHROME_TITLE_FOCUSED_INDICATOR_INDEX: usize = 2;
const CHROME_BREADCRUMB_ACTIVE_INDEX: usize = 2;
const CHROME_TOOLBAR_TOGGLE_INDEX: usize = 1;
const CHROME_TOOLBAR_FOCUS_INDEX: usize = 3;
const CHROME_DIALOG_PRIMARY_BUTTON_INDEX: usize = 1;

const CHROME_ACCENT: Color = Color::Rgb(180, 220, 255);
const CHROME_PRIMARY: Color = Color::Rgb(100, 149, 237);
const CHROME_SUCCESS: Color = Color::Rgb(144, 238, 144);
const CHROME_WARNING: Color = Color::Rgb(255, 193, 7);
const CHROME_ERROR: Color = Color::Rgb(220, 53, 69);
const CHROME_TEXT: Color = Color::Rgb(220, 220, 220);
const CHROME_MUTED: Color = Color::Rgb(140, 140, 140);
const CHROME_DISABLED: Color = Color::Rgb(80, 80, 80);
const CHROME_BORDER: Color = Color::Rgb(60, 60, 60);
const CHROME_PANEL_BG: Color = Color::Rgb(18, 22, 30);
const CHROME_FILL_BG: Color = Color::Rgb(28, 32, 44);
const CHROME_DIM_BG: Color = Color::Rgb(14, 17, 24);

const TERMINAL_IDE_MAIN_EDITOR_PERCENT: u16 = 58;
const TERMINAL_IDE_MAIN_DIFF_PERCENT: u16 = 42;
const TERMINAL_IDE_PREVIEW_PERCENT: u16 = 62;
const TERMINAL_IDE_DIAGNOSTICS_PERCENT: u16 = 38;
type TerminalIdeProjectId = NodeId;

const TERMINAL_IDE_PROJECT_ROOT_ID: TerminalIdeProjectId = NodeId::new(0);
const TERMINAL_IDE_PROJECT_SRC_ID: TerminalIdeProjectId = NodeId::new(1);
const TERMINAL_IDE_PROJECT_MAIN_ID: TerminalIdeProjectId = NodeId::new(2);
const TERMINAL_IDE_PROJECT_DOCS_ID: TerminalIdeProjectId = NodeId::new(3);
const TERMINAL_IDE_PROJECT_README_ID: TerminalIdeProjectId = NodeId::new(4);
const TERMINAL_IDE_PROJECT_TESTS_ID: TerminalIdeProjectId = NodeId::new(5);
const TERMINAL_IDE_PROJECT_REPLAY_ID: TerminalIdeProjectId = NodeId::new(6);
const TERMINAL_IDE_ACTION_SOURCE: &str = "terminal-ide-showcase";
const TERMINAL_IDE_OPEN_ACTION: &str = "terminal.open-file";
const TERMINAL_IDE_PALETTE_ACTION: &str = "terminal.command-palette";
const TERMINAL_IDE_TEST_ACTION: &str = "terminal.run-tests";
const TERMINAL_IDE_PREVIEW_ACTION: &str = "terminal.toggle-preview";
const TERMINAL_IDE_SAVE_ACTION: &str = "workspace.save";
const TREE_RENAME_ACTION: &str = "tree.rename";
const TERMINAL_IDE_DISABLED_ACTION: &str = "terminal.publish-docs";
const TERMINAL_IDE_FILE_CATEGORY: &str = "file";
const TERMINAL_IDE_COMMAND_CATEGORY: &str = "command";
const TERMINAL_IDE_TASK_CATEGORY: &str = "task";
const TERMINAL_IDE_VIEW_CATEGORY: &str = "view";
const TERMINAL_IDE_DOCS_CATEGORY: &str = "docs";
const TERMINAL_IDE_DISABLED_REASON: &str = "requires release evidence";
const TERMINAL_IDE_READY_STATUS: &str = "ready";
const TERMINAL_IDE_FALLBACK_STATUS: &str = "fallback";
const TERMINAL_IDE_TASK_IDLE_STATUS: &str = "task idle";
const TERMINAL_IDE_TASK_TESTS_PASSED_STATUS: &str = "focused tests passed";
const TERMINAL_IDE_COMMAND_PALETTE_STATUS: &str = "command palette focused";
const TERMINAL_IDE_PREVIEW_VISIBLE_STATUS: &str = "preview visible";
const TERMINAL_IDE_PREVIEW_HIDDEN_STATUS: &str = "preview hidden";
const TERMINAL_IDE_NO_COMMAND_STATUS: &str = "no command selected";
const TERMINAL_IDE_DISABLED_COMMAND_PREFIX: &str = "command disabled";
const TERMINAL_IDE_SELECTED_PROJECT_PREFIX: &str = "selected";
const TERMINAL_IDE_OPENED_PROJECT_PREFIX: &str = "opened";
const TERMINAL_IDE_DEFAULT_DISABLED_REASON: &str = "unavailable";
const TERMINAL_IDE_UNKNOWN_PROJECT_LABEL: &str = "unknown";
const TERMINAL_IDE_INITIAL_COMMAND_INDEX: usize = 0;
const TERMINAL_IDE_PALETTE_CHAR: char = 'p';

#[derive(Debug, Clone, PartialEq, Eq)]
struct TerminalIdeShowcaseModel {
    shell: IdeShellModel,
    project_entries: Vec<(TerminalIdeProjectId, Option<TerminalIdeProjectId>, String)>,
    editor_lines: Vec<String>,
    preview_markdown: String,
    diff_lines: Vec<TerminalIdeDiffLine>,
    task_output: Vec<String>,
}

impl TerminalIdeShowcaseModel {
    #[cfg(test)]
    fn has_issue(&self, code: IdeIssueCode) -> bool {
        self.shell.issues.iter().any(|issue| issue.code == code)
    }

    fn status_label(&self) -> &'static str {
        if self.shell.is_valid() {
            TERMINAL_IDE_READY_STATUS
        } else {
            TERMINAL_IDE_FALLBACK_STATUS
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TerminalIdeShowcaseState {
    focus: TerminalIdePanel,
    selected_project: TerminalIdeProjectId,
    preview_visible: bool,
    selected_command: usize,
    task_status: String,
}

impl Default for TerminalIdeShowcaseState {
    fn default() -> Self {
        Self {
            focus: TerminalIdePanel::Project,
            selected_project: TERMINAL_IDE_PROJECT_MAIN_ID,
            preview_visible: true,
            selected_command: TERMINAL_IDE_INITIAL_COMMAND_INDEX,
            task_status: TERMINAL_IDE_TASK_IDLE_STATUS.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TerminalIdePanel {
    Project,
    Editor,
    Preview,
    Commands,
    Diagnostics,
}

impl TerminalIdePanel {
    fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Editor => "editor",
            Self::Preview => "preview",
            Self::Commands => "commands",
            Self::Diagnostics => "diagnostics",
        }
    }
}

const TERMINAL_IDE_PANEL_COUNT: usize = 5;
const TERMINAL_IDE_PANEL_ORDER: [TerminalIdePanel; TERMINAL_IDE_PANEL_COUNT] = [
    TerminalIdePanel::Project,
    TerminalIdePanel::Editor,
    TerminalIdePanel::Preview,
    TerminalIdePanel::Commands,
    TerminalIdePanel::Diagnostics,
];
const TERMINAL_IDE_VISIBLE_PROJECT_COUNT: usize = 7;
const TERMINAL_IDE_VISIBLE_PROJECT_IDS: [TerminalIdeProjectId; TERMINAL_IDE_VISIBLE_PROJECT_COUNT] = [
    TERMINAL_IDE_PROJECT_ROOT_ID,
    TERMINAL_IDE_PROJECT_SRC_ID,
    TERMINAL_IDE_PROJECT_MAIN_ID,
    TERMINAL_IDE_PROJECT_TESTS_ID,
    TERMINAL_IDE_PROJECT_DOCS_ID,
    TERMINAL_IDE_PROJECT_README_ID,
    TERMINAL_IDE_PROJECT_REPLAY_ID,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TerminalIdeInteraction {
    FocusNext,
    FocusPrevious,
    ProjectUp,
    ProjectDown,
    TogglePreview,
    OpenCommandPalette,
    OpenSelectedFile,
    SelectPreviousCommand,
    SelectNextCommand,
    InvokeSelectedCommand,
    RunFocusedTests,
}

fn apply_terminal_ide_action(
    state: &TerminalIdeShowcaseState,
    model: &TerminalIdeShowcaseModel,
    action: TerminalIdeInteraction,
) -> TerminalIdeShowcaseState {
    let mut next = state.clone();
    match action {
        TerminalIdeInteraction::FocusNext => {
            next.focus = terminal_ide_next_panel(next.focus);
        }
        TerminalIdeInteraction::FocusPrevious => {
            next.focus = terminal_ide_previous_panel(next.focus);
        }
        TerminalIdeInteraction::ProjectUp => {
            next.focus = TerminalIdePanel::Project;
            next.selected_project = terminal_ide_move_project(next.selected_project, false);
            next.task_status = terminal_ide_selected_project_status(model, next.selected_project);
        }
        TerminalIdeInteraction::ProjectDown => {
            next.focus = TerminalIdePanel::Project;
            next.selected_project = terminal_ide_move_project(next.selected_project, true);
            next.task_status = terminal_ide_selected_project_status(model, next.selected_project);
        }
        TerminalIdeInteraction::TogglePreview => {
            next.preview_visible = !next.preview_visible;
            next.focus = TerminalIdePanel::Preview;
            next.task_status = terminal_ide_preview_status(next.preview_visible).to_string();
        }
        TerminalIdeInteraction::OpenCommandPalette => {
            next.focus = TerminalIdePanel::Commands;
            if let Some(index) = terminal_ide_action_index(model, TERMINAL_IDE_PALETTE_ACTION) {
                next.selected_command = index;
            }
            next.task_status = TERMINAL_IDE_COMMAND_PALETTE_STATUS.to_string();
        }
        TerminalIdeInteraction::OpenSelectedFile => {
            terminal_ide_open_selected_file(&mut next, model);
        }
        TerminalIdeInteraction::SelectPreviousCommand => {
            next.focus = TerminalIdePanel::Commands;
            next.selected_command = terminal_ide_move_command(
                next.selected_command,
                model.shell.commands.palette.len(),
                false,
            );
        }
        TerminalIdeInteraction::SelectNextCommand => {
            next.focus = TerminalIdePanel::Commands;
            next.selected_command = terminal_ide_move_command(
                next.selected_command,
                model.shell.commands.palette.len(),
                true,
            );
        }
        TerminalIdeInteraction::InvokeSelectedCommand => {
            next = terminal_ide_invoke_selected_command(next, model);
        }
        TerminalIdeInteraction::RunFocusedTests => {
            next.focus = TerminalIdePanel::Diagnostics;
            next.task_status = TERMINAL_IDE_TASK_TESTS_PASSED_STATUS.to_string();
        }
    }
    next
}

fn terminal_ide_next_panel(panel: TerminalIdePanel) -> TerminalIdePanel {
    let index = terminal_ide_panel_index(panel);
    TERMINAL_IDE_PANEL_ORDER[(index + 1) % TERMINAL_IDE_PANEL_COUNT]
}

fn terminal_ide_previous_panel(panel: TerminalIdePanel) -> TerminalIdePanel {
    let index = terminal_ide_panel_index(panel);
    let previous = if index == 0 {
        TERMINAL_IDE_PANEL_COUNT - 1
    } else {
        index - 1
    };
    TERMINAL_IDE_PANEL_ORDER[previous]
}

fn terminal_ide_panel_index(panel: TerminalIdePanel) -> usize {
    TERMINAL_IDE_PANEL_ORDER
        .iter()
        .position(|candidate| *candidate == panel)
        .unwrap_or(0)
}

fn terminal_ide_move_project(
    selected: TerminalIdeProjectId,
    forward: bool,
) -> TerminalIdeProjectId {
    let position = TERMINAL_IDE_VISIBLE_PROJECT_IDS
        .iter()
        .position(|project| *project == selected)
        .unwrap_or(0);
    let next = if forward {
        (position + 1).min(TERMINAL_IDE_VISIBLE_PROJECT_COUNT - 1)
    } else {
        position.saturating_sub(1)
    };
    TERMINAL_IDE_VISIBLE_PROJECT_IDS[next]
}

fn terminal_ide_move_command(selected: usize, command_count: usize, forward: bool) -> usize {
    if command_count == 0 {
        return TERMINAL_IDE_INITIAL_COMMAND_INDEX;
    }
    let last = command_count - 1;
    let current = selected.min(last);
    if forward {
        (current + 1).min(last)
    } else {
        current.saturating_sub(1)
    }
}

fn terminal_ide_invoke_selected_command(
    mut state: TerminalIdeShowcaseState,
    model: &TerminalIdeShowcaseModel,
) -> TerminalIdeShowcaseState {
    let Some(command) = terminal_ide_selected_command(model, &state).cloned() else {
        state.task_status = TERMINAL_IDE_NO_COMMAND_STATUS.to_string();
        return state;
    };

    if !command.enabled {
        let reason = command
            .disabled_reason
            .as_deref()
            .unwrap_or(TERMINAL_IDE_DEFAULT_DISABLED_REASON);
        state.task_status = format!("{TERMINAL_IDE_DISABLED_COMMAND_PREFIX}: {reason}");
        state.focus = TerminalIdePanel::Diagnostics;
        return state;
    }

    match command.action_id.as_str() {
        TERMINAL_IDE_OPEN_ACTION => {
            terminal_ide_open_selected_file(&mut state, model);
        }
        TERMINAL_IDE_PALETTE_ACTION => {
            state.focus = TerminalIdePanel::Commands;
            state.task_status = TERMINAL_IDE_COMMAND_PALETTE_STATUS.to_string();
        }
        TERMINAL_IDE_TEST_ACTION => {
            state.focus = TerminalIdePanel::Diagnostics;
            state.task_status = TERMINAL_IDE_TASK_TESTS_PASSED_STATUS.to_string();
        }
        TERMINAL_IDE_PREVIEW_ACTION => {
            state.preview_visible = !state.preview_visible;
            state.focus = TerminalIdePanel::Preview;
            state.task_status = terminal_ide_preview_status(state.preview_visible).to_string();
        }
        _ => {
            state.task_status = command.label;
        }
    }
    state
}

/// Opens the selected project file in the editor panel: what the "Open file" action does,
/// whether it was invoked from the command palette or with its Ctrl+O shortcut.
fn terminal_ide_open_selected_file(
    state: &mut TerminalIdeShowcaseState,
    model: &TerminalIdeShowcaseModel,
) {
    state.focus = TerminalIdePanel::Editor;
    state.task_status = format!(
        "{TERMINAL_IDE_OPENED_PROJECT_PREFIX} {}",
        terminal_ide_project_label(model, state.selected_project),
    );
}

fn terminal_ide_action_index(model: &TerminalIdeShowcaseModel, action_id: &str) -> Option<usize> {
    model
        .shell
        .commands
        .palette
        .iter()
        .position(|item| item.action_id == action_id)
}

fn terminal_ide_selected_command<'a>(
    model: &'a TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) -> Option<&'a ratcore::action_registry::CommandPaletteItemProjection> {
    model.shell.commands.palette.get(state.selected_command)
}

fn terminal_ide_project_label(
    model: &TerminalIdeShowcaseModel,
    project_id: TerminalIdeProjectId,
) -> String {
    model
        .project_entries
        .iter()
        .find(|(id, _, _)| *id == project_id)
        .map(|(_, _, label)| label.clone())
        .unwrap_or_else(|| TERMINAL_IDE_UNKNOWN_PROJECT_LABEL.to_string())
}

fn terminal_ide_selected_project_status(
    model: &TerminalIdeShowcaseModel,
    project_id: TerminalIdeProjectId,
) -> String {
    format!(
        "{TERMINAL_IDE_SELECTED_PROJECT_PREFIX} {}",
        terminal_ide_project_label(model, project_id),
    )
}

fn terminal_ide_preview_status(preview_visible: bool) -> &'static str {
    if preview_visible {
        TERMINAL_IDE_PREVIEW_VISIBLE_STATUS
    } else {
        TERMINAL_IDE_PREVIEW_HIDDEN_STATUS
    }
}

fn terminal_ide_key_interaction(
    focus: TerminalIdePanel,
    code: KeyCode,
    modifiers: KeyModifiers,
) -> Option<TerminalIdeInteraction> {
    if modifiers.contains(KeyModifiers::CONTROL) {
        return None;
    }

    match code {
        KeyCode::Tab if modifiers.contains(KeyModifiers::SHIFT) => {
            Some(TerminalIdeInteraction::FocusPrevious)
        }
        KeyCode::Tab => Some(TerminalIdeInteraction::FocusNext),
        KeyCode::BackTab => Some(TerminalIdeInteraction::FocusPrevious),
        KeyCode::Left => Some(TerminalIdeInteraction::FocusPrevious),
        KeyCode::Right => Some(TerminalIdeInteraction::FocusNext),
        KeyCode::Up if focus == TerminalIdePanel::Commands => {
            Some(TerminalIdeInteraction::SelectPreviousCommand)
        }
        KeyCode::Down if focus == TerminalIdePanel::Commands => {
            Some(TerminalIdeInteraction::SelectNextCommand)
        }
        KeyCode::Up => Some(TerminalIdeInteraction::ProjectUp),
        KeyCode::Down => Some(TerminalIdeInteraction::ProjectDown),
        KeyCode::Enter => Some(TerminalIdeInteraction::InvokeSelectedCommand),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TerminalIdeDiffLine {
    kind: TerminalIdeDiffKind,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TerminalIdeDiffKind {
    Header,
    Context,
    Added,
    Removed,
}

fn build_terminal_ide_showcase_model(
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

fn terminal_ide_showcase_config(width: u16, height: u16) -> IdeShellConfig {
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

fn app_catalog_input() -> ratcore::action_registry::CatalogInput {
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
        "ratcore::terminal_ide_kit ... ok",
        "rat-showcase::terminal_ide ... ok",
        "diagnostics: no missing adapters",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

// ── App state ────────────────────────────────────────────────────────────────

fn set_sheet_cell(state: &mut SpreadsheetState, column: u64, row: u64, value: CellValue) {
    if let Ok(address) = CellAddr::from_zero_based_u64(column, row) {
        state.grid.set(address, value);
    }
}

struct App {
    tab_bar: TabBar,
    theme: WidgetTheme,
    running: bool,
    tick: u64,
    focus: usize,

    /// Viewport accepted from the last resize message; the extent every draw
    /// works inside.
    viewport: ratcore::viewport::Viewport,

    /// Retained renderer-owned interaction surface from the last successful
    /// draw; the only geometry pointer input routes through.
    interaction: interaction_surface::RetainedSurfaceState,
    /// One accepted application catalog for terminal IDE and tree actions.
    catalog_input: ratcore::action_registry::CatalogInput,

    // Widgets tab
    progress: f64,
    progress_dir: f64,
    slider_val: f64,
    loader: SpinnerState,
    custom_loader: SpinnerState,
    loader_preset: SpinnerPreset,
    loader_reversed: bool,
    loader_interval: Duration,
    scrollable: ScrollableList,
    notifications: Vec<Notification>,
    notification_epoch: std::time::Instant,

    // Inputs tab
    text_input: TextInput,
    select_list: SelectList,
    grid: GridSelect,

    // Table tab
    data_table: DataTable,

    // Spreadsheet tab
    sheet_state: SpreadsheetState,
    sheet_clip: SheetClipboard,

    // Editor tab
    editor: Editor,

    // Dialogs tab
    confirm: ConfirmDialog,
    input_dialog: rat_widgets::InputDialog,
    tree_view: TreeView,

    // Tree tab
    rat_tree_data: SimpleTree,
    rat_tree_state: RatTreeState,
    rat_tree_keymap: Keymap<TreeAction, ()>,

    // Tiler tab
    tiler_strip: Strip,
    tiler_windows: Vec<(WindowId, String, Color)>,
    tiler_next_panel: usize,

    // Outline tab
    outline_state: OutlineState,

    // Agenda tab
    agenda_state: AgendaState,
    agenda_items: Vec<AgendaItem>,

    // DatePicker tab
    calendar_state: CalendarGridState,
    time_state: TimeInputState,
    repeater_state: RepeaterInputState,

    // Terminal IDE tab
    terminal_ide_state: TerminalIdeShowcaseState,

    // Misc tab
    last_key: String,

    // Extras tab
    extras: extras::ExtrasState,

    /// Observable platform motion preference supplied by the shell.
    motion: ratcore::animation_parity::AnimationMotionPreference,
    /// Whether the one-shot motion observation has been delivered.
    motion_observed: bool,

    /// Default-off Typst preview tab. Compiles only on the update path.
    #[cfg(feature = "typst")]
    typst: typst_panel::TypstPreviewPanel,
}

impl App {
    fn new() -> Self {
        let theme = WidgetTheme {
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
        };

        let scrollable = ScrollableList::new(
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
        .with_normal_style(Style::default().fg(Color::Rgb(160, 160, 160)));

        let select_list = SelectList::new(
            "Pick a Color",
            vec![
                "Red".into(),
                "Green".into(),
                "Blue".into(),
                "Yellow".into(),
                "Magenta".into(),
                "Cyan".into(),
            ],
        );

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
        let grid = GridSelect::new("Color Palette", grid_items, 3);

        let data_table = DataTable::new(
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
        );

        // Spreadsheet with sample data
        let mut sheet_state =
            SpreadsheetState::from_zero_based_u64(8, 20).expect("test dimensions");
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
        let sheet_clip = SheetClipboard::default();

        let text_input = TextInput::new()
            .with_placeholder("Type something here...")
            .with_focused(true)
            .with_focused_border(Color::Rgb(100, 149, 237));

        let mut editor = Editor::new();
        for c in
            "Hello from rat-editor!\nMulti-line editing works.\nTry arrow keys to navigate.".chars()
        {
            editor.insert_char(c);
        }

        let confirm = ConfirmDialog::new("Apply changes to the configuration?");
        let input_dialog = rat_widgets::InputDialog::new("Search");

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

        // Outline demo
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

        // Agenda demo
        let today = Date::new(2026, 3, 26).expect("showcase date is valid");
        let agenda_items = vec![
            AgendaItem {
                id: AgendaItemId::new("1".into()).unwrap(),
                title: "Team standup".into(),
                status: Some("TODO".into()),
                priority: Some(Priority::new_unchecked('A')),
                tags: vec!["work".into()],
                scheduled: Some(today),
                deadline: None,
                time_start: Some(Time::new(9, 30).expect("showcase time is valid")),
                time_end: Some(Time::new(9, 45).expect("showcase time is valid")),
                source_file: None,
                source_line: None,
            },
            AgendaItem {
                id: AgendaItemId::new("2".into()).unwrap(),
                title: "Code review".into(),
                status: Some("TODO".into()),
                priority: Some(Priority::new_unchecked('B')),
                tags: vec!["work".into()],
                scheduled: Some(today),
                deadline: None,
                time_start: Some(Time::new(14, 0).expect("showcase time is valid")),
                time_end: None,
                source_file: None,
                source_line: None,
            },
            AgendaItem {
                id: AgendaItemId::new("3".into()).unwrap(),
                title: "Write tests".into(),
                status: Some("IN_PROGRESS".into()),
                priority: None,
                tags: vec!["code".into()],
                scheduled: Some(today),
                deadline: Some(today.add_days(2)),
                time_start: None,
                time_end: None,
                source_file: None,
                source_line: None,
            },
            AgendaItem {
                id: AgendaItemId::new("4".into()).unwrap(),
                title: "Grocery shopping".into(),
                status: Some("TODO".into()),
                priority: Some(Priority::new_unchecked('C')),
                tags: vec!["personal".into()],
                scheduled: Some(today.next_day()),
                deadline: None,
                time_start: Some(Time::new(18, 0).expect("showcase time is valid")),
                time_end: None,
                source_file: None,
                source_line: None,
            },
            AgendaItem {
                id: AgendaItemId::new("5".into()).unwrap(),
                title: "Dentist appointment".into(),
                status: Some("TODO".into()),
                priority: Some(Priority::new_unchecked('A')),
                tags: vec!["personal".into()],
                scheduled: Some(today.add_days(3)),
                deadline: None,
                time_start: Some(Time::new(10, 0).expect("showcase time is valid")),
                time_end: Some(Time::new(11, 0).expect("showcase time is valid")),
                source_file: None,
                source_line: None,
            },
        ];
        let mut agenda_state = AgendaState::new(today);
        agenda_state
            .refresh(&agenda_items)
            .expect("showcase agenda range is valid");

        // DatePicker demo
        let cal_today = CalDate::new(2026, 3, 26).expect("showcase date is valid");
        let calendar_state = CalendarGridState::new(cal_today);
        let time_state = TimeInputState::new(14, 30).expect("showcase time is valid");
        let mut repeater_state = RepeaterInputState::new();
        handle_repeater_action(&mut repeater_state, RepeaterAction::Toggle);
        handle_repeater_action(&mut repeater_state, RepeaterAction::IncrementCount);

        Self {
            tab_bar: TabBar::new(tab_shell::tab_labels())
                .with_active_style(
                    Style::default()
                        .fg(Color::Rgb(100, 149, 237))
                        .add_modifier(Modifier::BOLD),
                )
                .with_inactive_style(Style::default().fg(Color::Rgb(140, 140, 140)))
                .with_border_color(Color::Rgb(100, 149, 237)),
            theme,
            running: true,
            tick: 0,
            focus: 0,
            viewport: ratcore::viewport::Viewport::default(),
            interaction: interaction_surface::RetainedSurfaceState::new(),
            catalog_input: app_catalog_input(),
            progress: 0.0,
            progress_dir: 0.004,
            slider_val: 0.35,
            loader: SpinnerState::new(),
            custom_loader: SpinnerState::new(),
            loader_preset: SpinnerPreset::Dots,
            loader_reversed: false,
            loader_interval: Duration::from_millis(80),
            scrollable,
            notifications: Vec::new(),
            notification_epoch: std::time::Instant::now(),
            text_input,
            select_list,
            grid,
            data_table,
            sheet_state,
            sheet_clip,
            editor,
            confirm,
            input_dialog,
            tree_view,
            rat_tree_data,
            rat_tree_state,
            rat_tree_keymap,
            tiler_strip: Strip::new(StripConfig::default()),
            tiler_windows: Vec::new(),
            tiler_next_panel: 0,
            outline_state,
            agenda_state,
            agenda_items,
            calendar_state,
            time_state,
            repeater_state,
            terminal_ide_state: TerminalIdeShowcaseState::default(),
            last_key: String::new(),
            extras: extras::ExtrasState::new(),
            motion: ratcore::animation_parity::AnimationMotionPreference::FullMotion,
            motion_observed: false,
            #[cfg(feature = "typst")]
            typst: typst_panel::TypstPreviewPanel::new(),
        }
    }

    fn loader_spinner(&self) -> SpinnerSpec<'static> {
        SpinnerSpec::new(self.loader_preset)
            .with_interval(self.loader_interval)
            .with_reversed(self.loader_reversed)
    }

    fn custom_loader_spinner() -> SpinnerSpec<'static> {
        SpinnerSpec::custom(CUSTOM_LOADER_FRAMES).with_interval(Duration::from_millis(120))
    }

    fn cycle_loader_preset(&mut self, forward: bool) {
        let current = LOADER_PRESETS
            .iter()
            .position(|preset| *preset == self.loader_preset)
            .unwrap_or(0);
        let len = LOADER_PRESETS.len();
        let next = if forward {
            (current + 1) % len
        } else {
            (current + len - 1) % len
        };
        self.loader_preset = LOADER_PRESETS[next];
        self.loader.reset();
    }

    fn adjust_loader_interval(&mut self, faster: bool) {
        let current = self.loader_interval.as_millis() as u64;
        let next = if faster {
            current.saturating_sub(10).max(20)
        } else {
            (current + 10).min(240)
        };
        self.loader_interval = Duration::from_millis(next);
    }

    fn tick(&mut self, elapsed: Duration, observed_at: std::time::Instant) {
        let notification_observed = self.notification_moment(observed_at);
        self.tick = self.tick.saturating_add(1);
        self.loader.advance(&self.loader_spinner(), elapsed);
        self.custom_loader
            .advance(&Self::custom_loader_spinner(), elapsed);

        let frame_scale = elapsed.as_secs_f64() / application::FRAME_INTERVAL.as_secs_f64();
        self.progress += self.progress_dir * frame_scale;
        if self.progress >= 1.0 {
            self.progress = 1.0;
            self.progress_dir = -0.004;
        } else if self.progress <= 0.0 {
            self.progress = 0.0;
            self.progress_dir = 0.004;
        }

        self.notifications
            .retain(|notification| !notification.is_expired_at(notification_observed));
    }

    fn notification_moment(&self, observed_at: std::time::Instant) -> NotificationMoment {
        let milliseconds = observed_at
            .saturating_duration_since(self.notification_epoch)
            .as_millis();
        NotificationMoment::from_millis(u64::try_from(milliseconds).unwrap_or(u64::MAX))
    }

    fn has_active_animation(&self) -> bool {
        self.running
            && self.motion == ratcore::animation_parity::AnimationMotionPreference::FullMotion
            && matches!(
                tab_shell::key_route_for_index(self.tab_bar.active_index()),
                tab_shell::TabKeyRoute::Widgets
            )
    }

    /// Whether the frame timer must keep running: the Widgets tab animates, and a pending
    /// toast (drawn on every tab) only expires in `tick`.
    fn needs_ticks(&self) -> bool {
        self.has_active_animation() || (self.running && !self.notifications.is_empty())
    }

    fn focusable_count(&self) -> usize {
        tab_shell::focusable_count(self.tab_bar.active_index())
    }

    fn switch_tab(&mut self, idx: usize) {
        if let Some(idx) = tab_shell::valid_tab_index(idx) {
            while self.tab_bar.active_index() != idx {
                self.tab_bar.select_next();
            }
            self.focus = 0;
            self.after_tab_change();
        }
    }

    fn after_tab_change(&mut self) {
        #[cfg(feature = "typst")]
        if self.tab_bar.active_index() == tab_shell::TYPST_TAB_INDEX {
            self.typst.ensure_ready();
        }
    }

    fn handle_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
        logical_stroke: &ratcore::action_registry::LogicalKeystroke,
        observed_at: std::time::Instant,
    ) {
        self.last_key = format!("{code:?}");

        if self.handle_catalog_stroke(logical_stroke) {
            return;
        }

        // Global: Ctrl+q always quits
        if code == KeyCode::Char('q') && modifiers.contains(KeyModifiers::CONTROL) {
            self.running = false;
            return;
        }

        // Ctrl+Left/Right switch tabs
        if modifiers.contains(KeyModifiers::CONTROL) {
            match code {
                KeyCode::Left => {
                    self.tab_bar.select_prev();
                    self.focus = 0;
                    self.after_tab_change();
                    return;
                }
                KeyCode::Right => {
                    self.tab_bar.select_next();
                    self.focus = 0;
                    self.after_tab_change();
                    return;
                }
                _ => {}
            }
        }

        if self.tab_bar.active_index() == TERMINAL_IDE_TAB_INDEX
            && self.handle_terminal_ide_key(code, modifiers)
        {
            return;
        }

        #[cfg(feature = "typst")]
        if self.tab_bar.active_index() == tab_shell::TYPST_TAB_INDEX && self.handle_typst_key(code)
        {
            return;
        }

        match code {
            // Tab / Shift+Tab cycle focus within the current tab
            KeyCode::Tab if modifiers.contains(KeyModifiers::SHIFT) => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = if self.focus == 0 {
                        count - 1
                    } else {
                        self.focus - 1
                    };
                }
            }
            KeyCode::Tab => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = (self.focus + 1) % count;
                }
            }
            KeyCode::BackTab => {
                let count = self.focusable_count();
                if count > 1 {
                    self.focus = if self.focus == 0 {
                        count - 1
                    } else {
                        self.focus - 1
                    };
                }
            }
            _ => self.handle_tab_key(code, modifiers, logical_stroke, observed_at),
        }
    }

    fn handle_catalog_stroke(
        &mut self,
        stroke: &ratcore::action_registry::LogicalKeystroke,
    ) -> bool {
        match self.catalog_input.push_stroke(stroke) {
            ratcore::action_registry::CatalogInputOutcome::Invoked { action_id, .. } => {
                self.apply_catalog_action(action_id.as_str());
                true
            }
            ratcore::action_registry::CatalogInputOutcome::Pending(_) => true,
            _ => false,
        }
    }

    fn apply_catalog_action(&mut self, action_id: &str) {
        match action_id {
            TERMINAL_IDE_SAVE_ACTION => {
                self.terminal_ide_state.task_status = "workspace saved".to_string();
            }
            TREE_RENAME_ACTION => {
                self.terminal_ide_state.task_status = "tree rename requested".to_string();
            }
            TERMINAL_IDE_OPEN_ACTION
            | TERMINAL_IDE_PALETTE_ACTION
            | TERMINAL_IDE_TEST_ACTION
            | TERMINAL_IDE_PREVIEW_ACTION => {
                let interaction = match action_id {
                    TERMINAL_IDE_OPEN_ACTION => TerminalIdeInteraction::OpenSelectedFile,
                    TERMINAL_IDE_PALETTE_ACTION => TerminalIdeInteraction::OpenCommandPalette,
                    TERMINAL_IDE_TEST_ACTION => TerminalIdeInteraction::RunFocusedTests,
                    _ => TerminalIdeInteraction::TogglePreview,
                };
                let model = build_terminal_ide_showcase_model(
                    IdeShellConfig::default(),
                    IdeAdapterSet::all_available(),
                );
                self.terminal_ide_state =
                    apply_terminal_ide_action(&self.terminal_ide_state, &model, interaction);
            }
            _ => {}
        }
    }

    fn handle_tab_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
        logical_stroke: &ratcore::action_registry::LogicalKeystroke,
        observed_at: std::time::Instant,
    ) {
        match tab_shell::key_route_for_index(self.tab_bar.active_index()) {
            tab_shell::TabKeyRoute::Widgets => self.handle_widgets_key(code, observed_at),
            tab_shell::TabKeyRoute::Inputs => self.handle_inputs_key(code),
            tab_shell::TabKeyRoute::Table => self.handle_table_key(code),
            tab_shell::TabKeyRoute::Spreadsheet => self.handle_sheet_key(code, modifiers),
            tab_shell::TabKeyRoute::Editor => self.handle_editor_key(code),
            tab_shell::TabKeyRoute::Dialogs => self.handle_dialogs_key(code),
            tab_shell::TabKeyRoute::Tree => self.handle_tree_key(logical_stroke),
            tab_shell::TabKeyRoute::Tiler => self.handle_tiler_key(code),
            tab_shell::TabKeyRoute::Outline => self.handle_outline_key(code),
            tab_shell::TabKeyRoute::Agenda => self.handle_agenda_key(code),
            tab_shell::TabKeyRoute::DatePicker => self.handle_datepicker_key(code),
            tab_shell::TabKeyRoute::TerminalIde => {
                self.handle_terminal_ide_key(code, modifiers);
            }
            tab_shell::TabKeyRoute::Noop => {}
        }
    }

    fn handle_terminal_ide_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        let model = build_terminal_ide_showcase_model(
            IdeShellConfig::default(),
            IdeAdapterSet::all_available(),
        );
        let interaction =
            terminal_ide_key_interaction(self.terminal_ide_state.focus, code, modifiers);
        let Some(interaction) = interaction else {
            return false;
        };
        self.terminal_ide_state =
            apply_terminal_ide_action(&self.terminal_ide_state, &model, interaction);
        true
    }

    #[cfg(feature = "typst")]
    fn handle_typst_key(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Left | KeyCode::PageUp | KeyCode::Char('p') => self.typst.previous_page(),
            KeyCode::Right | KeyCode::PageDown | KeyCode::Char('n') => self.typst.next_page(),
            KeyCode::Char('r') | KeyCode::Char('R') => self.typst.refresh(),
            KeyCode::Char('1') => self.typst.set_protocol(rat_typst::ImageProtocol::Kitty),
            KeyCode::Char('2') => self.typst.set_protocol(rat_typst::ImageProtocol::Iterm2),
            KeyCode::Char('3') => self.typst.set_protocol(rat_typst::ImageProtocol::Sixel),
            KeyCode::Char('4') => self.typst.set_protocol(rat_typst::ImageProtocol::None),
            _ => return false,
        }
        true
    }

    fn handle_widgets_key(&mut self, code: KeyCode, observed_at: std::time::Instant) {
        let observed_at = self.notification_moment(observed_at);
        match code {
            KeyCode::Char('n') => {
                let msgs = ["File saved", "Build complete", "3 tests passed"];
                let msg = msgs[self.tick as usize % msgs.len()];
                self.notifications
                    .push(Notification::info_at(msg, observed_at));
                return;
            }
            KeyCode::Char('w') => {
                self.notifications.push(Notification::warning_at(
                    "Disk space running low",
                    observed_at,
                ));
                return;
            }
            KeyCode::Char('e') => {
                self.notifications
                    .push(Notification::error_at("Connection refused", observed_at));
                return;
            }
            _ => {}
        }

        match self.focus {
            0 => match code {
                KeyCode::Left => self.slider_val = (self.slider_val - 0.05).max(0.0),
                KeyCode::Right => self.slider_val = (self.slider_val + 0.05).min(1.0),
                _ => {}
            },
            1 => match code {
                KeyCode::Left => self.cycle_loader_preset(false),
                KeyCode::Right => self.cycle_loader_preset(true),
                KeyCode::Up => self.adjust_loader_interval(true),
                KeyCode::Down => self.adjust_loader_interval(false),
                KeyCode::Char('r') => {
                    self.loader_reversed = !self.loader_reversed;
                    self.loader.reset();
                }
                _ => {}
            },
            2 => match code {
                KeyCode::Up => self.scrollable.move_up(),
                KeyCode::Down => self.scrollable.move_down(),
                _ => {}
            },
            3 => match code {
                KeyCode::Up => self.grid.move_up(),
                KeyCode::Down => self.grid.move_down(),
                KeyCode::Left => self.grid.move_left(),
                KeyCode::Right => self.grid.move_right(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_inputs_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => match code {
                KeyCode::Char(c) => self.text_input.type_char(c),
                KeyCode::Backspace => self.text_input.backspace(),
                KeyCode::Delete => self.text_input.delete(),
                KeyCode::Left => self.text_input.move_left(),
                KeyCode::Right => self.text_input.move_right(),
                KeyCode::Home => self.text_input.move_home(),
                KeyCode::End => self.text_input.move_end(),
                _ => {}
            },
            1 => match code {
                KeyCode::Up => self.select_list.move_up(),
                KeyCode::Down => self.select_list.move_down(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_table_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up => self.data_table.select_prev(),
            KeyCode::Down => self.data_table.select_next(),
            KeyCode::Left => self.data_table.scroll_left(),
            KeyCode::Right => self.data_table.scroll_right(),
            KeyCode::Home => self.data_table.select_first(),
            KeyCode::End => self.data_table.select_last(),
            _ => {}
        }
    }

    fn handle_sheet_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        let action = match code {
            KeyCode::Up => Some(SheetAction::MoveUp),
            KeyCode::Down => Some(SheetAction::MoveDown),
            KeyCode::Left if !self.sheet_state.edit.editing => Some(SheetAction::MoveLeft),
            KeyCode::Right if !self.sheet_state.edit.editing => Some(SheetAction::MoveRight),
            KeyCode::Left if self.sheet_state.edit.editing => Some(SheetAction::EditCursorLeft),
            KeyCode::Right if self.sheet_state.edit.editing => Some(SheetAction::EditCursorRight),
            KeyCode::Home if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::MoveHomeAll)
            }
            KeyCode::End if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::MoveEndAll)
            }
            KeyCode::Home => Some(SheetAction::MoveHome),
            KeyCode::End => Some(SheetAction::MoveEnd),
            KeyCode::PageUp => Some(SheetAction::PageUp),
            KeyCode::PageDown => Some(SheetAction::PageDown),
            KeyCode::Enter if self.sheet_state.edit.editing => Some(SheetAction::CommitEdit),
            KeyCode::Enter => Some(SheetAction::EnterEdit(None)),
            KeyCode::Esc => Some(SheetAction::CancelEdit),
            KeyCode::Backspace if self.sheet_state.edit.editing => Some(SheetAction::Backspace),
            KeyCode::Delete if self.sheet_state.edit.editing => Some(SheetAction::Delete),
            KeyCode::Delete => Some(SheetAction::DeleteContent),
            KeyCode::Char('z') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Undo)
            }
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Copy)
            }
            KeyCode::Char('v') if modifiers.contains(KeyModifiers::CONTROL) => {
                Some(SheetAction::Paste)
            }
            KeyCode::Char(c) => {
                if self.sheet_state.edit.editing {
                    Some(SheetAction::TypeChar(c))
                } else {
                    Some(SheetAction::EnterEdit(Some(c)))
                }
            }
            _ => None,
        };
        if let Some(a) = action {
            self.report_sheet_viewport();
            handle_action(&mut self.sheet_state, a, &mut self.sheet_clip);
        }
    }

    /// Reports the sheet pane's page extent from the last committed surface, so
    /// page navigation uses the width and height the paint actually had.
    fn report_sheet_viewport(&mut self) {
        let Some(area) = self.interaction.target_bounds(SHEET_GRID_TARGET_ID) else {
            return;
        };
        let widget = Spreadsheet::new().block(sheet_block());
        let (visible_cols, visible_rows) = widget.visible_extent(area, &self.sheet_state);
        self.sheet_state.scroll.visible_cols = visible_cols;
        self.sheet_state.scroll.visible_rows = visible_rows;
    }

    fn handle_editor_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char(c) => self.editor.insert_char(c),
            KeyCode::Enter => self.editor.insert_char('\n'),
            KeyCode::Backspace => self.editor.delete_back(),
            KeyCode::Delete => self.editor.delete_forward(),
            KeyCode::Left => self.editor.move_left(),
            KeyCode::Right => self.editor.move_right(),
            KeyCode::Up => self.editor.history_up(),
            KeyCode::Down => self.editor.history_down(),
            KeyCode::Home => self.editor.move_home(),
            KeyCode::End => self.editor.move_end(),
            _ => {}
        }
    }

    fn handle_tree_key(&mut self, logical_stroke: &ratcore::action_registry::LogicalKeystroke) {
        if let Some(action) = self.rat_tree_keymap.resolve(&(), logical_stroke) {
            self.rat_tree_state
                .apply(action, &self.rat_tree_data, tree_pane_height(self.viewport));
        }
    }

    fn handle_dialogs_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => match code {
                KeyCode::Left | KeyCode::Right => self.confirm.toggle(),
                _ => {}
            },
            1 => match code {
                KeyCode::Char(c) => self.input_dialog.type_char(c),
                KeyCode::Backspace => self.input_dialog.backspace(),
                _ => {}
            },
            2 => match code {
                KeyCode::Up => self.tree_view.move_up(),
                KeyCode::Down => self.tree_view.move_down(),
                _ => {}
            },
            _ => {}
        }
    }

    fn handle_tiler_key(&mut self, code: KeyCode) {
        let size = crossterm::terminal::size().unwrap_or((80, 24));
        match code {
            // Navigation.
            KeyCode::Left => tile_nav::focus_left(&mut self.tiler_strip, size.0, size.1),
            KeyCode::Right => tile_nav::focus_right(&mut self.tiler_strip, size.0, size.1),
            KeyCode::Up => tile_nav::focus_up(&mut self.tiler_strip),
            KeyCode::Down => tile_nav::focus_down(&mut self.tiler_strip),
            KeyCode::Home => tile_nav::focus_first(&mut self.tiler_strip),
            KeyCode::End => tile_nav::focus_last(&mut self.tiler_strip),
            // Add panel in new column to the right of focused.
            KeyCode::Char('a') => {
                let col = self
                    .tiler_strip
                    .focused()
                    .and_then(|id| self.tiler_strip.find_window(id))
                    .map(|(c, _)| c + 1)
                    .unwrap_or(self.tiler_strip.column_count());
                self.tiler_add_panel(col, 0);
            }
            // Split: add panel below focused in same column.
            KeyCode::Char('s') => {
                if let Some((col, win)) = self
                    .tiler_strip
                    .focused()
                    .and_then(|id| self.tiler_strip.find_window(id))
                {
                    self.tiler_add_panel(col, win + 1);
                }
            }
            // Remove focused panel.
            KeyCode::Char('x') => {
                if let Some(id) = self.tiler_strip.focused() {
                    self.tiler_windows.retain(|(wid, _, _)| *wid != id);
                    self.tiler_strip.remove_window(id);
                }
            }
            // Widen focused column.
            KeyCode::Char(']') => {
                if let Some((col, _)) = self
                    .tiler_strip
                    .focused()
                    .and_then(|id| self.tiler_strip.find_window(id))
                {
                    let cur = tiler_column_fixed_width(&self.tiler_strip, col);
                    self.tiler_strip
                        .resize_column(col, SizeConstraint::Fixed(cur.saturating_add(4)));
                }
            }
            // Narrow focused column.
            KeyCode::Char('[') => {
                if let Some((col, _)) = self
                    .tiler_strip
                    .focused()
                    .and_then(|id| self.tiler_strip.find_window(id))
                {
                    let cur = tiler_column_fixed_width(&self.tiler_strip, col);
                    self.tiler_strip
                        .resize_column(col, SizeConstraint::Fixed(cur.saturating_sub(4).max(8)));
                }
            }
            _ => {}
        }
    }

    fn tiler_add_panel(&mut self, col: usize, stack_pos: usize) {
        let colors = [
            Color::Rgb(100, 149, 237),
            Color::Rgb(144, 238, 144),
            Color::Rgb(255, 193, 7),
            Color::Rgb(220, 160, 255),
            Color::Rgb(0, 200, 180),
            Color::Rgb(255, 127, 80),
            Color::Rgb(255, 100, 100),
            Color::Rgb(112, 128, 144),
        ];
        self.tiler_next_panel += 1;
        let idx = self.tiler_next_panel;
        let color = colors[idx % colors.len()];
        let name = format!("Panel {idx}");
        let id = self.tiler_strip.insert_window(
            col,
            stack_pos,
            SizeConstraint::default(),
            SizeConstraint::default(),
        );
        // New columns get a fixed width so the strip can grow beyond the viewport.
        if self.tiler_strip.column_count() > 0 {
            self.tiler_strip
                .resize_column(col, SizeConstraint::Fixed(30));
        }
        self.tiler_windows.push((id, name, color));
        self.tiler_strip.focus_set(id);
    }

    fn handle_outline_key(&mut self, code: KeyCode) {
        let action = match code {
            KeyCode::Char(c) => OutlineAction::InsertChar(c),
            KeyCode::Enter => OutlineAction::InsertChar('\n'),
            KeyCode::Backspace => OutlineAction::DeleteBack,
            KeyCode::Delete => OutlineAction::DeleteForward,
            KeyCode::Left => OutlineAction::MoveLeft,
            KeyCode::Right => OutlineAction::MoveRight,
            KeyCode::Up => OutlineAction::MoveUp,
            KeyCode::Down => OutlineAction::MoveDown,
            KeyCode::Home => OutlineAction::MoveHome,
            KeyCode::End => OutlineAction::MoveEnd,
            KeyCode::F(5) => OutlineAction::CycleVisibility,
            KeyCode::F(6) => OutlineAction::CycleTodo,
            KeyCode::F(7) => OutlineAction::Promote,
            KeyCode::F(8) => OutlineAction::Demote,
            KeyCode::F(9) => OutlineAction::FoldAll,
            KeyCode::F(10) => OutlineAction::UnfoldAll,
            KeyCode::F(11) => OutlineAction::MoveSubtreeUp,
            KeyCode::F(12) => OutlineAction::MoveSubtreeDown,
            _ => return,
        };
        outline_handle_action(&mut self.outline_state, action);
    }

    fn handle_agenda_key(&mut self, code: KeyCode) {
        let action = match code {
            KeyCode::Left => AgendaAction::PrevDay,
            KeyCode::Right => AgendaAction::NextDay,
            KeyCode::Up => AgendaAction::SelectPrevItem,
            KeyCode::Down => AgendaAction::SelectNextItem,
            KeyCode::Char('[') => AgendaAction::PrevWeek,
            KeyCode::Char(']') => AgendaAction::NextWeek,
            KeyCode::Char('{') => AgendaAction::PrevMonth,
            KeyCode::Char('}') => AgendaAction::NextMonth,
            KeyCode::Char('d') => AgendaAction::SwitchView(ViewMode::Day),
            KeyCode::Char('w') => AgendaAction::SwitchView(ViewMode::Week),
            KeyCode::Char('m') => AgendaAction::SwitchView(ViewMode::Month),
            _ => return,
        };
        let result = agenda_handle_action(&mut self.agenda_state, action);
        if result == rat_agenda::ActionResult::NeedsRefresh {
            self.agenda_state
                .refresh(&self.agenda_items)
                .expect("showcase agenda range is valid");
        }
    }

    fn handle_datepicker_key(&mut self, code: KeyCode) {
        match self.focus {
            0 => {
                let action = match code {
                    KeyCode::Left => CalendarAction::PrevDay,
                    KeyCode::Right => CalendarAction::NextDay,
                    KeyCode::Up => CalendarAction::PrevWeek,
                    KeyCode::Down => CalendarAction::NextWeek,
                    KeyCode::Char('[') => CalendarAction::PrevMonth,
                    KeyCode::Char(']') => CalendarAction::NextMonth,
                    _ => return,
                };
                handle_calendar_action(&mut self.calendar_state, action);
            }
            1 => {
                let action = match code {
                    KeyCode::Up => TimeAction::Increment,
                    KeyCode::Down => TimeAction::Decrement,
                    KeyCode::Left | KeyCode::BackTab => TimeAction::PrevField,
                    KeyCode::Right | KeyCode::Tab => TimeAction::NextField,
                    KeyCode::Char(c) if c.is_ascii_digit() => TimeAction::Digit(c as u8 - b'0'),
                    _ => return,
                };
                handle_time_action(&mut self.time_state, action);
            }
            _ => {}
        }
    }

    /// Routes one click through the committed surface. Returns whether the
    /// application accepted a target.
    fn handle_mouse_click(&mut self, x: u16, y: u16) -> bool {
        // Pointer input routes through the last committed interaction
        // surface; the application then revalidates current authority.
        match self.interaction.route_activation(x, y) {
            interaction_surface::SurfaceRouteOutcome::Routed(proposal) => {
                self.apply_routed_activation(&proposal, x, y)
            }
            interaction_surface::SurfaceRouteOutcome::Unavailable
            | interaction_surface::SurfaceRouteOutcome::SwallowedAfterCaptureCancel
            | interaction_surface::SurfaceRouteOutcome::Diagnosed(_) => false,
        }
    }

    fn handle_pointer_drag(&mut self, x: u16, y: u16) -> bool {
        if let interaction_surface::SurfaceRouteOutcome::Routed(proposal) =
            self.interaction.route_drag_update(x, y)
        {
            // The showcase has no drag-activated actions; validation only.
            return self.interaction.validate_proposal(&proposal).is_ok();
        }
        false
    }

    fn handle_pointer_release(&mut self, x: u16, y: u16) -> bool {
        if let interaction_surface::SurfaceRouteOutcome::Routed(proposal) =
            self.interaction.route_release(x, y)
        {
            // The showcase has no release-activated actions; validation only.
            return self.interaction.validate_proposal(&proposal).is_ok();
        }
        false
    }

    /// Applies a routed activation after revalidating current authority.
    ///
    /// The last visible frame only selects a geometric target; current
    /// application state still decides whether that target is addressable.
    fn apply_routed_activation(
        &mut self,
        proposal: &interaction_surface::RoutedProposal,
        column: u16,
        row: u16,
    ) -> bool {
        if self.interaction.validate_proposal(proposal).is_err() {
            return false;
        }
        let tab_index = self.tab_bar.active_index();
        if proposal.target_id.as_str() == TAB_BAR_TARGET_ID {
            // The bar paints labels of different widths, centred, and only a window of them on
            // narrow terminals: ask it which tab is under the click instead of dividing the
            // bar's width evenly among all tabs.
            let area = rect_from_bounds(proposal.bounds);
            if let Some(index) = self.tab_bar.tab_at(area, None, column) {
                self.switch_tab(index);
                return true;
            }
            return false;
        }
        let Some(targets) = active_tab_pointer_targets(tab_index) else {
            return false;
        };
        let Some(index) = targets
            .iter()
            .position(|target| *target == proposal.target_id.as_str())
        else {
            // Old geometry named a target the current tab no longer owns.
            return false;
        };
        self.focus = index;
        if tab_index == 3 {
            self.handle_sheet_click(column, row, rect_from_bounds(proposal.bounds));
        }
        true
    }

    fn handle_sheet_click(&mut self, x: u16, y: u16, area: Rect) {
        // The widget answers from the layout it paints (block, chrome rows, headers and each
        // column's own width); the old arithmetic assumed equal columns and no border.
        let widget = Spreadsheet::new().block(sheet_block());
        if let Some(addr) = widget.cell_at(area, &self.sheet_state, x, y) {
            handle_action(
                &mut self.sheet_state,
                SheetAction::ClickCell(addr),
                &mut self.sheet_clip,
            );
        }
    }

    fn handle_scroll(&mut self, down: bool) -> bool {
        match self.tab_bar.active_index() {
            0 if self.focus == 2 => {
                if down {
                    self.scrollable.move_down();
                } else {
                    self.scrollable.move_up();
                }
                true
            }
            2 => {
                if down {
                    self.data_table.select_next();
                } else {
                    self.data_table.select_prev();
                }
                true
            }
            3 => {
                let action = if down {
                    SheetAction::MoveDown
                } else {
                    SheetAction::MoveUp
                };
                handle_action(&mut self.sheet_state, action, &mut self.sheet_clip);
                true
            }
            _ => false,
        }
    }
}

// ── Drawing ──────────────────────────────────────────────────────────────────

/// Target identity of the tab bar region.
const TAB_BAR_TARGET_ID: &str = "tabs.bar";
const SHEET_GRID_TARGET_ID: &str = "sheet.grid";

/// Pointer-routable widget targets for one tab in draw order.
///
/// This is the current-authority view the application validates routed
/// proposals against; keyboard focusability can be wider than pointer
/// targeting because some widgets own their own key handling.
fn active_tab_pointer_targets(tab_index: usize) -> Option<&'static [&'static str]> {
    let targets: &[&str] = match tab_index {
        0 => &[
            "widgets.slider",
            "widgets.loader",
            "widgets.list",
            "widgets.grid",
        ],
        1 => &["inputs.text", "inputs.select"],
        2 => &["table.data"],
        3 => &["sheet.grid"],
        9 => &["outline.tree"],
        10 => &["agenda.view"],
        11 => &["datepicker.calendar", "datepicker.time"],
        _ => &[],
    };
    Some(targets)
}

fn rect_from_bounds(bounds: ratcore::pointer_input_routing::PointerRect) -> Rect {
    Rect::new(
        u16::try_from(bounds.x.max(0)).unwrap_or(0),
        u16::try_from(bounds.y.max(0)).unwrap_or(0),
        u16::try_from(bounds.width.max(0)).unwrap_or(0),
        u16::try_from(bounds.height.max(0)).unwrap_or(0),
    )
}

fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(Color::Rgb(100, 149, 237))
    } else {
        Style::default().fg(Color::Rgb(60, 60, 60))
    }
}

fn draw(frame: &mut Frame, app: &mut App) -> interaction_surface::SurfaceCandidate {
    // The model owns the viewport; the frame only bounds what can be written.
    // Clipping keeps a frame that lags behind the last resize from panicking.
    let size = frame
        .area()
        .intersection(Rect::new(0, 0, app.viewport.columns, app.viewport.rows));
    frame.render_widget(Clear, size);

    // One draw pass builds one candidate surface and returns it. The runtime
    // commits it only after this draw returns success, so a failed draw leaves
    // the previous surface routable.
    let mut candidate =
        interaction_surface::SurfaceCandidate::new(interaction_surface::ViewportFacts {
            width: app.viewport.columns,
            height: app.viewport.rows,
        });

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title
            Constraint::Length(1), // tab bar
            Constraint::Min(10),   // content
            Constraint::Length(1), // status bar
        ])
        .split(size);

    // Title bar
    let title = Line::from(vec![
        Span::styled(
            " 🐀 subwayrat ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "widget showcase",
            Style::default().fg(Color::Rgb(140, 140, 140)),
        ),
    ]);
    frame.render_widget(Paragraph::new(title), outer[0]);

    // Tab bar — retained as a hit region above widget regions
    candidate.push_tab_bar_region(outer[1]);
    app.tab_bar.render(frame, outer[1], None);

    // Content area
    let content_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let content_area = content_block.inner(outer[2]);
    frame.render_widget(content_block, outer[2]);

    // Widget regions for the active tab populate the candidate during the
    // same single draw pass.

    match app.tab_bar.active_index() {
        0 => draw_widgets_tab(frame, content_area, app, &mut candidate),
        1 => draw_inputs_tab(frame, content_area, app, &mut candidate),
        2 => draw_table_tab(frame, content_area, app, &mut candidate),
        3 => draw_sheet_tab(frame, content_area, app, &mut candidate),
        4 => draw_markdown_tab(frame, content_area, app),
        5 => draw_editor_tab(frame, content_area, app),
        6 => draw_dialogs_tab(frame, content_area, app),
        7 => draw_tree_tab(frame, content_area, app, &mut candidate),
        8 => draw_tiler_tab(frame, content_area, app, &mut candidate),
        9 => draw_outline_tab(frame, content_area, app, &mut candidate),
        10 => draw_agenda_tab(frame, content_area, app, &mut candidate),
        11 => draw_datepicker_tab(frame, content_area, app, &mut candidate),
        12 => draw_misc_tab(frame, content_area, app),
        EXTRAS_TAB_INDEX => app.extras.draw_data(frame, content_area, &app.theme),
        #[cfg(feature = "typst")]
        tab_shell::TYPST_TAB_INDEX => draw_typst_tab(frame, content_area, app),
        OVERLAYS_TAB_INDEX => app.extras.draw_overlays(frame, content_area, &app.theme),
        PARITY_TAB_INDEX => draw_parity_tab(frame, content_area),
        TERMINAL_IDE_TAB_INDEX => {
            draw_terminal_ide_tab(frame, content_area, &app.terminal_ide_state)
        }
        CHROME_TAB_INDEX => draw_chrome_tab(frame, content_area, app),
        _ => {}
    }

    // The focused widget index becomes the surface focus projection.
    candidate.set_focus_index(app.focus);

    // Status bar
    let mut status = Line::from(vec![
        Span::styled(" Ctrl+←/→", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" tabs  ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled("Tab", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" focus  ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled("Ctrl+q", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" quit  ", Style::default().fg(Color::Rgb(140, 140, 140))),
    ]);
    let last_key_text = format!("last key: {} ", app.last_key);
    status.spans.push(Span::styled(
        last_key_text,
        Style::default().fg(Color::Rgb(80, 80, 80)),
    ));
    frame.render_widget(Paragraph::new(status), outer[3]);

    // Notifications overlay
    for notif in &app.notifications {
        notif.render_themed(frame, size, &app.theme);
    }

    candidate
}

#[cfg(feature = "typst")]
fn draw_typst_tab(frame: &mut Frame, area: Rect, app: &mut App) {
    let image_area = app.typst.paint(area, frame.buffer_mut());
    app.typst.record_image_area(image_area);
}

/// Writes one pending Typst page after a completed draw.
///
/// The update path compiles and prepares; this only moves the cursor to the
/// rectangle the last draw reserved and writes already-prepared bytes. Kitty
/// reuses one caller-owned key, so a page change deletes and replaces its
/// placement. Live replacement, leftover images, and Typst replies reaching
/// stdin remain #36/#48 oracle evidence; this shell does not claim them.
#[cfg(feature = "typst")]
fn emit_typst_preview(app: &mut App, writer: &mut impl io::Write) -> io::Result<()> {
    if app.tab_bar.active_index() != tab_shell::TYPST_TAB_INDEX {
        return Ok(());
    }
    if !app.typst.has_pending_emit() {
        return Ok(());
    }
    if app.typst.write_pending(writer)? {
        writer.flush()?;
    }
    Ok(())
}

fn draw_widgets_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Min(6),
        ])
        .split(cols[0]);

    // Progress bar (auto-animated, not focusable)
    let pb_block = Block::default()
        .title(Span::styled(
            " Progress Bar ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let pb_inner = pb_block.inner(left[0]);
    frame.render_widget(pb_block, left[0]);
    let elapsed = (app.progress * 180.0) as u64;
    let progress = ratcore::validated_values::UnitInterval::try_new(app.progress)
        .expect("showcase animation keeps progress normalized");
    let pb = ProgressBar::new(progress)
        .with_time_labels(
            std::time::Duration::from_secs(elapsed),
            std::time::Duration::from_secs(180),
        )
        .with_percentage(true)
        .with_filled_style(Style::default().fg(Color::Rgb(100, 149, 237)))
        .with_empty_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    pb.render(frame, pb_inner);

    // Slider — focus 0
    let sl_block = Block::default()
        .title(Span::styled(
            " Slider (←/→) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    let sl_inner = sl_block.inner(left[1]);
    frame.render_widget(sl_block, left[1]);
    candidate.push_widget_region("widgets.slider", left[1]); // focus 0
    let sl = Slider::new(app.slider_val)
        .with_left_label("Vol")
        .with_right_label(format!("{:.0}%", app.slider_val * 100.0))
        .with_filled_style(Style::default().fg(Color::Rgb(144, 238, 144)))
        .with_thumb_style(Style::default().fg(Color::White));
    sl.render(frame, sl_inner);

    // Loader — focus 1
    let ld_block = Block::default()
        .title(Span::styled(
            " Loader (←/→ preset, ↑/↓ speed, r reverse) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    let ld_inner = ld_block.inner(left[2]);
    frame.render_widget(ld_block, left[2]);
    candidate.push_widget_region("widgets.loader", left[2]); // focus 1
    let loader_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(ld_inner);
    let loader_spinner = app.loader_spinner();
    Loader::new("Loading data...")
        .with_spinner(loader_spinner.clone())
        .render_themed(frame, loader_rows[0], &app.loader, &app.theme);
    Loader::new("Custom frames")
        .with_spinner(App::custom_loader_spinner())
        .render_themed(frame, loader_rows[1], &app.custom_loader, &app.theme);
    let loader_info = Line::from(vec![
        Span::styled(
            format!("preset: {}", loader_spinner.label()),
            Style::default().fg(Color::Rgb(160, 160, 160)),
        ),
        Span::styled(
            format!("  speed: {}ms", app.loader_interval.as_millis()),
            Style::default().fg(Color::Rgb(120, 120, 120)),
        ),
        Span::styled(
            if app.loader_reversed {
                "  reverse"
            } else {
                "  forward"
            },
            Style::default().fg(Color::Rgb(120, 120, 120)),
        ),
        Span::styled(
            "  custom: [===]",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ),
    ]);
    frame.render_widget(Paragraph::new(loader_info), loader_rows[2]);

    // Scrollable list — focus 2
    let list_block = Block::default()
        .title(Span::styled(
            " ScrollableList (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 2));
    candidate.push_widget_region("widgets.list", left[3]); // focus 2
    app.scrollable.render_ref(frame, left[3], Some(list_block));

    // Right column
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(6)])
        .split(cols[1]);

    let help_block = Block::default()
        .title(Span::styled(
            " Notifications ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let help_inner = help_block.inner(right[0]);
    frame.render_widget(help_block, right[0]);
    let help = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("n", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "  info notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("w", Style::default().fg(Color::Rgb(255, 193, 7))),
            Span::styled(
                "  warning notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("e", Style::default().fg(Color::Rgb(220, 53, 69))),
            Span::styled(
                "  error notification",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Notifications auto-dismiss after a few seconds.",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        )),
    ]);
    frame.render_widget(help, help_inner);

    // Grid select — focus 3
    let grid_block = Block::default()
        .title(Span::styled(
            " GridSelect (arrows) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 3));
    frame.render_widget(grid_block, right[1]);
    candidate.push_widget_region("widgets.grid", right[1]); // focus 3
    app.grid.render_themed(frame, right[1], &app.theme);
}

fn draw_inputs_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Min(8),
        ])
        .split(area);

    // Text input — focus 0
    let input_block = Block::default()
        .title(Span::styled(
            " TextInput ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    candidate.push_widget_region("inputs.text", rows[0]); // focus 0
    app.text_input.render(frame, rows[0], Some(input_block));

    // Label
    let label = Paragraph::new(Line::from(vec![
        Span::styled(
            " Current value: ",
            Style::default().fg(Color::Rgb(140, 140, 140)),
        ),
        Span::styled(
            if app.text_input.value().is_empty() {
                "(empty)"
            } else {
                app.text_input.value()
            },
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    frame.render_widget(label, rows[1]);

    // SelectList — focus 1
    let select_block = Block::default()
        .title(Span::styled(
            " SelectList (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    frame.render_widget(select_block, rows[2]);
    candidate.push_widget_region("inputs.select", rows[2]); // focus 1
    app.select_list.render_themed(frame, rows[2], &app.theme);
}

fn draw_table_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let block = Block::default()
        .title(Span::styled(
            " DataTable (↑/↓ navigate, ←/→ scroll columns) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let table_style = DataTableStyle {
        header_style: Style::default()
            .fg(Color::Rgb(100, 149, 237))
            .add_modifier(Modifier::BOLD),
        selected_style: Style::default()
            .bg(Color::Rgb(40, 50, 70))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        normal_style: Style::default().fg(Color::Rgb(180, 180, 180)),
        truncation_suffix: "…".into(),
        column_spacing: 2,
    };

    let info = app.data_table.info();
    let info_text = format!(
        " {} rows × {} cols | row {} ",
        info.row_count,
        info.column_count,
        app.data_table.selected_index().get() + 1,
    );

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1)])
        .split(area);

    candidate.push_widget_region("table.data", outer[0]); // focus 0
    app.data_table
        .render(frame, outer[0], Some(block), &table_style);

    let info_line = Paragraph::new(Line::from(Span::styled(
        info_text,
        Style::default().fg(Color::Rgb(100, 100, 100)),
    )));
    frame.render_widget(info_line, outer[1]);
}

fn draw_sheet_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(1)])
        .split(area);

    let sheet_style = SheetStyle {
        header_style: Style::default()
            .fg(Color::Rgb(100, 149, 237))
            .add_modifier(Modifier::BOLD),
        cursor_style: Style::default()
            .bg(Color::Rgb(40, 50, 70))
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        selection_style: Style::default()
            .bg(Color::Rgb(30, 40, 60))
            .fg(Color::Rgb(200, 200, 200)),
        cell_style: Style::default().fg(Color::Rgb(180, 180, 180)),
        edit_style: Style::default()
            .fg(Color::Rgb(255, 255, 200))
            .bg(Color::Rgb(50, 50, 80)),
    };

    let widget = Spreadsheet::new().block(sheet_block()).style(sheet_style);
    candidate.push_widget_region(SHEET_GRID_TARGET_ID, outer[0]); // focus 0
    widget.render_ref(outer[0], frame.buffer_mut(), &app.sheet_state);

    // Info line
    let pos = app.sheet_state.cursor.position;
    let editing = if app.sheet_state.edit.editing {
        format!(" editing: {} ", app.sheet_state.edit.buffer)
    } else {
        String::new()
    };
    let info_text = format!(" Cell {pos} {editing}");
    let info_line = Paragraph::new(Line::from(Span::styled(
        info_text,
        Style::default().fg(Color::Rgb(100, 100, 100)),
    )));
    frame.render_widget(info_line, outer[1]);
}

fn draw_markdown_tab(frame: &mut Frame, area: Rect, _app: &App) {
    let md_text = r#"# rat-markdown

Renders **markdown** into styled ratatui `Span`s.

## Features

- **Bold**, *italic*, and ***bold italic***
- `inline code` with background
- ~~strikethrough~~ text
- [Links](https://example.com) are underlined
- Ordered and unordered lists

### Code blocks

```rust
fn main() {
    println!("Hello from a code block!");
}
```

> Blockquotes render with a vertical bar.

### Lists

1. First ordered item
2. Second ordered item
3. Third ordered item

- Unordered item A
- Unordered item B
  - Nested item

---

That horizontal rule above is `---` in source."#;

    let md_style = MarkdownStyle::from_base(Style::default().fg(Color::Rgb(200, 200, 200)));
    let lines = render_markdown(md_text, &md_style, &PlainHighlighter);

    let block = Block::default()
        .title(Span::styled(
            " Markdown Renderer ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_editor_tab(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(
            " Editor (type to edit, arrows to move) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    rat_editor::render_editor(
        frame,
        &app.editor,
        inner,
        "> ",
        Color::Rgb(100, 149, 237),
        "Editor",
    );
}

fn draw_dialogs_tab(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(area);

    // Confirm dialog — focus 0
    let confirm_block = Block::default()
        .title(Span::styled(
            " ConfirmDialog (←/→) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));
    frame.render_widget(confirm_block, cols[0]);
    app.confirm.render_themed(frame, cols[0], &app.theme);

    // Input dialog — focus 1
    let input_block = Block::default()
        .title(Span::styled(
            " InputDialog (type) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));
    frame.render_widget(input_block, cols[1]);
    app.input_dialog.render_themed(frame, cols[1], &app.theme);

    // Tree view — focus 2
    let tree_block = Block::default()
        .title(Span::styled(
            " TreeView (↑/↓) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 2));
    frame.render_widget(tree_block, cols[2]);
    app.tree_view.render_themed(frame, cols[2], &app.theme);
}

/// The spreadsheet tab's frame, shared by drawing and by click hit testing.
fn sheet_block() -> Block<'static> {
    Block::default()
        .title(Span::styled(
            " Spreadsheet (name/formula/status chrome; arrows navigate, Enter edit, Esc cancel) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true))
}

/// Rows the tree tab spends on chrome: the title, tab bar, and status bar, the
/// content block's top border, and the tree pane's own two borders.
const TREE_PANE_CHROME_ROWS: u16 = 6;

/// Rows the tree tab's tree pane gets in a terminal of `viewport` size.
fn tree_pane_height(viewport: ratcore::viewport::Viewport) -> usize {
    usize::from(viewport.rows.saturating_sub(TREE_PANE_CHROME_ROWS))
}

fn draw_tree_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    _candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let tree_block = Block::default()
        .title(Span::styled(
            " rat-tree (j/k navigate, l/h expand/collapse, Space toggle) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));

    let tree_style = RatTreeStyle::default()
        .with_selected_style(
            Style::default()
                .bg(Color::Rgb(40, 50, 70))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .with_normal_style(Style::default().fg(Color::Rgb(180, 180, 180)));

    let tree_widget = RatTree::new(&app.rat_tree_data)
        .style(tree_style)
        .block(tree_block);

    tree_widget.render_ref(cols[0], frame.buffer_mut(), &app.rat_tree_state);

    // Info panel
    let info = app.rat_tree_state.info();
    let cursor_label = info
        .cursor_node_id
        .map(|id| app.rat_tree_data.node_label(id).to_string())
        .unwrap_or_else(|| "(none)".into());
    let cursor_depth = info
        .cursor_depth
        .map(|d: usize| d.to_string())
        .unwrap_or_else(|| "-".into());
    let is_leaf = info
        .cursor_is_leaf
        .map(|b| if b { "yes" } else { "no" })
        .unwrap_or("-");

    let info_block = Block::default()
        .title(Span::styled(
            " Tree Info ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let info_inner = info_block.inner(cols[1]);
    frame.render_widget(info_block, cols[1]);

    let info_lines = vec![
        Line::from(vec![
            Span::styled(
                "Visible rows:  ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(
                format!("{}", info.visible_count),
                Style::default().fg(Color::Rgb(100, 149, 237)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "Cursor node:   ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(cursor_label, Style::default().fg(Color::Rgb(144, 238, 144))),
        ]),
        Line::from(vec![
            Span::styled(
                "Cursor depth:  ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(cursor_depth, Style::default().fg(Color::Rgb(255, 193, 7))),
        ]),
        Line::from(vec![
            Span::styled(
                "Is leaf:       ",
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
            Span::styled(
                is_leaf.to_string(),
                Style::default().fg(Color::Rgb(220, 160, 255)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Keybindings",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("j/↓  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Move down", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("k/↑  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Move up", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("l/→  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Expand", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("h/←  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Collapse", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("Space", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" Toggle", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("p    ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "Go to parent",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("o    ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "First child",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("J/K  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "Next/prev sibling",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("g/G  ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                "First/last row",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
    ];
    frame.render_widget(Paragraph::new(info_lines), info_inner);
}

fn draw_outline_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(area);

    let outline_block = Block::default()
        .title(Span::styled(
            " Outline Editor ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true));

    let outline_widget = Outline::new(OutlineStyle::default()).block(outline_block);
    candidate.push_widget_region("outline.tree", cols[0]);
    outline_widget.render_ref(cols[0], frame.buffer_mut(), &app.outline_state);

    // Help panel
    let help_block = Block::default()
        .title(Span::styled(
            " Keybindings ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let help_inner = help_block.inner(cols[1]);
    frame.render_widget(help_block, cols[1]);

    let help = vec![
        Line::from(vec![
            Span::styled("F5 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Cycle fold", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F6 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Cycle TODO", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F7 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Promote", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F8 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Demote", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F9 ", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled("Fold all", Style::default().fg(Color::Rgb(160, 160, 160))),
        ]),
        Line::from(vec![
            Span::styled("F10", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Unfold all",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("F11", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Move subtree ↑",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled("F12", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(
                " Move subtree ↓",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Headings",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("  {} headings detected", app.outline_state.headings.len()),
            Style::default().fg(Color::Rgb(140, 140, 140)),
        )),
        Line::from(Span::styled(
            format!("  {} total lines", app.outline_state.line_count()),
            Style::default().fg(Color::Rgb(140, 140, 140)),
        )),
    ];
    frame.render_widget(Paragraph::new(help), help_inner);
}

fn draw_agenda_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(5)])
        .split(area);

    // View mode hint
    let mode_str = match app.agenda_state.view_mode() {
        ViewMode::Day => "Day",
        ViewMode::Week => "Week",
        ViewMode::Month => "Month",
    };
    let hint = Paragraph::new(Line::from(vec![
        Span::styled(" View: ", Style::default().fg(Color::Rgb(140, 140, 140))),
        Span::styled(
            mode_str,
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  d", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/day  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("w", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/week  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("m", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled("/month  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("←→", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" day  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("[]", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" week  ", Style::default().fg(Color::Rgb(100, 100, 100))),
        Span::styled("{}", Style::default().fg(Color::Rgb(100, 149, 237))),
        Span::styled(" month", Style::default().fg(Color::Rgb(100, 100, 100))),
    ]));
    frame.render_widget(hint, rows[0]);

    let block = Block::default()
        .title(Span::styled(
            " Agenda ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(true));

    let widget = Agenda::new(AgendaStyle::default()).block(block);
    candidate.push_widget_region("agenda.view", rows[1]);
    widget.render_ref(rows[1], frame.buffer_mut(), &app.agenda_state);
}

fn draw_datepicker_tab(
    frame: &mut Frame,
    area: Rect,
    app: &mut App,
    candidate: &mut interaction_surface::SurfaceCandidate,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(36), Constraint::Min(28)])
        .split(area);

    // Calendar
    let cal_block = Block::default()
        .title(Span::styled(
            " Calendar (arrows, [/] month) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 0));

    let cal_widget = CalendarGrid::new(CalendarStyle::default()).block(cal_block);
    candidate.push_widget_region("datepicker.calendar", cols[0]); // focus 0
    cal_widget.render_ref(cols[0], frame.buffer_mut(), &app.calendar_state);

    // Time + info
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(4),
        ])
        .split(cols[1]);

    let time_block = Block::default()
        .title(Span::styled(
            " Time (↑↓ digits) ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == 1));

    let time_widget = TimeInput::new().block(time_block);
    candidate.push_widget_region("datepicker.time", right[0]); // focus 1
    time_widget.render_ref(right[0], frame.buffer_mut(), &app.time_state);

    let repeater_block = Block::default()
        .title(Span::styled(
            " Repeater ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    frame.render_stateful_widget(
        RepeaterInput::new().block(repeater_block),
        right[1],
        &mut app.repeater_state,
    );

    // Info
    let info_block = Block::default()
        .title(Span::styled(
            " Selection ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let info_inner = info_block.inner(right[2]);
    frame.render_widget(info_block, right[2]);

    let sel = &app.calendar_state.selected;
    let info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Date: ", Style::default().fg(Color::Rgb(140, 140, 140))),
            Span::styled(
                format!("{:04}-{:02}-{:02}", sel.year(), sel.month(), sel.day()),
                Style::default().fg(Color::Rgb(100, 149, 237)),
            ),
        ]),
        Line::from(vec![
            Span::styled("Time: ", Style::default().fg(Color::Rgb(140, 140, 140))),
            Span::styled(
                app.time_state.to_string(),
                Style::default().fg(Color::Rgb(144, 238, 144)),
            ),
        ]),
    ]);
    frame.render_widget(info, info_inner);
}

fn draw_parity_tab(frame: &mut Frame, area: Rect) {
    let summary = built_in_fixture_parity_summary();
    let mut lines = parity_showcase_lines(&summary);
    lines.extend(arlan_vault::preview_lines());
    let text = lines.join("\n");
    let block = Block::default()
        .title(Span::styled(
            PARITY_TAB_TITLE,
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CHROME_BORDER));
    frame.render_widget(
        Paragraph::new(text)
            .block(block)
            .style(Style::default().fg(CHROME_TEXT))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn parity_showcase_lines(summary: &FixtureParitySummary) -> Vec<String> {
    let mut lines = vec![
        format!(
            "Status: {}",
            if summary.is_valid() {
                PARITY_STATUS_OK
            } else {
                PARITY_STATUS_ISSUES
            }
        ),
        "".to_string(),
        "Fixture parity rows".to_string(),
    ];
    for row in &summary.rows {
        lines.push(format!(
            "• {} [{}] — {}",
            row.fixture_id, row.family, row.status
        ));
        lines.push(format!("  Subwayrat: {}", row.subwayrat));
        lines.push(format!("  Meteorite: {}", row.meteorite));
        lines.push(format!("  Docs: {}", row.documentation_target));
    }
    if !summary.edge_states.is_empty() {
        lines.push("".to_string());
        lines.push("Edge states".to_string());
        for state in &summary.edge_states {
            lines.push(format!(
                "• {} :: {} [{}] — {}",
                state.fixture_id, state.state_id, state.kind, state.label
            ));
            lines.push(format!("  Subwayrat: {}", state.subwayrat));
            lines.push(format!("  Meteorite: {}", state.meteorite));
            lines.push(format!("  Diagnostics: {}", state.diagnostics));
        }
    }
    if !summary.issues.is_empty() || !summary.edge_issues.is_empty() {
        lines.push("".to_string());
        lines.push("Diagnostics".to_string());
        lines.extend(
            summary
                .issues
                .iter()
                .map(|issue| format!("• {:?}: {} — {}", issue.code, issue.subject, issue.message)),
        );
        lines.extend(summary.edge_issues.iter().map(|issue| {
            format!(
                "• edge {:?}: {} / {} — {}",
                issue.code, issue.fixture_id, issue.subject, issue.message
            )
        }));
    }
    lines
}

fn draw_misc_tab(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(16), Constraint::Min(4)])
        .split(area);

    let crate_block = Block::default()
        .title(Span::styled(
            " subwayrat crates ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let crate_inner = crate_block.inner(rows[0]);
    frame.render_widget(crate_block, rows[0]);

    let crates_text = vec![
        Line::from(vec![
            Span::styled(
                "rat-widgets     ",
                Style::default()
                    .fg(Color::Rgb(100, 149, 237))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Dialogs, spinner, notifications, tree view, scroll, sliders, tabs",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-chrome      ",
                Style::default()
                    .fg(Color::Rgb(180, 220, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Overlay placement, backdrop dimming, border/title chrome",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-editor      ",
                Style::default()
                    .fg(Color::Rgb(144, 238, 144))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Multi-line text editor with history",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-table       ",
                Style::default()
                    .fg(Color::Rgb(255, 193, 7))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Scrollable data table with auto column sizing",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-spreadsheet ",
                Style::default()
                    .fg(Color::Rgb(255, 200, 160))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Editable spreadsheet with name box, formula bar, selection status, formulas, and cell navigation",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-markdown    ",
                Style::default()
                    .fg(Color::Rgb(220, 160, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Markdown to ratatui Spans with syntax highlighting",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-diff        ",
                Style::default()
                    .fg(Color::Rgb(255, 127, 80))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "In-process unified diff viewer",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-streaming   ",
                Style::default()
                    .fg(Color::Rgb(0, 200, 180))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Streaming output buffer with head/tail truncation",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-canvas      ",
                Style::default()
                    .fg(Color::Rgb(255, 100, 100))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Infinite canvas viewport with pan/zoom",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-nodegraph   ",
                Style::default()
                    .fg(Color::Rgb(112, 128, 144))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Node-based graph editor with typed ports and auto-layout",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-tree        ",
                Style::default()
                    .fg(Color::Rgb(80, 200, 120))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Interactive tree navigation with keymap integration",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-outline     ",
                Style::default()
                    .fg(Color::Rgb(255, 160, 100))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Folding structured editor with heading hierarchy",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-agenda      ",
                Style::default()
                    .fg(Color::Rgb(200, 160, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Day/week/month agenda views with filters",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-datepicker  ",
                Style::default()
                    .fg(Color::Rgb(100, 200, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Calendar grid, time input, repeater input",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-typst       ",
                Style::default()
                    .fg(Color::Rgb(160, 220, 220))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Typst exporter backend for docs and visual snapshots",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "Extras tab      ",
                Style::default()
                    .fg(Color::Rgb(80, 80, 80))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "fuzzy, backlinks, leaderkey, capture, streaming, nodegraph, diff",
                Style::default().fg(Color::Rgb(100, 100, 100)),
            ),
        ]),
    ];
    frame.render_widget(Paragraph::new(crates_text), crate_inner);

    let lower = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Min(28)])
        .split(rows[1]);

    let theme_block = Block::default()
        .title(Span::styled(
            " WidgetTheme Colors ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let theme_inner = theme_block.inner(lower[0]);
    frame.render_widget(theme_block, lower[0]);

    let swatch = |label: &str, color: Color| -> Vec<Span<'static>> {
        vec![
            Span::styled("██ ", Style::default().fg(color)),
            Span::styled(
                format!("{label:<16}"),
                Style::default().fg(Color::Rgb(180, 180, 180)),
            ),
        ]
    };

    let t = &app.theme;
    let color_lines = vec![
        Line::from(
            [
                swatch("primary", t.primary),
                swatch("secondary", t.secondary),
                swatch("success", t.success),
            ]
            .concat(),
        ),
        Line::from(
            [
                swatch("warning", t.warning),
                swatch("error", t.error),
                swatch("text", t.text),
            ]
            .concat(),
        ),
        Line::from(
            [
                swatch("text_muted", t.text_muted),
                swatch("text_disabled", t.text_disabled),
                swatch("border_focused", t.border_focused),
            ]
            .concat(),
        ),
    ];
    frame.render_widget(Paragraph::new(color_lines), theme_inner);

    let preview_block = Block::default()
        .title(Span::styled(
            " Overlay Preview ",
            Style::default()
                .fg(Color::Rgb(180, 220, 255))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let preview_inner = preview_block.inner(lower[1]);
    frame.render_widget(preview_block, lower[1]);

    if preview_inner.width == 0 || preview_inner.height == 0 {
        return;
    }

    let preview_background = vec![
        Line::from(vec![
            Span::styled("workspace/", Style::default().fg(Color::Rgb(110, 110, 110))),
            Span::styled(
                "src/main.rs",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(144, 238, 144))),
            Span::styled(
                "Search ready",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(255, 193, 7))),
            Span::styled(
                "3 draft actions",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(220, 53, 69))),
            Span::styled(
                "1 conflict to resolve",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(preview_background).wrap(Wrap { trim: false }),
        preview_inner,
    );

    let model = OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Percent(88))
        .with_height(OverlaySize::Fixed(7))
        .with_title(" Overlay ")
        .with_backdrop(true)
        .with_clear(true);
    let style = OverlayStyle::default()
        .with_border(Style::default().fg(Color::Rgb(180, 220, 255)))
        .with_title(
            Style::default()
                .fg(Color::Rgb(180, 220, 255))
                .add_modifier(Modifier::BOLD),
        )
        .with_backdrop(Style::default().bg(Color::Rgb(14, 17, 24)))
        .with_fill(
            Style::default()
                .fg(Color::Rgb(220, 220, 220))
                .bg(Color::Rgb(28, 32, 44)),
        );
    let layout = overlay_frame(frame, preview_inner, &model, &style);

    if layout.inner.width == 0 || layout.inner.height == 0 {
        return;
    }

    let effect_line = effects::terminal_effect_demo_frames().first().map_or_else(
        || "effect unavailable".to_string(),
        |frame| {
            format!(
                "{} {} id={} progress={} alpha={} target={} features={} diagnostics={}",
                frame.renderer,
                frame.implementation,
                frame.animation_id,
                frame.progress,
                frame.tachyonfx_alpha,
                frame.target_scope,
                frame.feature_policy,
                frame.diagnostics.len()
            )
        },
    );
    let overlay_body = Paragraph::new(vec![
        Line::from(Span::styled(
            "Centered layout + returned inner rect.",
            Style::default().fg(Color::Rgb(220, 220, 220)),
        )),
        Line::from(vec![
            Span::styled("anchor:", Style::default().fg(Color::Rgb(180, 220, 255))),
            Span::styled(" center  ", Style::default().fg(Color::Rgb(220, 220, 220))),
            Span::styled("size:", Style::default().fg(Color::Rgb(180, 220, 255))),
            Span::styled(" 88% × 7", Style::default().fg(Color::Rgb(220, 220, 220))),
        ]),
        Line::from(Span::styled(
            effect_line,
            Style::default().fg(Color::Rgb(144, 238, 144)),
        )),
    ])
    .wrap(Wrap { trim: true });
    frame.render_widget(overlay_body, layout.inner);
}

fn draw_terminal_ide_tab(frame: &mut Frame, area: Rect, state: &TerminalIdeShowcaseState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let config = terminal_ide_showcase_config(area.width, area.height);
    let model = build_terminal_ide_showcase_model(config, IdeAdapterSet::all_available());

    draw_terminal_ide_project(
        frame,
        terminal_ide_rect(area, model.shell.regions.navigation),
        &model,
        state,
    );
    draw_terminal_ide_main(
        frame,
        terminal_ide_rect(area, model.shell.regions.main),
        &model,
        state,
    );
    draw_terminal_ide_auxiliary(
        frame,
        terminal_ide_rect(area, model.shell.regions.auxiliary),
        &model,
        state,
    );
    draw_terminal_ide_command(
        frame,
        terminal_ide_rect(area, model.shell.regions.command),
        &model,
        state,
    );
    draw_terminal_ide_status(
        frame,
        terminal_ide_rect(area, model.shell.regions.status),
        &model,
        state,
    );
}

fn draw_terminal_ide_project(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let tree = SimpleTree::new(model.project_entries.clone());
    let mut tree_state = terminal_ide_tree_state(&tree, state.selected_project);
    let block = Block::default()
        .title(Span::styled(
            " Project ",
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Project,
            CHROME_ACCENT,
        ));
    let widget = RatTree::new(&tree)
        .style(RatTreeStyle::default())
        .block(block);
    frame.render_stateful_widget(widget, area, &mut tree_state);
}

fn draw_terminal_ide_main(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(TERMINAL_IDE_MAIN_EDITOR_PERCENT),
            Constraint::Percentage(TERMINAL_IDE_MAIN_DIFF_PERCENT),
        ])
        .split(area);

    draw_terminal_ide_editor(frame, rows[0], model, state);
    draw_terminal_ide_diff(frame, rows[1], model, state);
}

fn draw_terminal_ide_editor(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            format!(
                " Editor · {} ",
                terminal_ide_project_label(model, state.selected_project),
            ),
            Style::default()
                .fg(CHROME_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Editor,
            CHROME_PRIMARY,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .editor_lines
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::default().fg(CHROME_TEXT))))
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_diff(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Diff ",
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Editor,
            CHROME_WARNING,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .diff_lines
        .iter()
        .map(terminal_ide_diff_line)
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_auxiliary(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(TERMINAL_IDE_PREVIEW_PERCENT),
            Constraint::Percentage(TERMINAL_IDE_DIAGNOSTICS_PERCENT),
        ])
        .split(area);

    draw_terminal_ide_preview(frame, rows[0], model, state);
    draw_terminal_ide_diagnostics(frame, rows[1], model, state);
}

fn draw_terminal_ide_preview(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Markdown Preview ",
            Style::default()
                .fg(CHROME_SUCCESS)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Preview,
            CHROME_SUCCESS,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if !state.preview_visible {
        let hidden = Paragraph::new(Line::from(Span::styled(
            "Preview hidden — press Ctrl+m to show it.",
            Style::default().fg(CHROME_MUTED),
        )));
        frame.render_widget(hidden, inner);
        return;
    }

    let style = MarkdownStyle::from_base(Style::default().fg(CHROME_TEXT));
    let lines = render_markdown(&model.preview_markdown, &style, &PlainHighlighter);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_diagnostics(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Diagnostics + Tasks ",
            Style::default()
                .fg(CHROME_ERROR)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Diagnostics,
            CHROME_ERROR,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines = vec![Line::from(vec![
        Span::styled("status: ", Style::default().fg(CHROME_PRIMARY)),
        Span::styled(state.task_status.clone(), Style::default().fg(CHROME_TEXT)),
    ])];

    lines.extend(model.shell.issues.iter().map(|issue| {
        Line::from(vec![
            Span::styled("! ", Style::default().fg(CHROME_ERROR)),
            Span::styled(issue.subject.clone(), Style::default().fg(CHROME_ACCENT)),
            Span::styled(": ", Style::default().fg(CHROME_MUTED)),
            Span::styled(issue.message.clone(), Style::default().fg(CHROME_TEXT)),
        ])
    }));

    if model.shell.issues.is_empty() {
        lines.push(Line::from(Span::styled(
            "✓ adapters available; no shell diagnostics",
            Style::default().fg(CHROME_SUCCESS),
        )));
    }

    lines.extend(model.task_output.iter().map(|task| {
        Line::from(vec![
            Span::styled("$ ", Style::default().fg(CHROME_PRIMARY)),
            Span::styled(task.clone(), Style::default().fg(CHROME_TEXT)),
        ])
    }));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_terminal_ide_command(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Shared Commands ",
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(terminal_ide_panel_border(
            state.focus == TerminalIdePanel::Commands,
            CHROME_ACCENT,
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = model
        .shell
        .commands
        .palette
        .iter()
        .enumerate()
        .map(|(index, item)| terminal_ide_command_line(index, item, state.selected_command))
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_terminal_ide_status(
    frame: &mut Frame,
    area: Rect,
    model: &TerminalIdeShowcaseModel,
    state: &TerminalIdeShowcaseState,
) {
    let issue_count = model.shell.issues.len();
    let palette_count = model.shell.commands.palette.len();
    let status = StatusBar::new()
        .with_left(vec![
            Span::styled(" Terminal IDE ", Style::default().fg(CHROME_ACCENT)),
            Span::styled(model.status_label(), Style::default().fg(CHROME_SUCCESS)),
            Span::styled(
                format!(" · {} ", state.focus.label()),
                Style::default().fg(CHROME_PRIMARY),
            ),
        ])
        .with_center(vec![Span::styled(
            format!(
                "{} · {} actions · {issue_count} diagnostics",
                terminal_ide_project_label(model, state.selected_project),
                palette_count,
            ),
            Style::default().fg(CHROME_MUTED),
        )])
        .with_right(vec![Span::styled(
            state.task_status.clone(),
            Style::default().fg(CHROME_TEXT),
        )])
        .with_background(Style::default().bg(CHROME_DIM_BG));
    render_status_bar(frame, area, &status);
}

fn terminal_ide_tree_state(
    tree: &SimpleTree,
    selected_project: TerminalIdeProjectId,
) -> RatTreeState {
    let mut state = RatTreeState::new(tree);
    state.expanded.extend([
        TERMINAL_IDE_PROJECT_ROOT_ID,
        TERMINAL_IDE_PROJECT_SRC_ID,
        TERMINAL_IDE_PROJECT_DOCS_ID,
    ]);
    state.recompute(tree);
    if let Some(position) = state
        .visible_rows
        .iter()
        .position(|row| row.node_id == selected_project)
    {
        state.cursor = position;
    }
    state
}

fn terminal_ide_panel_border(active: bool, color: Color) -> Style {
    if active {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(CHROME_BORDER)
    }
}

fn terminal_ide_command_line(
    index: usize,
    item: &ratcore::action_registry::CommandPaletteItemProjection,
    selected_command: usize,
) -> Line<'static> {
    let labels = item
        .bindings
        .iter()
        .filter(|binding| binding.state == ratcore::action_registry::BindingInspectionState::Winner)
        .map(|binding| binding.sequence_label.as_str())
        .collect::<Vec<_>>();
    let shortcut = if labels.is_empty() {
        "—".to_string()
    } else {
        labels.join(", ")
    };
    let state = if item.enabled { "enabled" } else { "disabled" };
    let selected = index == selected_command;
    let marker = if selected { "▸ " } else { "  " };
    let label_style = if selected {
        Style::default()
            .fg(CHROME_ACCENT)
            .add_modifier(Modifier::BOLD)
    } else if item.enabled {
        Style::default().fg(CHROME_TEXT)
    } else {
        Style::default().fg(CHROME_DISABLED)
    };
    Line::from(vec![
        Span::styled(marker, Style::default().fg(CHROME_PRIMARY)),
        Span::styled(
            format!("{shortcut:<10}"),
            Style::default().fg(CHROME_PRIMARY),
        ),
        Span::styled(format!("{:<18}", item.label), label_style),
        Span::styled(
            format!("{} · {state}", item.category),
            Style::default().fg(CHROME_MUTED),
        ),
    ])
}

fn terminal_ide_diff_line(line: &TerminalIdeDiffLine) -> Line<'static> {
    let style = match line.kind {
        TerminalIdeDiffKind::Header => Style::default().fg(CHROME_ACCENT),
        TerminalIdeDiffKind::Context => Style::default().fg(CHROME_MUTED),
        TerminalIdeDiffKind::Added => Style::default().fg(CHROME_SUCCESS),
        TerminalIdeDiffKind::Removed => Style::default().fg(CHROME_ERROR),
    };
    Line::from(Span::styled(line.text.clone(), style))
}

fn terminal_ide_rect(origin: Rect, rect: IdeRect) -> Rect {
    Rect::new(
        origin.x.saturating_add(rect.x),
        origin.y.saturating_add(rect.y),
        rect.width,
        rect.height,
    )
}

fn draw_chrome_tab(frame: &mut Frame, area: Rect, _app: &App) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_HEADER_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(area);

    draw_chrome_header(frame, rows[0]);

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(CHROME_LEFT_COLUMN_PERCENT),
            Constraint::Percentage(CHROME_RIGHT_COLUMN_PERCENT),
        ])
        .split(rows[1]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOP_ROW_HEIGHT),
            Constraint::Length(CHROME_MIDDLE_ROW_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(columns[0]);
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOP_ROW_HEIGHT),
            Constraint::Min(CHROME_MIN_BOTTOM_ROW_HEIGHT),
        ])
        .split(columns[1]);

    draw_chrome_menus_panel(frame, left[0]);
    draw_chrome_controls_panel(frame, left[1]);
    draw_chrome_split_overlay_panel(frame, left[2]);
    draw_chrome_context_tooltip_panel(frame, right[0]);
    draw_chrome_dialog_panel(frame, right[1]);
}

fn draw_chrome_header(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" rat-chrome structural primitives ", CHROME_ACCENT);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = vec![
        Line::from(vec![
            Span::styled("OS-style chrome: ", Style::default().fg(CHROME_TEXT)),
            Span::styled(
                "title/menu/context/toolbar/status/breadcrumb/tooltip/split/dialog",
                Style::default().fg(CHROME_ACCENT),
            ),
        ]),
        Line::from(vec![Span::styled(
            "Models stay pure; renderers return layout rects for app-owned content.",
            Style::default().fg(CHROME_MUTED),
        )]),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn draw_chrome_menus_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Title bar + menu system ", CHROME_ACCENT);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TITLE_BAR_HEIGHT),
            Constraint::Length(CHROME_MENU_BAR_HEIGHT),
            Constraint::Min(CHROME_MENU_BAR_HEIGHT),
        ])
        .split(inner);

    let title_model = TitleBarModel::new("rat-chrome workspace")
        .with_alignment(TitleAlignment::Center)
        .with_indicators(["−", "□", "×"])
        .with_focused_indicator(CHROME_TITLE_FOCUSED_INDICATOR_INDEX);
    render_title_bar(
        frame,
        rows[0],
        &title_model,
        &TitleBarStyle::default()
            .with_background(Style::default().bg(CHROME_DIM_BG))
            .with_focused_indicator(
                Style::default()
                    .fg(CHROME_ERROR)
                    .add_modifier(Modifier::BOLD),
            ),
    );

    let mut menu_model = chrome_menu_model();
    menu_model.open();
    menu_model.move_down();
    let menu_layout = render_menu_bar(frame, rows[1], &menu_model, &chrome_menu_bar_style());

    let helper = Paragraph::new(vec![
        Line::from(Span::styled(
            "Dropdown width is content-driven; disabled/separator rows are skipped by navigation.",
            Style::default().fg(CHROME_MUTED),
        )),
        Line::from(Span::styled(
            "Submenus share MenuItem/MenuNav with context menus.",
            Style::default().fg(CHROME_MUTED),
        )),
    ])
    .wrap(Wrap { trim: true });
    frame.render_widget(helper, rows[2]);

    if let Some(anchor) = menu_layout.labels.first() {
        let dropdown_area = dropdown_area_below(
            inner,
            anchor.rect,
            menu_model.active_items(),
            CHROME_MENU_DROPDOWN_MIN_WIDTH,
        );
        render_dropdown(
            frame,
            dropdown_area,
            menu_model.active_items(),
            &menu_model.nav,
            &chrome_dropdown_style(),
        );
    }
}

fn draw_chrome_controls_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Toolbar + status + breadcrumb ", CHROME_SUCCESS);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(CHROME_TOOLBAR_ROW_HEIGHT),
            Constraint::Length(CHROME_STATUS_ROW_HEIGHT),
            Constraint::Length(CHROME_BREADCRUMB_ROW_HEIGHT),
            Constraint::Min(CHROME_TOOLBAR_ROW_HEIGHT),
        ])
        .split(inner);

    let mut toolbar = chrome_toolbar_model();
    render_toolbar(frame, rows[0], &mut toolbar, &chrome_toolbar_style());

    let status = StatusBar::new()
        .with_left(vec![Span::styled(
            " main ",
            Style::default().fg(CHROME_SUCCESS),
        )])
        .with_center(vec![Span::styled(
            "rat-chrome ready",
            Style::default().fg(CHROME_ACCENT),
        )])
        .with_right(vec![Span::styled(
            "0 errors ",
            Style::default().fg(CHROME_WARNING),
        )])
        .with_background(Style::default().bg(CHROME_DIM_BG));
    render_status_bar(frame, rows[1], &status);

    let breadcrumb =
        BreadcrumbModel::new(["workspace", "subwayrat", "rat-chrome", "src", "lib.rs"])
            .with_active(CHROME_BREADCRUMB_ACTIVE_INDEX);
    render_breadcrumb(frame, rows[2], &breadcrumb, &chrome_breadcrumb_style());

    let helper = Paragraph::new(vec![Line::from(Span::styled(
        "Toolbar overflow scrolls to focused items; breadcrumbs truncate from the left.",
        Style::default().fg(CHROME_MUTED),
    ))])
    .wrap(Wrap { trim: true });
    frame.render_widget(helper, rows[3]);
}

fn draw_chrome_split_overlay_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Split pane + overlay frame ", CHROME_PRIMARY);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let split = SplitPaneModel::new(DividerPos::Ratio(CHROME_SPLIT_RATIO))
        .with_orientation(SplitOrientation::Horizontal)
        .with_min_sizes(CHROME_SPLIT_MIN_PANE, CHROME_SPLIT_MIN_PANE);
    let regions = render_split_pane(
        frame,
        inner,
        &split,
        &SplitPaneStyle::default_for_orientation(SplitOrientation::Horizontal)
            .with_divider(Style::default().fg(CHROME_PRIMARY)),
    );

    render_split_child(frame, regions.first, "first child", CHROME_SUCCESS);
    render_split_child(frame, regions.second, "second child", CHROME_WARNING);

    let overlay_model = OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Percent(CHROME_SPLIT_OVERLAY_WIDTH_PERCENT))
        .with_height(OverlaySize::Fixed(CHROME_SPLIT_OVERLAY_HEIGHT))
        .with_title(" Overlay ")
        .with_clear(true)
        .with_backdrop(true);
    let overlay_layout = overlay_frame(
        frame,
        regions.first,
        &overlay_model,
        &chrome_overlay_style(),
    );
    frame.render_widget(
        Paragraph::new("returned inner rect")
            .style(Style::default().fg(CHROME_TEXT))
            .wrap(Wrap { trim: true }),
        overlay_layout.inner,
    );
}

fn draw_chrome_context_tooltip_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Context menu + tooltip ", CHROME_WARNING);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                "Context menu repositions inside the viewport.",
                Style::default().fg(CHROME_MUTED),
            )),
            Line::from(Span::styled(
                "Tooltip wraps and flips vertically near the bottom edge.",
                Style::default().fg(CHROME_MUTED),
            )),
        ])
        .wrap(Wrap { trim: true }),
        inner,
    );

    let anchor = ContextMenuAnchor::new(
        inner.x.saturating_add(CHROME_CONTEXT_ANCHOR_X_OFFSET),
        inner.y.saturating_add(CHROME_CONTEXT_ANCHOR_Y_OFFSET),
    );
    let mut context = ContextMenuModel::new(chrome_context_items());
    context.show(anchor);
    context.move_down();
    render_context_menu_with_min_width(
        frame,
        inner,
        &context,
        &chrome_dropdown_style(),
        CHROME_CONTEXT_MIN_WIDTH,
    );

    let tooltip = Tooltip::new("Wrapped tooltip text from rat-chrome")
        .with_anchor(TooltipAnchor::new(
            inner.x.saturating_add(CHROME_TOOLTIP_ANCHOR_X_OFFSET),
            inner.y.saturating_add(CHROME_TOOLTIP_ANCHOR_Y_OFFSET),
        ))
        .with_max_width(CHROME_TOOLTIP_MAX_WIDTH)
        .with_border(TooltipBorder::Plain);
    render_tooltip(frame, inner, &tooltip, &chrome_tooltip_style());
}

fn draw_chrome_dialog_panel(frame: &mut Frame, area: Rect) {
    let block = chrome_block(" Dialog frame ", CHROME_ERROR);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    frame.render_widget(
        Paragraph::new("The dialog dims its local viewport and returns a content rect.")
            .style(Style::default().fg(CHROME_MUTED))
            .wrap(Wrap { trim: true }),
        inner,
    );

    let dialog = DialogModel::new("Publish changes", ["Cancel", "Push"])
        .with_size(DialogSize::Percent {
            width: CHROME_DIALOG_WIDTH_PERCENT,
            height: CHROME_DIALOG_HEIGHT_PERCENT,
        })
        .with_focused_button(CHROME_DIALOG_PRIMARY_BUTTON_INDEX)
        .with_dim(true);
    let layout = render_dialog_frame(frame, inner, &dialog, &chrome_dialog_style());
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                "8 commits ready",
                Style::default().fg(CHROME_TEXT),
            )),
            Line::from(Span::styled(
                "origin/main",
                Style::default().fg(CHROME_ACCENT),
            )),
        ])
        .wrap(Wrap { trim: true }),
        layout.content,
    );
}

fn chrome_block(title: &'static str, color: Color) -> Block<'static> {
    Block::default()
        .title(Span::styled(
            title,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CHROME_BORDER))
}

fn chrome_menu_model() -> MenuBarModel {
    MenuBarModel::from_menus([
        (
            "File",
            vec![
                MenuItem::action_with_accel("Open", "Ctrl+O"),
                MenuItem::separator(),
                MenuItem::action_with_accel("Save", "Ctrl+S"),
                MenuItem::disabled_action("Publish"),
                MenuItem::submenu("Recent", vec![MenuItem::action("rats")]),
            ],
        ),
        ("Edit", vec![MenuItem::action("Undo")]),
        ("View", vec![MenuItem::action("Toggle Sidebar")]),
    ])
}

fn chrome_context_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action("Open"),
        MenuItem::action("Rename"),
        MenuItem::separator(),
        MenuItem::submenu("More", vec![MenuItem::action("Reveal in tree")]),
    ]
}

fn chrome_toolbar_model() -> ToolbarModel {
    let mut toolbar = ToolbarModel::new(vec![
        ToolbarItem::icon_button("⟳", "Refresh"),
        ToolbarItem::icon_toggle("★", "Pin"),
        ToolbarItem::separator(),
        ToolbarItem::button("Build"),
        ToolbarItem::button("Run"),
    ]);
    toolbar.set_toggled(CHROME_TOOLBAR_TOGGLE_INDEX, true);
    toolbar.set_focus(CHROME_TOOLBAR_FOCUS_INDEX);
    toolbar
}

fn chrome_menu_bar_style() -> MenuBarStyle {
    MenuBarStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_label(Style::default().fg(CHROME_MUTED))
        .with_active_label(
            Style::default()
                .fg(CHROME_TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .with_open_label(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
}

fn chrome_dropdown_style() -> DropdownStyle {
    DropdownStyle::default()
        .with_background(Style::default().bg(CHROME_PANEL_BG))
        .with_border(Style::default().fg(CHROME_ACCENT))
        .with_selected_item(Style::default().fg(CHROME_DIM_BG).bg(CHROME_ACCENT))
        .with_disabled_item(Style::default().fg(CHROME_DISABLED))
        .with_separator(Style::default().fg(CHROME_BORDER))
}

fn chrome_toolbar_style() -> ToolbarStyle {
    ToolbarStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_item(Style::default().fg(CHROME_TEXT))
        .with_focused_item(
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        )
        .with_toggled_item(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_separator(Style::default().fg(CHROME_BORDER))
        .with_overflow(Style::default().fg(CHROME_WARNING))
}

fn chrome_breadcrumb_style() -> BreadcrumbStyle {
    BreadcrumbStyle::default()
        .with_background(Style::default().bg(CHROME_DIM_BG))
        .with_segment(Style::default().fg(CHROME_MUTED))
        .with_active_segment(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_separator(Style::default().fg(CHROME_BORDER))
        .with_ellipsis(Style::default().fg(CHROME_DISABLED))
}

fn chrome_overlay_style() -> OverlayStyle {
    OverlayStyle::default()
        .with_border(Style::default().fg(CHROME_ACCENT))
        .with_title(
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .with_backdrop(Style::default().bg(CHROME_DIM_BG))
        .with_fill(Style::default().fg(CHROME_TEXT).bg(CHROME_FILL_BG))
}

fn chrome_tooltip_style() -> TooltipStyle {
    TooltipStyle::default()
        .with_background(Style::default().bg(CHROME_FILL_BG))
        .with_text(Style::default().fg(CHROME_TEXT))
        .with_border(Style::default().fg(CHROME_WARNING))
}

fn chrome_dialog_style() -> DialogStyle {
    DialogStyle::default()
        .with_background(Style::default().bg(CHROME_PANEL_BG))
        .with_border(Style::default().fg(CHROME_ERROR))
        .with_title(
            Style::default()
                .fg(CHROME_ERROR)
                .add_modifier(Modifier::BOLD),
        )
        .with_focused_button(
            Style::default()
                .fg(CHROME_WARNING)
                .add_modifier(Modifier::BOLD),
        )
        .with_dim(Style::default().bg(CHROME_DIM_BG))
}

fn render_split_child(frame: &mut Frame, area: Rect, label: &'static str, color: Color) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(Span::styled(
            format!(" {label} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new("child Rect returned by split pane")
            .style(Style::default().fg(CHROME_MUTED)),
        inner,
    );
}

// ── Tiler tab ────────────────────────────────────────────────────────────────

fn tiler_column_fixed_width(strip: &Strip, col: usize) -> u16 {
    match strip.columns().get(col).map(|c| c.width_constraint) {
        Some(SizeConstraint::Fixed(w)) => w,
        _ => 30,
    }
}

fn init_tiler(app: &mut App) {
    let panels: &[(&str, Color, usize, SizeConstraint)] = &[
        (
            "Files",
            Color::Rgb(100, 149, 237),
            0,
            SizeConstraint::default(),
        ),
        (
            "Editor",
            Color::Rgb(144, 238, 144),
            1,
            SizeConstraint::Proportion(2.0),
        ),
        (
            "Terminal",
            Color::Rgb(255, 193, 7),
            1,
            SizeConstraint::Proportion(1.0),
        ),
        (
            "Preview",
            Color::Rgb(220, 160, 255),
            2,
            SizeConstraint::default(),
        ),
        (
            "Git",
            Color::Rgb(255, 127, 80),
            3,
            SizeConstraint::default(),
        ),
        (
            "Tests",
            Color::Rgb(0, 200, 180),
            4,
            SizeConstraint::default(),
        ),
        (
            "Logs",
            Color::Rgb(255, 100, 100),
            5,
            SizeConstraint::default(),
        ),
    ];

    for &(name, color, col, hc) in panels {
        let id = app
            .tiler_strip
            .insert_window(col, usize::MAX, SizeConstraint::default(), hc);
        app.tiler_windows.push((id, name.into(), color));
        app.tiler_next_panel += 1;
    }
    // Fixed-width columns so the strip extends beyond the viewport and scrolls.
    app.tiler_strip.resize_column(0, SizeConstraint::Fixed(18));
    app.tiler_strip.resize_column(1, SizeConstraint::Fixed(40));
    app.tiler_strip.resize_column(2, SizeConstraint::Fixed(30));
    app.tiler_strip.resize_column(3, SizeConstraint::Fixed(28));
    app.tiler_strip.resize_column(4, SizeConstraint::Fixed(28));
    app.tiler_strip.resize_column(5, SizeConstraint::Fixed(24));

    if let Some((id, _, _)) = app.tiler_windows.iter().find(|(_, n, _)| n == "Editor") {
        app.tiler_strip.focus_set(*id);
    }
}

fn draw_tiler_tab(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    _candidate: &mut interaction_surface::SurfaceCandidate,
) {
    if area.height < 5 || area.width < 20 {
        return;
    }

    // Reserve 3 rows for header + keybinds, 1 row for scroll bar.
    let header_h: u16 = 3;
    let scrollbar_h: u16 = 1;
    let panel_h = area.height.saturating_sub(header_h + scrollbar_h);

    // Header.
    let focused_name = app
        .tiler_strip
        .focused()
        .and_then(|fid| app.tiler_windows.iter().find(|(id, _, _)| *id == fid))
        .map(|(_, n, _)| n.as_str())
        .unwrap_or("none");
    let col_count = app.tiler_strip.column_count();
    let win_count = app.tiler_windows.len();

    let header = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                " Scroll Tiler ",
                Style::default()
                    .fg(Color::Rgb(100, 149, 237))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {win_count} panels  {col_count} columns  focused: {focused_name}"),
                Style::default().fg(Color::Rgb(140, 140, 140)),
            ),
        ]),
        Line::from(vec![
            Span::styled(" ←→", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" move  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("↑↓", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" stack  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("a", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" add  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("s", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" split  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("x", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" close  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("[]", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" resize  ", Style::default().fg(Color::Rgb(100, 100, 100))),
            Span::styled("Home/End", Style::default().fg(Color::Rgb(100, 149, 237))),
            Span::styled(" jump", Style::default().fg(Color::Rgb(100, 100, 100))),
        ]),
        Line::default(),
    ]);
    frame.render_widget(
        header,
        Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: header_h,
        },
    );

    // Panel area.
    let panel_area = Rect {
        x: area.x,
        y: area.y + header_h,
        width: area.width,
        height: panel_h,
    };

    let result = tile_compute_layout(&app.tiler_strip, panel_area.width, panel_area.height);

    // Draw panels.
    for vw in &result.visible {
        let (_, ref name, color) = app
            .tiler_windows
            .iter()
            .find(|(id, _, _)| *id == vw.id)
            .map(|(id, n, c)| (*id, n.clone(), *c))
            .unwrap_or((vw.id, "?".into(), Color::Gray));

        let is_focused = app.tiler_strip.focused() == Some(vw.id);
        let border_color = if is_focused {
            color
        } else {
            Color::Rgb(60, 60, 60)
        };
        let title_mod = if is_focused {
            Modifier::BOLD
        } else {
            Modifier::empty()
        };

        let r = Rect {
            x: panel_area.x + vw.rect.x,
            y: panel_area.y + vw.rect.y,
            width: vw.rect.width,
            height: vw.rect.height,
        };
        if r.width < 2 || r.height < 2 {
            continue;
        }

        let block = Block::default()
            .title(Span::styled(
                format!(" {name} "),
                Style::default()
                    .fg(if is_focused {
                        color
                    } else {
                        Color::Rgb(120, 120, 120)
                    })
                    .add_modifier(title_mod),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));
        let inner = block.inner(r);
        frame.render_widget(block, r);

        if inner.width > 0 && inner.height > 0 {
            // Show some content: panel name, position info, and a subtle pattern.
            let strip_rect = result.window_rects.get(&vw.id);
            let mut lines: Vec<Line> = Vec::new();
            if let Some(sr) = strip_rect {
                lines.push(Line::from(Span::styled(
                    format!(" {}×{}", sr.width, sr.height),
                    Style::default().fg(Color::Rgb(100, 100, 100)),
                )));
                if is_focused {
                    lines.push(Line::from(Span::styled(
                        format!(" col {} pos {}", sr.x, sr.y),
                        Style::default().fg(Color::Rgb(80, 80, 80)),
                    )));
                }
            }
            // Fill remaining lines with a colored pattern.
            let used = lines.len() as u16;
            for row in used..inner.height {
                let ch = if row % 2 == 0 { "·" } else { " " };
                lines.push(Line::from(Span::styled(
                    ch.repeat(inner.width as usize),
                    Style::default().fg(Color::Rgb(40, 40, 40)),
                )));
            }
            frame.render_widget(Paragraph::new(lines), inner);
        }
    }

    // Scroll indicator bar at bottom.
    let bar_area = Rect {
        x: area.x,
        y: area.y + header_h + panel_h,
        width: area.width,
        height: scrollbar_h,
    };
    if result.strip_extent > 0 && bar_area.width > 2 {
        let track_w = bar_area.width as usize;
        let extent = result.strip_extent.max(1) as f64;
        let vp_frac = (panel_area.width as f64 / extent).min(1.0);
        let thumb_w = ((track_w as f64 * vp_frac) as usize).max(1).min(track_w);
        let thumb_pos = if result.strip_extent > panel_area.width {
            let max_off = (result.strip_extent - panel_area.width) as f64;
            ((result.scroll_offset as f64 / max_off) * (track_w - thumb_w) as f64) as usize
        } else {
            0
        };

        let mut bar = String::with_capacity(track_w);
        for i in 0..track_w {
            if i >= thumb_pos && i < thumb_pos + thumb_w {
                bar.push('█');
            } else {
                bar.push('░');
            }
        }
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                bar,
                Style::default().fg(Color::Rgb(60, 60, 60)),
            ))),
            bar_area,
        );
    }
}

// ── Main ─────────────────────────────────────────────────────────────────────

fn export_showcase_typst(output_path: PathBuf) -> io::Result<()> {
    let mut app = App::new();
    init_tiler(&mut app);
    let registry = export::Registry::from_tabs();
    debug_assert_eq!(
        registry.contributors().len(),
        tab_shell::export_contributors().len()
    );
    registry.assert_default_routes();
    let typst = render_to_typst_with(
        ratatui::layout::Size::new(SHOWCASE_EXPORT_WIDTH, SHOWCASE_EXPORT_HEIGHT),
        &TypstExportOptions::default(),
        |frame| {
            let _candidate = draw(frame, &mut app);
        },
    )
    .map_err(io::Error::other)?;
    fs::write(output_path, typst)
}

fn main() -> io::Result<()> {
    let was_handled = cli::maybe_handle_startup(
        std::env::args_os().skip(1),
        export_showcase_typst,
        arlan_vault::write_terminal_receipt,
        splat::run_interactive,
        splat::write_terminal_receipt,
    )?;
    if was_handled {
        return Ok(());
    }
    terminal::run_interactive()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERMINAL_IDE_TEST_WIDTH: u16 = 120;
    const TERMINAL_IDE_TEST_HEIGHT: u16 = 36;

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

        let hidden =
            apply_terminal_ide_action(&moved, &model, TerminalIdeInteraction::TogglePreview);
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
        let palette =
            ratcore::action_registry::parse_logical_stroke("Ctrl+p").expect("palette stroke");
        assert!(matches!(
            input.push_stroke(&palette),
            ratcore::action_registry::CatalogInputOutcome::Invoked { ref action_id, .. }
                if action_id.as_str() == TERMINAL_IDE_PALETTE_ACTION
        ));
        assert_eq!(
            terminal_ide_key_interaction(
                TerminalIdePanel::Project,
                KeyCode::Tab,
                KeyModifiers::SHIFT,
            ),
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
        app.switch_tab(TERMINAL_IDE_TAB_INDEX);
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

    #[test]
    fn terminal_ide_tab_is_discoverable() {
        assert_eq!(tab_shell::TAB_REGISTRY[PARITY_TAB_INDEX].label(), "Parity");
        assert_eq!(
            tab_shell::TAB_REGISTRY[TERMINAL_IDE_TAB_INDEX].label(),
            "Terminal IDE",
        );
        assert_eq!(tab_shell::TAB_REGISTRY[CHROME_TAB_INDEX].label(), "Chrome");
    }

    #[cfg(feature = "typst")]
    #[test]
    fn typst_tab_compiles_on_activation_and_paints_cached_status() {
        let mut app = App::new();
        app.switch_tab(tab_shell::TYPST_TAB_INDEX);
        assert_eq!(app.typst.page_indices(), (0, 2));

        let buffer = draw_committed(&mut app, 80, 24);
        let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(painted.contains("typst: page 1/2"));
        assert!(painted.contains("text placeholder"));
    }

    #[test]
    fn parity_tab_lines_show_shared_fixture_status() {
        let summary = built_in_fixture_parity_summary();

        let lines = parity_showcase_lines(&summary);

        assert!(lines.iter().any(|line| line.contains("dialog.basic")));
        assert!(lines.iter().any(|line| line.contains("Subwayrat")));
        assert!(lines.iter().any(|line| line.contains("Meteorite")));
        assert!(
            lines
                .iter()
                .any(|line| line.contains("docs/generated/components/dialog-basic.md"))
        );
        assert!(lines.iter().any(|line| line.contains("Edge states")));
        assert!(lines.iter().any(|line| line.contains("invalid-input")));
        assert!(lines.iter().any(|line| line.contains("responsive layout")));
    }

    fn terminal_ide_test_model() -> TerminalIdeShowcaseModel {
        build_terminal_ide_showcase_model(
            terminal_ide_showcase_config(TERMINAL_IDE_TEST_WIDTH, TERMINAL_IDE_TEST_HEIGHT),
            IdeAdapterSet::all_available(),
        )
    }

    const SURFACE_VIEWPORT: interaction_surface::ViewportFacts =
        interaction_surface::ViewportFacts {
            width: 80,
            height: 24,
        };

    #[test]
    fn startup_pointer_input_before_any_surface_is_ignored() {
        let mut app = App::new();

        app.handle_mouse_click(5, 5);
        app.handle_pointer_drag(5, 5);
        app.handle_pointer_release(5, 5);

        assert!(app.interaction.committed().is_none());
        assert_eq!(app.focus, 0);
        assert_eq!(app.tab_bar.active_index(), 0);
    }

    #[test]
    fn routed_activation_from_a_stale_generation_has_no_effect() {
        let mut app = App::new();
        let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
        candidate.push_widget_region("widgets.slider", Rect::new(2, 4, 40, 3));
        assert!(matches!(
            app.interaction.commit(candidate),
            interaction_surface::CommitOutcome::Committed { .. }
        ));
        let proposal = match app.interaction.route_activation(5, 5) {
            interaction_surface::SurfaceRouteOutcome::Routed(proposal) => proposal,
            other => panic!("expected a routed proposal: {other:?}"),
        };
        assert_eq!(proposal.target_id.as_str(), "widgets.slider");

        // A later successful draw replaces the surface and removes the target.
        let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
        candidate.push_widget_region("widgets.grid", Rect::new(2, 4, 40, 3));
        assert!(matches!(
            app.interaction.commit(candidate),
            interaction_surface::CommitOutcome::Committed { .. }
        ));

        let focus_before = app.focus;
        app.apply_routed_activation(&proposal, 5, 5);
        assert_eq!(
            app.focus, focus_before,
            "a stale-generation proposal produced an application effect"
        );
    }

    #[test]
    fn extras_tab_paints_the_search_and_graph_components() {
        let mut app = App::new();
        app.switch_tab(EXTRAS_TAB_INDEX);
        let buffer = draw_committed(&mut app, 120, 30);
        let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        for expected in [
            "FuzzyFinder",
            "Backlinks: rat-backlinks",
            "StreamingOutput",
            "NodeGraphWidget",
            "src/main.rs",
        ] {
            assert!(
                painted.contains(expected),
                "extras tab is missing {expected:?}"
            );
        }
    }

    #[test]
    fn overlays_tab_paints_the_menu_capture_toast_and_diff_components() {
        let mut app = App::new();
        app.switch_tab(OVERLAYS_TAB_INDEX);
        let buffer = draw_committed(&mut app, 120, 30);
        let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        for expected in [
            "LeaderMenu",
            "find file",
            "CaptureOverlay",
            "Select Template",
            "NotificationStackWidget",
            "Build finished",
            "DiffView",
            "render_extras",
        ] {
            assert!(
                painted.contains(expected),
                "overlays tab is missing {expected:?}"
            );
        }
    }

    #[test]
    fn datepicker_tab_paints_the_repeater_example() {
        let mut app = App::new();
        app.switch_tab(11);
        let buffer = draw_committed(&mut app, 100, 24);
        let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(painted.contains("Repeater"), "repeater pane missing");
        assert!(painted.contains("+2w"), "repeater value missing");
    }

    #[test]
    fn routed_activation_is_rejected_when_current_authority_changed() {
        let mut app = App::new();
        let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
        candidate.push_widget_region("widgets.slider", Rect::new(2, 4, 40, 3));
        assert!(matches!(
            app.interaction.commit(candidate),
            interaction_surface::CommitOutcome::Committed { .. }
        ));
        let proposal = match app.interaction.route_activation(5, 5) {
            interaction_surface::SurfaceRouteOutcome::Routed(proposal) => proposal,
            other => panic!("expected a routed proposal: {other:?}"),
        };

        // The surface still validates the proposal, but the application
        // switched tabs without a redraw: old visible geometry must not
        // focus a target the current tab does not own.
        app.switch_tab(2);
        let focus_before = app.focus;
        assert!(
            !app.apply_routed_activation(&proposal, 5, 5),
            "a target the current tab no longer owns must be rejected"
        );
        assert_eq!(
            app.focus, focus_before,
            "old visible enabled state overrode current authority"
        );
        assert_eq!(app.tab_bar.active_index(), 2);
    }

    /// Draws the app and commits the retained frame, as the terminal loop does after a draw.
    fn draw_committed(app: &mut App, width: u16, height: u16) -> ratatui::buffer::Buffer {
        crate::application::update(
            app,
            crate::application::Message::Resize {
                columns: width,
                rows: height,
            },
        );
        let backend = ratatui::backend::TestBackend::new(width, height);
        let mut terminal = ratatui::Terminal::new(backend).expect("test terminal");
        let mut drawn = None;
        terminal
            .draw(|frame| drawn = Some(draw(frame, app)))
            .expect("draw");
        let candidate = drawn.expect("a successful draw returns its candidate");
        assert!(matches!(
            app.interaction.commit(candidate),
            interaction_surface::CommitOutcome::Committed { .. }
        ));
        terminal.backend().buffer().clone()
    }

    /// First column of `needle` on buffer row `row`.
    fn column_of(buffer: &ratatui::buffer::Buffer, row: u16, needle: &str) -> Option<u16> {
        let line: String = (0..buffer.area.width)
            .map(|x| buffer[(x, row)].symbol().to_string())
            .collect();
        // Border glyphs are multi-byte, so count characters, not bytes, before the match.
        line.find(needle)
            .and_then(|byte| u16::try_from(line[..byte].chars().count()).ok())
    }

    #[test]
    fn clicking_a_painted_tab_label_selects_that_tab() {
        for width in [80u16, 120, 160] {
            let mut checked = 0;
            for (index, tab) in tab_shell::TAB_REGISTRY.iter().enumerate() {
                let mut app = App::new();
                let buffer = draw_committed(&mut app, width, 24);
                // Row 1 is the tab bar; only the tabs the bar has room for are painted.
                let Some(column) = column_of(&buffer, 1, &format!(" {} ", tab.label())) else {
                    continue;
                };
                // Click the middle of the label, not its padding.
                app.handle_mouse_click(
                    column + 1 + u16::try_from(tab.label().len() / 2).unwrap(),
                    1,
                );
                assert_eq!(
                    app.tab_bar.active_index(),
                    index,
                    "width {width}: clicked {:?}",
                    tab.label()
                );
                checked += 1;
            }
            assert!(
                checked >= 2,
                "width {width}: too few labels were painted to test"
            );
        }
    }

    /// Position (column, row) of the first cell of `needle` anywhere in the buffer.
    fn position_of(buffer: &ratatui::buffer::Buffer, needle: &str) -> Option<(u16, u16)> {
        (0..buffer.area.height)
            .find_map(|row| column_of(buffer, row, needle).map(|column| (column, row)))
    }

    #[test]
    fn tree_keys_report_the_pane_height_the_tree_tab_draws() {
        for (width, height) in [(80u16, 24u16), (120, 40), (100, 13)] {
            let mut app = App::new();
            app.switch_tab(7);
            let buffer = draw_committed(&mut app, width, height);

            // The tree pane's block draws its side border on column 0 for every
            // inner row, so counting those rows measures the drawn pane.
            let drawn_rows = (0..height)
                .filter(|&y| buffer[(0, y)].symbol() == "│")
                .count();
            assert_eq!(
                drawn_rows,
                tree_pane_height(app.viewport),
                "{width}x{height}: key handling and drawing must report one pane height"
            );
        }
    }

    #[test]
    fn clicking_a_painted_spreadsheet_cell_selects_that_cell() {
        let mut app = App::new();
        app.switch_tab(3);
        let buffer = draw_committed(&mut app, 120, 30);

        // Data cell A3 ("Widget B") and column header E1 ("Q3"): the columns differ in width, and
        // the block border and the chrome rows sit above the grid.
        for (text, column, row) in [("Widget B", 0, 2), ("Q3", 4, 0)] {
            let (x, y) = position_of(&buffer, text).expect("cell text is painted");
            app.handle_mouse_click(x, y);
            assert_eq!(
                app.sheet_state.cursor.position,
                CellAddr::from_zero_based_u64(column, row).expect("valid address"),
                "clicked {text:?} at ({x}, {y})"
            );
        }
    }
}
