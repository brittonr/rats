# Terminal Ide Kit Specification Delta

## Purpose

Extends the terminal IDE kit with a Herdr-inspired but renderer-neutral workspace shell control model.

## Requirements

### Requirement: Workspace shell model
r[terminal_ide_kit.workspace_shell_model] The system MUST provide a renderer-neutral workspace shell model with workspaces, tabs, panes, focused pane state, live session IDs, durable persisted IDs, task status, status rollups, and deterministic diagnostics.

#### Scenario: Workspace shell represents active work
r[terminal_ide_kit.workspace_shell_model.scenario]
- GIVEN an application has an IDE workspace with a navigation tab, an editor pane, a log pane, and a background task pane
- WHEN the workspace shell model represents the workspace
- THEN it exposes the workspace, tab, pane, focus, status, live ID, durable ID, and diagnostic state without storing renderer-specific terminal, browser, or process handles.

### Requirement: Workspace control reducer
r[terminal_ide_kit.workspace_control_reducer] The system MUST apply workspace shell commands as pure deterministic transforms that return updated shell state, effect requests, and diagnostics without performing terminal I/O, process execution, filesystem reads, browser calls, or network calls.

#### Scenario: Invalid shell command fails closed
r[terminal_ide_kit.workspace_control_reducer.scenario]
- GIVEN a workspace shell command references an unknown pane, disabled action, unsupported restore shape, or stale live ID
- WHEN the command reducer evaluates the command
- THEN it returns a deterministic diagnostic, preserves the previous accepted shell state, and emits no imperative effect request for the invalid command.

### Requirement: Focus-preserving background operations
r[terminal_ide_kit.focus_preserving_background_ops] The system SHALL support background tab and pane creation commands that do not move focus unless the command explicitly requests focus transfer.

#### Scenario: Background pane does not steal focus
r[terminal_ide_kit.focus_preserving_background_ops.scenario]
- GIVEN a workspace shell has a focused editor pane
- WHEN a command creates a background log pane with a preserve-focus policy
- THEN the new pane is added to the shell model and the focused pane remains the original editor pane.

### Requirement: Task status rollups
r[terminal_ide_kit.task_status_rollups] The system SHOULD expose a portable task status vocabulary of working, blocked, done, idle, and unknown, and SHOULD roll those statuses up from panes to tabs and workspaces.

#### Scenario: Workspace summarizes task states
r[terminal_ide_kit.task_status_rollups.scenario]
- GIVEN panes in a workspace report working, blocked, done, idle, and unknown statuses through application-provided adapters
- WHEN the shell builds tab and workspace summaries
- THEN each summary reports deterministic status counts and an overall status without requiring renderer-owned process detection.
