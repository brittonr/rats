use rat_tree::NodeId;
#[cfg(test)]
use ratcore::terminal_ide_kit::IdeIssueCode;
use ratcore::terminal_ide_kit::IdeShellModel;

use crate::application::{KeyCode, KeyModifiers};

pub(crate) type TerminalIdeProjectId = NodeId;

pub(crate) const TERMINAL_IDE_PROJECT_ROOT_ID: TerminalIdeProjectId = NodeId::new(0);
pub(crate) const TERMINAL_IDE_PROJECT_SRC_ID: TerminalIdeProjectId = NodeId::new(1);
pub(crate) const TERMINAL_IDE_PROJECT_MAIN_ID: TerminalIdeProjectId = NodeId::new(2);
pub(crate) const TERMINAL_IDE_PROJECT_DOCS_ID: TerminalIdeProjectId = NodeId::new(3);
pub(crate) const TERMINAL_IDE_PROJECT_README_ID: TerminalIdeProjectId = NodeId::new(4);
pub(crate) const TERMINAL_IDE_PROJECT_TESTS_ID: TerminalIdeProjectId = NodeId::new(5);
pub(crate) const TERMINAL_IDE_PROJECT_REPLAY_ID: TerminalIdeProjectId = NodeId::new(6);
pub(crate) const TERMINAL_IDE_ACTION_SOURCE: &str = "terminal-ide-showcase";
pub(crate) const TERMINAL_IDE_OPEN_ACTION: &str = "terminal.open-file";
pub(crate) const TERMINAL_IDE_PALETTE_ACTION: &str = "terminal.command-palette";
pub(crate) const TERMINAL_IDE_TEST_ACTION: &str = "terminal.run-tests";
pub(crate) const TERMINAL_IDE_PREVIEW_ACTION: &str = "terminal.toggle-preview";
pub(crate) const TERMINAL_IDE_SAVE_ACTION: &str = "workspace.save";
pub(crate) const TREE_RENAME_ACTION: &str = "tree.rename";
pub(crate) const TERMINAL_IDE_DISABLED_ACTION: &str = "terminal.publish-docs";
pub(crate) const TERMINAL_IDE_FILE_CATEGORY: &str = "file";
pub(crate) const TERMINAL_IDE_COMMAND_CATEGORY: &str = "command";
pub(crate) const TERMINAL_IDE_TASK_CATEGORY: &str = "task";
pub(crate) const TERMINAL_IDE_VIEW_CATEGORY: &str = "view";
pub(crate) const TERMINAL_IDE_DOCS_CATEGORY: &str = "docs";
pub(crate) const TERMINAL_IDE_DISABLED_REASON: &str = "requires release evidence";
pub(crate) const TERMINAL_IDE_READY_STATUS: &str = "ready";
pub(crate) const TERMINAL_IDE_FALLBACK_STATUS: &str = "fallback";
pub(crate) const TERMINAL_IDE_TASK_IDLE_STATUS: &str = "task idle";
pub(crate) const TERMINAL_IDE_TASK_TESTS_PASSED_STATUS: &str = "focused tests passed";
pub(crate) const TERMINAL_IDE_COMMAND_PALETTE_STATUS: &str = "command palette focused";
pub(crate) const TERMINAL_IDE_PREVIEW_VISIBLE_STATUS: &str = "preview visible";
pub(crate) const TERMINAL_IDE_PREVIEW_HIDDEN_STATUS: &str = "preview hidden";
pub(crate) const TERMINAL_IDE_NO_COMMAND_STATUS: &str = "no command selected";
pub(crate) const TERMINAL_IDE_DISABLED_COMMAND_PREFIX: &str = "command disabled";
pub(crate) const TERMINAL_IDE_SELECTED_PROJECT_PREFIX: &str = "selected";
pub(crate) const TERMINAL_IDE_OPENED_PROJECT_PREFIX: &str = "opened";
pub(crate) const TERMINAL_IDE_DEFAULT_DISABLED_REASON: &str = "unavailable";
pub(crate) const TERMINAL_IDE_UNKNOWN_PROJECT_LABEL: &str = "unknown";
pub(crate) const TERMINAL_IDE_INITIAL_COMMAND_INDEX: usize = 0;
#[cfg(test)]
pub(crate) const TERMINAL_IDE_PALETTE_CHAR: char = 'p';

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TerminalIdeShowcaseModel {
    pub(crate) shell: IdeShellModel,
    pub(crate) project_entries: Vec<(TerminalIdeProjectId, Option<TerminalIdeProjectId>, String)>,
    pub(crate) editor_lines: Vec<String>,
    pub(crate) preview_markdown: String,
    pub(crate) diff_lines: Vec<TerminalIdeDiffLine>,
    pub(crate) task_output: Vec<String>,
}

impl TerminalIdeShowcaseModel {
    #[cfg(test)]
    pub(crate) fn has_issue(&self, code: IdeIssueCode) -> bool {
        self.shell.issues.iter().any(|issue| issue.code == code)
    }

    pub(crate) fn status_label(&self) -> &'static str {
        if self.shell.is_valid() {
            TERMINAL_IDE_READY_STATUS
        } else {
            TERMINAL_IDE_FALLBACK_STATUS
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TerminalIdeShowcaseState {
    pub(crate) focus: TerminalIdePanel,
    pub(crate) selected_project: TerminalIdeProjectId,
    pub(crate) preview_visible: bool,
    pub(crate) selected_command: usize,
    pub(crate) task_status: String,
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
pub(crate) enum TerminalIdePanel {
    Project,
    Editor,
    Preview,
    Commands,
    Diagnostics,
}

impl TerminalIdePanel {
    pub(crate) fn label(self) -> &'static str {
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
pub(crate) enum TerminalIdeInteraction {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TerminalIdeDiffLine {
    pub(crate) kind: TerminalIdeDiffKind,
    pub(crate) text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TerminalIdeDiffKind {
    Header,
    Context,
    Added,
    Removed,
}

pub(crate) fn apply_terminal_ide_action(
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

pub(crate) fn terminal_ide_action_index(
    model: &TerminalIdeShowcaseModel,
    action_id: &str,
) -> Option<usize> {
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

pub(crate) fn terminal_ide_project_label(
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

pub(crate) fn terminal_ide_key_interaction(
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
