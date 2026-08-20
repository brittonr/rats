## Why

The full mouse support matrix still marks Ratzilla selection modifiers as partial because the web shell does not prove that Ratzilla mouse modifier fields reach the shared pointer adapter. Ratzilla 0.3.1 exposes `ctrl`, `alt`, and `shift` on mouse events, while `meta` is not part of the public mouse event record.

## What Changes

- Wire Ratzilla mouse `ctrl`, `alt`, and `shift` flags into `ratcore::pointer_input_routing::PointerModifiers` at the web shell boundary.
- Surface modifier evidence through the web input outcome/showcase footer and browser interaction smoke.
- Keep the missing `meta` field visible as a backend exposure limitation instead of silently claiming full modifier parity.
- Update renderer parity and web-renderer evidence to name the passing checks and remaining backend limitation.

## Impact

- **Files**: `ratcore` Subwayrat web input adapter, `rat-ratzilla` web shell/showcase, browser smoke runner, docs, and synced Cairn specs.
- **Testing**: baseline and post-change `./tools/check-workspace.sh ratcore`; baseline and post-change `./tools/check-workspace.sh subwayrat-web`; positive modifier propagation tests and negative backend-limitation diagnostics/evidence.
