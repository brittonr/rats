## Why

The repo already has browser-capable showcase pieces: `meteorite/crates/met-showcase` for Dioxus/Meteorite components and `subwayrat/crates/rat-ratzilla` for a Ratzilla-backed Subwayrat web shell. They are not yet presented as one repo-owned browser showcase surface, so a maintainer has to know crate paths, commands, fixture coverage, and unsupported paths by memory.

A browser showcase portal should make the web story discoverable without weakening the renderer boundary: shared catalog facts live in pure Ratcore data, while Meteorite and Ratzilla continue to own their renderer-specific app shells.

## What Changes

- Add a renderer-neutral browser showcase catalog that names web-capable showcase entries, fixture IDs, launch/build commands, evidence docs, validation profile labels, and unsupported reasons.
- Add a browser landing surface generated from or backed by that catalog so users can discover the Meteorite and Subwayrat web showcases from one place.
- Expand the Ratzilla web showcase navigation to derive selected shared fixture labels and evidence from shared catalog data instead of relying only on hard-coded widget IDs.
- Keep web validation honest: bundle/smoke evidence must distinguish Meteorite web, Subwayrat Ratzilla web, unsupported native-only paths, and missing browser tooling.

## Impact

- **Files**: `ratcore/src/catalog/*`, `subwayrat/crates/rat-ratzilla/*`, docs or generated web-showcase landing assets, `tools/check-workspace.sh`, and showcase evidence docs.
- **Testing**: pure catalog validation tests, negative catalog diagnostics, Ratzilla native `TestBackend` smoke, browser bundle smoke where available, and focused workspace validation for `subwayrat-web` plus any new portal profile.
