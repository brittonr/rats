# Showcase Shell Specification

## Purpose

Defines maintainable module boundaries for the Subwayrat showcase binary while preserving existing user-visible behavior and generated evidence.

## Requirements

### Requirement: Modular tab shell
r[showcase_shell.modular_tab_shell] The system SHALL organize `rat-showcase` tabs behind stable module boundaries that separate tab identity, tab-local state, input handling, render assembly, help metadata, and export participation from terminal lifecycle and process shell code.

#### Scenario: Tab module owns local behavior
r[showcase_shell.modular_tab_shell.scenario]
- GIVEN a showcase tab has state, key handling, rendering, and optional export content
- WHEN the showcase application builds its tab registry
- THEN the tab contributes those capabilities through a stable module contract while the top-level shell remains responsible only for CLI, terminal I/O, event loop wiring, and error plumbing.

### Requirement: Behavioral parity during modularization
r[showcase_shell.behavioral_parity] The system MUST preserve existing `rat-showcase` CLI help, Typst export behavior, tab labels, keybinding hints, fixture/parity content, and generated evidence ordering while code is moved into modules.

#### Scenario: Export output remains stable
r[showcase_shell.behavioral_parity.scenario]
- GIVEN the showcase export command produced a known Typst document before modularization
- WHEN the modularized showcase runs the same export command
- THEN the generated document retains the same tab headings, fixture IDs, parity facts, and validated snippets unless a separate behavior change approves a difference.

### Requirement: Action routing diagnostics
r[showcase_shell.action_routing_diagnostics] The system MUST handle invalid tab IDs, disabled actions, unhandled keys, and missing export contributors with deterministic no-op behavior or diagnostics instead of panicking or silently corrupting showcase state.

#### Scenario: Invalid tab route fails safely
r[showcase_shell.action_routing_diagnostics.scenario]
- GIVEN the showcase router receives an action for an unknown tab ID or a tab that does not support the action
- WHEN the action routing helper evaluates the event
- THEN it returns a deterministic no-op or diagnostic result and leaves the previous selected tab and tab-local state unchanged.

### Requirement: Thin showcase entrypoint
r[showcase_shell.thin_entrypoint] The system MUST keep `rat-showcase` process-shell responsibilities separate from tab-local state, rendering, and export logic, with the entrypoint limited to argument collection, CLI dispatch, terminal lifecycle delegation, top-level application execution, and error plumbing.

#### Scenario: Entrypoint delegates behavior
r[showcase_shell.thin_entrypoint.scenario]
- GIVEN the `rat-showcase` binary starts normally or receives an export/help argument
- WHEN control enters the binary entrypoint
- THEN the entrypoint delegates parsing, terminal lifecycle, app execution, and export handling to named modules without constructing tab-local demo state inline.

### Requirement: Tab feature modules
r[showcase_shell.tab_feature_modules] The system SHALL organize high-volume showcase tabs behind tab modules that own tab identity, tab-local model construction, input-to-action mapping, pure state updates where applicable, rendering assembly, help metadata, and optional export contribution.

#### Scenario: Tab module changes stay local
r[showcase_shell.tab_feature_modules.scenario]
- GIVEN a maintainer changes the Chrome, Terminal IDE, Fixture Parity, widget gallery, spreadsheet, or markdown tab
- WHEN the change affects only that tab's state, rendering, action mapping, or export content
- THEN the touched code remains inside the tab module and does not require editing CLI parsing, terminal lifecycle, or unrelated tab modules.

### Requirement: Deterministic export registry order
r[showcase_shell.export_registry_order] The system MUST assemble showcase export output through a deterministic registry that preserves existing tab headings, fixture IDs, parity facts, keybinding hints, and evidence ordering unless a separate behavior change approves a difference.

#### Scenario: Export remains stable after extraction
r[showcase_shell.export_registry_order.scenario]
- GIVEN the pre-extraction showcase export produces a known Typst document
- WHEN the extracted showcase export runs with the same command and fixtures
- THEN the generated headings, tab order, fixture IDs, parity facts, and validated snippets match the baseline evidence or emit an explicit reviewed difference.

### Requirement: Safe tab route failures
r[showcase_shell.shell_negative_routes] The system MUST handle unknown tab IDs, unsupported tab actions, disabled actions, and missing export contributors with deterministic no-op or diagnostic results instead of panicking or mutating unrelated tab state.

#### Scenario: Invalid tab route preserves state
r[showcase_shell.shell_negative_routes.scenario]
- GIVEN the showcase router receives an action for an unknown tab, a disabled tab action, or a missing export contributor
- WHEN routing evaluates the request
- THEN the router returns a deterministic no-op or diagnostic result and leaves the selected tab, tab-local models, and export registry ordering unchanged.
