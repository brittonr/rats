## Why

The renderer parity matrix still marks `chrome.overlay.shell` as partial for Meteorite even though Meteorite now has shared chrome frame models for overlays/dialogs and also intentionally keeps browser-native overlay primitives for popovers, tooltips, dialogs, context menus, and toasts. Without a deterministic evidence slice, maintainers cannot tell which Meteorite overlay semantics are shared with Ratcore chrome and which are intentionally renderer-owned.

## What Changes

- Add a pure evidence model that classifies Meteorite overlay surfaces as shared chrome frames, web-native primitives, or renderer-owned adapters.
- Validate the evidence so shared rows name the shared chrome kind, web-native/renderer-owned rows name the reason, and every row names owner, evidence, and next action.
- Publish a Meteorite overlay semantics matrix and update renderer parity to distinguish semantic parity from pixel-identical overlay rendering.
- Keep Dioxus overlay primitives renderer-owned unless shared chrome frame semantics are useful.

## Impact

- **Files**: `ratcore/src/chrome/*`, `ratcore/src/lib.rs`, `docs/meteorite-overlay-semantics.md`, `docs/renderer-parity-matrix.md`, `cairn/specs/*`.
- **Testing**: baseline and post-change `./tools/check-workspace.sh ratcore`, focused pure positive/negative tests for the evidence validator, documentation/parity updates, and Cairn lifecycle validation where available.
