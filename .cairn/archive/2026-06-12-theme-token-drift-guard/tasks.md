## Phase 1: Drift guard

- [x] [serial] r[theme_tokens.drift_guard] Define deterministic freshness metadata for theme token source, generator identity, and renderer artifacts.
- [x] [serial] r[theme_tokens.drift_guard] Add a validation path that fails stale or missing generated Rust/CSS artifacts before runtime.
- [x] [parallel] r[theme_tokens.drift_guard.scenario] Add positive tests for fresh built-in theme artifacts.
- [x] [parallel] r[theme_tokens.drift_guard.scenario] Add negative tests for stale hashes, missing artifacts, unsupported generator versions, invalid color values, and unsupported renderer mappings.

## Phase 2: Preview matrix

- [x] [serial] r[theme_tokens.preview_matrix] Add fixture-backed theme preview matrices for built-in themes in `rat-showcase` and `met-showcase`.
- [x] [parallel] r[theme_tokens.preview_matrix.scenario] Add positive preview coverage for shared semantic colors, emphasis, variants, disabled state, focused state, and danger/warning/success states.
- [x] [parallel] r[theme_tokens.preview_matrix] Add negative coverage for preview rows whose required token or renderer mapping is missing.

## Phase 3: Maintainer workflow

- [x] [serial] r[theme_tokens.drift_guard] Document the regenerate, validate, and review workflow for theme token changes.
