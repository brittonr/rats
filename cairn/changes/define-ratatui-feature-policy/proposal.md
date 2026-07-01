## Why

Ratatui exposes optional features for backends, serialization, palette conversions, layout caching, macros, portable atomics, scrolling regions, calendar widgets, underline color, and unstable APIs. The Rats workspace currently relies on a root `ratatui` dependency with default features disabled and selective `crossterm` opt-in, but the policy is implicit.

An implicit policy makes it easy for reusable crates to enable backend features accidentally, for app shells to miss required feature gates, or for unstable Ratatui APIs to enter public crates without an owner decision. A checked feature policy keeps dependency intent explicit across Subwayrat, Ratzilla, Ratcore, and Meteorite parity docs.

## What Changes

- Define a Ratatui feature policy for reusable crates, app shells, web/Ratzilla consumers, and optional unstable APIs.
- Document when `crossterm`, backend alternatives, `serde`, `palette`, `layout-cache`, `macros`, `scrolling-regions`, `portable-atomic`, `widget-calendar`, and unstable features may be enabled.
- Add validation or hygiene checks that reject accidental backend feature leakage and unapproved unstable feature use.
- Link the policy from Ratatui coverage, workspace validation, and affected crate manifests.

## Impact

- **Files**: root and Subwayrat `Cargo.toml` manifests, docs such as `docs/ratatui-coverage.md` and `docs/workspace-validation.md`, optional hygiene scripts, and this Cairn delta under `ratatui-integration`.
- **Testing**: cargo metadata/tree checks, wasm checks for Ratzilla-consumed crates, negative feature-leak fixtures or hygiene checks, focused affected package checks, and Cairn validation/gates when available.
