## Why

Ratatui's current custom widget guidance recommends implementing `Widget` or `StatefulWidget` for references such as `&MyWidget` or `&mut MyWidget` so widgets can be reused without being consumed. Many Subwayrat components instead expose bespoke `render(&mut Frame, area)` methods or implement consuming `StatefulWidget` values.

Those APIs work, but they make composition less idiomatic for Ratatui 0.30 users, reduce automatic readiness for `WidgetRef`, and produce inconsistent call patterns across the workspace. A compatibility-preserving trait adoption pass can align new and refactored widgets with Ratatui's current pattern.

## What Changes

- Define a workspace rule for new and touched Subwayrat widgets to implement `Widget` / `StatefulWidget` on references when state ownership allows it.
- Add reference-based impls for selected high-value widgets while keeping existing render methods as compatibility shells.
- Separate pure projection/state updates from thin Ratatui rendering shells during each migration.
- Add positive and negative tests for reference reuse, state preservation, invalid state, and zero-area rendering.

## Impact

- **Files**: selected `subwayrat/crates/rat-*` render modules, `rat-widgets` public components, showcase call sites where useful, docs/coverage matrix rows, and this Cairn delta under `ratatui-integration`.
- **Testing**: focused widget render tests using `TestBackend` or `Buffer`, positive reference-reuse tests, negative invalid-state/zero-area tests, compatibility checks for existing render methods, package checks, and Cairn validation/gates when available.
