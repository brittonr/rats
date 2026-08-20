# Terminal Ide Kit Specification Delta

## Purpose

Adds maintainable internal module boundaries for the renderer-neutral workspace shell core while preserving the Terminal IDE kit public contract.

## Requirements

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
