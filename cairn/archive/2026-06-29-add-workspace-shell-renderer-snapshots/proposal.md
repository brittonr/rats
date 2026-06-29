## Why

Workspace shell replay already proves deterministic model behavior, but the replay adoption matrix still records renderer snapshots as pending. Consumers need checked DOM/TUI artifact evidence so renderer-specific surfaces can prove they are consuming the same replay outcomes without relying on browser or terminal runtime scraping.

## What Changes

- Add deterministic workspace shell replay renderer artifacts for the positive and negative fixtures.
- Bind each artifact to fixture ID, renderer label, artifact path, generator identity, and BLAKE3 content hash.
- Validate missing, stale, duplicate, unsupported, and malformed artifact evidence with pure tests.
- Surface the artifact evidence in docs and renderer parity evidence.

## Impact

- **Files**: `ratcore/src/evidence/*`, generated replay snapshot artifacts under `docs/generated/`, Meteorite workspace shell evidence projection, docs, and Cairn specs for `interaction-replay` and `terminal-ide-kit`.
- **Testing**: positive artifact generation/checked-in parity tests, negative validation tests for stale or unsupported artifacts, focused `ratcore` checks, and workspace validation gates.
