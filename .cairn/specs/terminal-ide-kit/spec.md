# Terminal Ide Kit Specification

## Purpose

Defines the `terminal-ide-kit` capability.

## Requirements

### Requirement: Terminal IDE shell composition
r[terminal_ide_kit.shell] The system SHOULD provide an optional terminal IDE kit that composes Subwayrat widgets into a reusable shell with chrome, sidebars, content panels, command surfaces, preview areas, and status regions.

#### Scenario: Shell starts with default regions
r[terminal_ide_kit.shell.scenario]
- GIVEN an application creates the terminal IDE shell with default configuration
- WHEN the shell computes its initial layout
- THEN it exposes stable regions for navigation, main content, auxiliary panels, command surfaces, and status information.

### Requirement: Shared command integration
r[terminal_ide_kit.actions] The system SHALL drive the kit's default keymap, leader-key menu, command palette, menus, and shortcut help from a shared action registry when the registry is available.

#### Scenario: One command appears consistently
r[terminal_ide_kit.actions.scenario]
- GIVEN a default shell action has a label, shortcut, category, and enablement state
- WHEN the shell renders command-related surfaces
- THEN the keymap, command palette, leader-key menu, menu entry, and help text use the same action metadata and disabled state.

### Requirement: Pluggable IDE data adapters
r[terminal_ide_kit.adapters] The system MUST keep project data, editor buffers, diagnostics, previews, and task output behind application-provided adapters.

#### Scenario: Minimal workspace supplies data
r[terminal_ide_kit.adapters.scenario]
- GIVEN an application implements the minimal project tree and content adapters
- WHEN the IDE kit renders the workspace
- THEN the shell displays project navigation and content panels without requiring application data to live inside the kit crate.

### Requirement: Shell resilience diagnostics
r[terminal_ide_kit.resilience] The system MUST report missing adapters, failed panel data, disabled actions, shortcut conflicts, and layout restore failures with deterministic diagnostics.

#### Scenario: Broken workspace fails visibly
r[terminal_ide_kit.resilience.scenario]
- GIVEN the shell is configured with missing data adapters or an invalid persisted layout
- WHEN startup validation runs
- THEN the kit reports deterministic diagnostics and renders a safe fallback shell instead of panicking.

### Requirement: Terminal IDE showcase
r[terminal_ide_kit.showcase] The system SHOULD include a showcase flow that demonstrates tree navigation, command execution, split panels, diff viewing, markdown preview, and status updates.

#### Scenario: Showcase exercises integrated workflow
r[terminal_ide_kit.showcase.scenario]
- GIVEN the showcase terminal IDE flow is launched
- WHEN the operator navigates files, invokes commands, opens panels, and views previews
- THEN the flow demonstrates the integrated shell using reusable Rats components.

### Requirement: Thin terminal IDE showcase shell
r[terminal_ide_kit.showcase.thin_shell] The system SHOULD expose a `Terminal IDE` showcase tab that renders a deterministic sample shell from `ratcore::terminal_ide_kit`, including navigation, main content, auxiliary preview, command metadata, diagnostics, and status regions.

#### Scenario: Showcase tab displays integrated shell
r[terminal_ide_kit.showcase.thin_shell.scenario]
- GIVEN the Subwayrat showcase renders the `Terminal IDE` tab
- WHEN the sample shell model is built from complete adapters and shared actions
- THEN the tab displays the integrated terminal IDE shell using reusable Rats components without owning application data.

### Requirement: Interactive terminal IDE showcase state
r[terminal_ide_kit.showcase.interaction_state] The system SHOULD drive the `Terminal IDE` showcase tab from a deterministic interaction state that supports project navigation, panel focus changes, preview visibility, command selection, and task status updates without terminal I/O in the state reducer.

#### Scenario: Operator actions update showcase state
r[terminal_ide_kit.showcase.interaction_state.scenario]
- GIVEN the Subwayrat showcase is focused on the `Terminal IDE` tab
- WHEN the operator navigates files, changes panel focus, toggles preview, selects commands, and runs the sample test task
- THEN the tab updates the visible selected file, preview panel, selected command, focus indicator, and task status from deterministic state transitions.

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

### Requirement: Workspace shell replay evidence
r[terminal_ide_kit.workspace_shell_replay_evidence] The system SHOULD publish deterministic replay evidence for workspace shell behavior, including focus changes, preserve-focus background operations, task status rollups, layout transitions, disabled actions, stale live IDs, and missing-adapter diagnostics.

