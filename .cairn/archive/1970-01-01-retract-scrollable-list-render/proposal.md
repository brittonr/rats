## Why

`ScrollableList::render` and `render_themed` keep a `&mut self` receiver that no caller needs. `ListView` already resolves the viewport offset from a shared model and paints without writing it, so the mutable shell only preserves an API that the Elm Architecture refactor is retiring.

The boundary gate added in the same refactor currently allowlists that one shell. Every other view renderer in `subwayrat/crates/*/src` already renders from a shared reference and is covered by a render-does-not-mutate test.

## What Changes

- Remove `ScrollableList::render(&mut self, ...)` and `ScrollableList::render_themed(&mut self, ...)`.
- Make `ScrollableList::render_ref(&self, ...)` the only frame-rendering entry point, with an explicit themed variant that takes the theme by reference and resolves styles per draw instead of mutating the instance.
- Update the crate's own render tests to the by-reference calls.
- Delete the `shell_allowlist` exemption from `subwayrat/check-application-runtime-boundaries.sh`, so the mutable-view rule has no exception.
- Record the new contract in `docs/ratatui-reference-widget-impls.md`.

## Out of Scope

- Changing `ListView`, `ScrollAnchor`, or how a caller supplies `scroll_offset`.
- Any other `render`/`draw`/`view` receiver, overlay composition, or application shell.
- Adding themed state to the model or persisting styles.

## Impact

- **Files**: `subwayrat/crates/rat-widgets/src/scrollable_list.rs`, `subwayrat/check-application-runtime-boundaries.sh`, `docs/ratatui-reference-widget-impls.md`, this change package.
- **Dependencies**: none added or removed.
- **Compatibility**: `ScrollableList::render` and `render_themed` are removed; the in-repo caller (`rat-showcase`) already renders through `render_ref`. Themed callers pass `&WidgetTheme` to `render_themed_ref`.
- **Testing**: `cargo test -p rat-widgets`, the showcase suite, `cargo fmt --check` on touched packages, and the extended boundary script with no exemption.
