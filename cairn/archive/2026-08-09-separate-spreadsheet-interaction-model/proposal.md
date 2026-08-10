## Why

`SpreadsheetState` combines grid data, formula dependencies, function and validator callbacks, undo state, cursor, selection, edit drafts, scroll state, column widths, frozen extents, and Ratatui style callbacks.

`handle_action` mutates this combined state and returns one boolean. The caller cannot distinguish accepted, ignored, rejected, proposed, or failed behavior. Rendering and application authority also remain difficult to separate.

A local Elm-style reducer can make spreadsheet interaction replayable without creating a cross-renderer spreadsheet contract.

## What Changes

- Inventory spreadsheet domain, interaction, renderer, callback, clipboard, formula, validation, and application owners.
- Split pure interaction state from authoritative grid/formula state and Ratatui renderer state.
- Add typed messages for navigation, selection, editing, formula-bar interaction, clipboard requests, delete, paste, undo, and domain-result delivery.
- Return typed cell-mutation, clipboard, validation, and undo proposals instead of mutating external authority through interaction handlers.
- Add deterministic accepted, ignored, and rejected transitions with diagnostics and logical invalidation.
- Add immutable interaction and viewport projections for renderer and replay use.
- Preserve typed spreadsheet coordinates throughout messages, intents, projections, and adapters.
- Provide a compatibility shell for current `SpreadsheetState` and `handle_action` callers.

## Out of Scope

- Ratcore promotion, Meteorite spreadsheet parity, collaborative editing, persistence, file formats, network data, and a universal grid trait.
- A new formula language, function system, validator framework, or multi-level history manager.
- System clipboard acquisition, authorization, and external effect execution.
- Ratatui drawing, physical key mapping, mouse geometry, style callbacks, and text measurement in the pure model.
- Unrelated table-edit-session behavior.

## Impact

- **Files**: `rat-spreadsheet` model, event, edit, navigation, render, tests, showcase adapter, and evidence documentation.
- **Dependencies**: no new renderer, executor, clipboard, storage, or async dependency enters the pure interaction module.
- **Compatibility**: existing callers receive a compatibility path, but boolean-only outcomes gain typed replacements.
- **Coordination**: preserve spreadsheet address, chrome, value-role, reusable-effect, and application-authority contracts.
- **Testing**: transition classes, edit sessions, proposals, stale results, renderer separation, compatibility, lint, and Cairn gates.