#### Scenario: Replay evidence records workspace shell behavior
r[terminal_ide_kit.workspace_shell_replay_evidence.scenario]
- GIVEN workspace shell replay fixtures have executed against the pure shell model
- WHEN fixture coverage or documentation evidence is generated
- THEN it lists the covered workspace shell scenarios, positive scripts, negative scripts, diagnostics, final state summaries, and BLAKE3 hashes for emitted snapshot artifacts.

### Requirement: Workspace shell renderer snapshots
r[terminal_ide_kit.workspace_shell_renderer_snapshots] The system SHOULD publish renderer-owned DOM and TUI snapshot artifact evidence for workspace shell replay fixtures, and SHOULD keep those artifacts bound to the shared replay state hashes and logical workspace snapshot hashes.

#### Scenario: Renderer snapshots expose shared replay behavior
r[terminal_ide_kit.workspace_shell_renderer_snapshots.scenario]
- GIVEN workspace shell replay evidence includes positive and negative fixture outcomes
- WHEN Terminal IDE or workspace shell documentation publishes renderer evidence
- THEN it lists the DOM and TUI artifact paths, renderer labels, generator identity, BLAKE3 artifact hashes, replay state hashes, logical snapshot hashes, and diagnostics for each fixture.

### Requirement: Leader-key workspace command replay
r[terminal_ide_kit.leader_key_workspace_replay] The system SHOULD publish leader-key replay evidence for workspace command surfaces that share action identifiers with menus, keymaps, palettes, and shortcut help.

#### Scenario: Leader-key replay exposes workspace action parity
r[terminal_ide_kit.leader_key_workspace_replay.scenario]
- GIVEN a workspace command is available through leader-key projection
- WHEN replay activates the command through a submenu path
- THEN documentation evidence lists the fixture ID, shared action ID, final state assertion, and BLAKE3 state hash.

### Requirement: Workspace shell module boundaries
r[terminal_ide_kit.workspace_shell_module_boundaries] The system MUST organize the workspace shell core into responsibility-focused modules for identifiers, model state, task status, diagnostics, commands, reducers, projections, validation, and fixtures when the implementation exceeds a single cohesive responsibility.

#### Scenario: Maintainer finds the relevant workspace shell seam
r[terminal_ide_kit.workspace_shell_module_boundaries.scenario]
- GIVEN a maintainer changes workspace shell identifiers, command definitions, reducer behavior, diagnostic validation, status rollups, or view projections
- WHEN they inspect the workspace shell source tree
- THEN the relevant responsibility is isolated in a named module and unrelated renderer, CLI, or fixture code does not need to be edited.

### Requirement: Workspace shell public API stability
r[terminal_ide_kit.workspace_shell_public_api_stability] The system MUST preserve existing public `ratcore::terminal_ide_kit` exports while decomposing workspace shell implementation modules unless a separate behavior change approves and documents an API migration.

#### Scenario: Consumer imports remain stable
r[terminal_ide_kit.workspace_shell_public_api_stability.scenario]
- GIVEN Subwayrat showcase, Meteorite projection, or another crate imports workspace shell models, commands, diagnostics, or builders from `ratcore::terminal_ide_kit`
- WHEN workspace shell implementation files are split into internal modules
- THEN the consumer imports continue to compile through stable re-exports or fail only under a separately approved API migration.

### Requirement: Workspace shell purity boundary
r[terminal_ide_kit.workspace_shell_purity_boundary] The system MUST keep workspace shell modules independent of ratatui, Dioxus, filesystem traversal, process execution, terminal handles, browser handles, clocks, environment variables, async runtimes, and renderer-owned geometry state.

#### Scenario: Workspace shell tests run in memory
r[terminal_ide_kit.workspace_shell_purity_boundary.scenario]
- GIVEN workspace shell reducers, validators, status rollups, and projections are tested
- WHEN tests construct in-memory models and commands
- THEN the tests complete without terminal setup, browser setup, filesystem fixtures, process spawning, clock access, or renderer adapters.

### Requirement: Workspace shell split tests
r[terminal_ide_kit.workspace_shell_split_tests] The system SHALL keep positive and negative workspace shell tests aligned with the decomposed modules, including valid command application, invalid command diagnostics, duplicate IDs, stale live IDs, disabled actions, unsupported restore shapes, status rollups, and projection stability.

#### Scenario: Invalid command stays deterministic after split
r[terminal_ide_kit.workspace_shell_split_tests.scenario]
- GIVEN the decomposed workspace shell reducer receives a command with an unknown pane, stale live ID, disabled action, or unsupported restore shape
- WHEN the reducer evaluates the command
- THEN it returns the same deterministic diagnostic and preserves the same previous accepted state as the pre-split implementation.
