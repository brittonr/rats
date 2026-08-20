# Terminal Ide Kit Specification Delta

## Purpose

Adds deterministic interaction state to the Subwayrat terminal IDE showcase.

## Requirements

### Requirement: Interactive terminal IDE showcase state
r[terminal_ide_kit.showcase.interaction_state] The system SHOULD drive the `Terminal IDE` showcase tab from a deterministic interaction state that supports project navigation, panel focus changes, preview visibility, command selection, and task status updates without terminal I/O in the state reducer.

#### Scenario: Operator actions update showcase state
r[terminal_ide_kit.showcase.interaction_state.scenario]
- GIVEN the Subwayrat showcase is focused on the `Terminal IDE` tab
- WHEN the operator navigates files, changes panel focus, toggles preview, selects commands, and runs the sample test task
- THEN the tab updates the visible selected file, preview panel, selected command, focus indicator, and task status from deterministic state transitions.
