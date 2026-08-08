## Phase 1: Adapter boundary

- [x] [serial] [depends:build-clockless-animation-player-core] r[animation_parity.runtime_adapter_boundary] Define renderer-owned capability, time conversion, sample projection, scheduling, cleanup, and diagnostic contracts.
- [x] [parallel] r[animation_parity.shared_hash] Change shared evidence material to exclude renderer implementation details and add cross-renderer equality tests.
- [x] [parallel] r[animation_parity.runtime_failure] Add negative contracts for stale time, stale generation, removed targets, missing capability, late ticks, and unsupported samples.

## Phase 2: Mounted-tabs integration

- [x] [serial] r[animation_parity.mounted_tabs_runtime] Start a presentation player only after an accepted mounted-tabs selection commit and preserve caller-owned selection authority.
- [x] [parallel] r[animation_parity.mounted_tabs_runtime.scenario] Add deterministic start, midpoint, completion, rejected-input, and rapid-replacement fixtures.
- [x] [parallel] r[animation_parity.runtime_cleanup] Add cancellation and cleanup behavior for unmount, terminal teardown, target removal, and adapter replacement.

## Phase 3: Renderer execution

- [x] [parallel] r[animation_parity.subwayrat_runtime] Implement the Subwayrat adapter with explicit event-loop time, scheduling translation, bounded tab regions, and TachyonFX behind the adapter.
- [x] [parallel] r[animation_parity.meteorite_runtime] Implement the Meteorite adapter with explicit browser time, scheduling translation, and renderer-owned CSS classes or variables.
- [x] [parallel] r[animation_parity.runtime_motion] Prove full-motion, snap, shorten, simplify, and no-op behavior across supported adapter paths.

## Phase 4: Evidence and migration

- [x] [serial] r[animation_parity.runtime_evidence] Capture normalized lifecycle checkpoints, equal shared hashes, distinct renderer artifacts, diagnostics, and documented visual divergence.
- [x] [parallel] r[animation_parity.compatibility_migration] Move new implementation mapping out of Ratcore and document the compatibility status of the old projection API.
- [x] [serial] r[animation_parity.runtime_verification] Run focused Ratcore, Rat Widgets, Met Widgets, mounted terminal, browser, renderer matrix, formatting, and Cairn checks.
