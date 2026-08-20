## Why

Several `rat-chrome` primitives combine pure data models, navigation reducers, geometry calculation, style defaults, and ratatui rendering in single files. `menu_bar.rs` is the clearest example: it owns model construction, dropdown navigation, width calculations, clipping/truncation, and rendering helpers together. That makes pure behavior harder to test and makes renderer changes riskier.

## What Changes

- Split large `rat-chrome` primitives, starting with menu bar/dropdown code, into explicit `model`, `action` or `nav`, `reducer`, `layout`, `style`, and `render` modules.
- Keep geometry and navigation logic as pure deterministic cores with positive and negative tests.
- Keep ratatui `Frame`/`Buffer` usage in render modules only.
- Preserve existing public re-exports and caller-facing APIs where possible; document intentional migration shims if any names move.

## Impact

- **Files**: `subwayrat/crates/rat-chrome/src/menu_bar.rs`, new `subwayrat/crates/rat-chrome/src/menu_bar/*` modules, possible follow-on splits for context menu, toolbar, dialog, tooltip, and overlay primitives, plus tests.
- **Testing**: menu navigation tests, constrained geometry tests, truncation/overflow negative tests, API compatibility checks through dependent crates, and Cairn validation/gates.
