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
