## Why

The combined workspace intentionally preserves some legacy subproject files, but stale assumptions can still creep back in: old package names, split-workspace instructions, SSH dependencies for ratcore, TODOs without owners, and cleanup comments that no longer match the root workflow. A cleanup inventory should separate harmless compatibility files from actionable drift.

## What Changes

- Add a deterministic workspace hygiene inventory for TODO/FIXME notes, stale split-workspace references, dependency anomalies, and documentation drift.
- Define checks or review rules that keep known gotchas visible, especially path dependencies and showcase package names.
- Pair cleanup changes with before/after evidence and positive or negative tests when behavior changes.

## Impact

- **Files**: `docs/workspace-hygiene.md`, `README.md`, workspace manifests, crate docs, dependency declarations as needed, `cairn/specs/workspace-hygiene/spec.md`.
- **Testing**: inventory validation, positive checks for accepted compatibility references, negative checks for stale dependency/package-name patterns, and focused package checks for touched crates.
