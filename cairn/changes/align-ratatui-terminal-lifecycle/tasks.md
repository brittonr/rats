## Phase 1: Lifecycle audit

- [ ] [serial] r[ratatui_integration.terminal_lifecycle] Audit app shells and terminal-owning crates for manual raw-mode, alternate-screen, mouse-capture, resize, restore, and panic/error cleanup behavior.
- [ ] [parallel] r[ratatui_integration.terminal_lifecycle.scenario] Capture positive baseline evidence for `rat-showcase` startup, draw loop, key/mouse dispatch, resize redraw, and normal cleanup.
- [ ] [parallel] r[ratatui_integration.terminal_lifecycle.validation] Capture negative lifecycle cases for failed setup, failed restore, panic/error exits where practical, and unsupported helper paths.

## Phase 2: Inline viewport decision

- [ ] [serial] r[ratatui_integration.inline_viewport_decision] Evaluate `rat-inline` against Ratatui `TerminalOptions`, `Viewport::Inline`, and `Terminal::insert_before` semantics.
- [ ] [parallel] r[ratatui_integration.inline_viewport_decision.scenario] Add positive evidence for the chosen inline path preserving scrollback growth, diffing, resize handling, and commit callbacks.
- [ ] [parallel] r[ratatui_integration.inline_viewport_decision.validation] Add negative evidence for width changes, shrinking content, zero-height views, backend setup failure, and unsupported native inline semantics.

## Phase 3: Migration and validation

- [ ] [serial] r[ratatui_integration.terminal_lifecycle] Migrate app-shell lifecycle code to Ratatui helpers where they preserve behavior, or document manual lifecycle divergence where they do not.
- [ ] [serial] [depends:verification] Run focused `rat-showcase` and `rat-inline` checks, docs updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
