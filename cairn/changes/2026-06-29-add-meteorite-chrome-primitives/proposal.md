## Why

Subwayrat has `rat-chrome` for OS-style structural chrome, but Meteorite only has generic widgets, overlays, and layout primitives. Web/desktop applications that need a title bar, menu bar, toolbar, status bar, breadcrumbs, or frame chrome must hand-roll Dioxus markup and styling, which creates semantic drift from the terminal stack and weakens renderer parity evidence.

## What Changes

- Add a Meteorite chrome surface that mirrors the accepted `rat-chrome` concepts where useful: title bars, menu bars/dropdowns, toolbars, status bars, breadcrumbs, overlay frames, and dialog frames.
- Keep shared navigation, activation, truncation, disabled-state, and diagnostic rules in pure view models or Ratcore adapters instead of DOM callbacks.
- Expose Dioxus components that render themed CSS classes and emit typed intents while leaving application content ownership outside the chrome shell.
- Add showcase and parity evidence for normal, disabled, truncated, tiny, and overflow states.

## Impact

- **Files**: `meteorite/crates/met-*` or a new `met-chrome` crate, `meteorite/crates/met-showcase/*`, shared adapters in `ratcore` if needed, docs under `docs/*`, and Cairn deltas under `chrome-primitives`.
- **Testing**: pure model positive/negative tests, Dioxus component projection tests where practical, showcase smoke coverage, renderer parity updates, and Cairn validation/gates.
