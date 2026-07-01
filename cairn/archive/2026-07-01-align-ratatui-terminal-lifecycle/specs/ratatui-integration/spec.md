# Ratatui Integration Specification Delta

## Purpose

Aligns Subwayrat terminal-owning shells and inline rendering decisions with Ratatui's current lifecycle helpers while preserving app-owned mouse capture, cleanup, and renderer boundaries.

## Requirements

### Requirement: Ratatui terminal lifecycle alignment
r[ratatui_integration.terminal_lifecycle] The system SHOULD use Ratatui terminal lifecycle helpers such as `run`, `init`, `try_init`, `restore`, `try_restore`, or `init_with_options` in app shells when they preserve required setup, cleanup, mouse capture, resize, and error-handling behavior, and MUST document any manual lifecycle path that remains necessary.

#### Scenario: Application shell initializes and restores safely
r[ratatui_integration.terminal_lifecycle.scenario]
- GIVEN an application shell needs raw mode, drawing, input dispatch, resize redraws, mouse capture, and terminal cleanup
- WHEN the shell starts, runs, and exits through the selected lifecycle path
- THEN the terminal is initialized, interactions continue to work, resize redraws occur through normal draw calls, and cleanup runs on normal exit without leaving app state inconsistent.

#### Scenario: Lifecycle errors fail safely
r[ratatui_integration.terminal_lifecycle.validation]
- GIVEN terminal setup fails, restoration fails, a draw call returns an error, a panic path is exercised where practical, or a lifecycle helper cannot express required mouse capture behavior
- WHEN the lifecycle shell handles the condition
- THEN it returns or records a deterministic error, attempts safe restoration where possible, and documents any intentional manual path instead of silently skipping cleanup.

### Requirement: Inline viewport decision
r[ratatui_integration.inline_viewport_decision] The system MUST decide whether `rat-inline` uses Ratatui's native inline viewport APIs or remains a specialized inline scrollback renderer, and the chosen path MUST preserve scrollback growth, frame diffing, resize behavior, commit callbacks, and compatibility expectations with documented divergence where applicable.

#### Scenario: Inline renderer follows the chosen viewport path
r[ratatui_integration.inline_viewport_decision.scenario]
- GIVEN inline content grows into terminal scrollback and is rebuilt across frames
- WHEN the chosen inline rendering path renders, resizes, and commits old nodes
- THEN it preserves visible content, emits deterministic updates, handles width changes, and fires commit callbacks according to the documented contract.

#### Scenario: Unsupported inline behavior is explicit
r[ratatui_integration.inline_viewport_decision.validation]
- GIVEN zero-height views, shrinking content, backend setup failures, unsupported native inline viewport semantics, or terminal width changes during rendering
- WHEN the inline path handles the condition
- THEN it emits a deterministic no-op, fallback, diagnostic, or documented divergence and avoids corrupting accepted view-tree state.
