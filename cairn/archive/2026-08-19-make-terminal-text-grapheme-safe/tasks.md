## Phase 1: Inventory and failing evidence

- [x] [serial] r[chrome_primitives.terminal_text_inventory] Inventory width, truncation, ellipsis, and wrapping helpers in `rat-chrome` and direct consumers.
- [x] [parallel] r[chrome_primitives.terminal_text_inventory.scenario] Record owners, callers, Unicode behavior, migration actions, and compatibility fixtures for each helper.
- [x] [serial] r[chrome_primitives.terminal_text_boundary] Record `ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`, MIT terms, copied regions, rejected runtime coupling, and notice result.
- [x] [parallel] r[chrome_primitives.terminal_text_verification.scenario] Add focused combining, ZWJ, flag, and variation-selector tests. Run them and record the decisive pre-change failure.

## Phase 2: Terminal text model

- [x] [serial] r[chrome_primitives.terminal_text_model] Add the renderer-owned cell-width and grapheme-boundary module with saturating `u16` conversion.
- [x] [parallel] r[chrome_primitives.terminal_text_model.scenario] Test strings whose byte, scalar, grapheme, and cell counts differ.
- [x] [serial] r[chrome_primitives.terminal_text_truncation] Add separate plain and ellipsis truncation operations with one narrow-width policy.
- [x] [parallel] r[chrome_primitives.terminal_text_truncation.scenario] Test CJK, combining, emoji, ZWJ, flags, variation selectors, zero width, and overwide graphemes.
- [x] [serial] r[chrome_primitives.terminal_text_wrapping] Add bounded wrapping with explicit-newline and overwide-grapheme rules.
- [x] [parallel] r[chrome_primitives.terminal_text_wrapping.scenario] Test zero width, empty lines, ASCII-space boundaries, overlong words, and guaranteed progress.

## Phase 3: Migration and compatibility

- [x] [serial] r[chrome_primitives.terminal_text_migration] Replace heading, tooltip, breadcrumb, toolbar, and menu private helpers with the accepted module.
- [x] [parallel] r[chrome_primitives.terminal_text_migration.scenario] Prove ASCII buffer compatibility and record each intentional Unicode correction.
- [x] [parallel] r[chrome_primitives.terminal_text_boundary.scenario] Add dependency checks that keep Ratcore free of terminal-cell, Ratatui, `ratcn`, and component-runtime imports.
- [x] [parallel] r[chrome_primitives.terminal_text_verification] Add a duplicate-helper scan. Run focused format, tests, Clippy, WASM-consumer, workspace, and Cairn checks.
