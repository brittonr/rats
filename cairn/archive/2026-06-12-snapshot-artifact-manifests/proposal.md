## Why

The snapshot documentation workflow now describes BLAKE3 manifests and generated evidence, but the repository still has placeholder snapshot rows for key shared fixtures. That leaves parity claims hard to verify and keeps `chrome.shell` marked as missing even though the root validation path is now stable.

## What Changes

- Add deterministic snapshot artifacts for `dialog.basic`, `chrome.shell`, and `theme.tokens` across the supported Subwayrat Typst and Meteorite DOM adapters.
- Add a checked-in BLAKE3 snapshot manifest that records fixture IDs, renderers, artifact paths, logical sizes, generator metadata, and source fixture references.
- Generate/update documentation evidence from the same manifest so component docs cite real artifact hashes instead of placeholders.
- Extend snapshot validation tests to cover the built-in manifest and reject stale checked-in documentation or artifact bytes.

## Impact

- **Files**: `ratcore/src/manual/*`, `ratcore/src/catalog/showcase.rs`, `docs/generated/**/*`, `docs/theme-token-previews.md`, `docs/showcase-fixture-coverage.md`, `cairn/specs/snapshot-docs/spec.md`, `cairn/specs/showcase-fixtures/spec.md`.
- **Testing**: baseline `./tools/check-workspace.sh ratcore`, then post-change `ratcore`, `rat-showcase`, `met-showcase`, generated evidence assertions, and Cairn validation.
