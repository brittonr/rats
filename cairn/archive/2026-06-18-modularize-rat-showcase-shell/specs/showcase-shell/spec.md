# Showcase Shell Specification Delta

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
