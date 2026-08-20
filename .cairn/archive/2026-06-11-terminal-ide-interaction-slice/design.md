## Context

`rat-showcase` has a static `Terminal IDE` tab backed by `ratcore::terminal_ide_kit`. The pure shell model already exposes deterministic layout, command surfaces, and diagnostics. Interactivity should stay as a small pure reducer so tests can exercise behavior without terminal I/O.

## Decisions

### 1. Reducer-backed tab state

**Choice:** Add a `TerminalIdeShowcaseState` and `apply_terminal_ide_action` pure reducer for tab-local movement, focus, preview visibility, command selection, and task status.

**Rationale:** Key handling becomes a thin imperative shell that maps crossterm events to reducer actions. The behavior is testable with plain assertions and no terminal or mocks.

### 2. Static sample data remains application-provided

**Choice:** Keep the sample project entries, preview text, and task text in the showcase model rather than moving data into `ratcore`.

**Rationale:** The terminal IDE kit spec requires application-provided adapters. The showcase should demonstrate that boundary instead of creating hidden kit-owned data.

### 3. Disabled commands fail visibly

**Choice:** Selecting a disabled projected action records deterministic task/status text instead of mutating preview or pretending the command ran.

**Rationale:** This gives negative behavior coverage and demonstrates the resilience diagnostic path without panics.

## Risks / Trade-offs

- The interaction remains a simulation of IDE commands, not a real editor/task runner. Mitigation: keep all state transitions deterministic and visible so later slices can replace sample data with real adapters.
- The showcase binary is still a large file. Mitigation: keep the new logic factored into pure functions and constants, with tests next to the code for now.
