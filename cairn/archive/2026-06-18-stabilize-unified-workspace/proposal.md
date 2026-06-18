## Why

The root workspace is now the normal entrypoint for Ratcore, Subwayrat, and Meteorite, but day-to-day validation still relies on scattered memory: which focused commands are reliable, which root checks are intentionally blocked, and which package slices prove a change without touching unrelated formatting drift. A stabilization pass should turn those assumptions into auditable workspace evidence before larger feature work resumes.

## What Changes

- Define a root validation matrix for known-good commands, expected evidence, and known blockers.
- Record baseline and post-change evidence for metadata, focused package checks, and formatting/toolchain drift.
- Keep stabilization changes package-scoped unless the matrix proves a root-wide change is safe.

## Impact

- **Files**: `README.md`, `docs/workspace-validation.md`, `tools/check-workspace.sh`, root Cargo/workspace metadata as needed, `cairn/specs/workspace-validation/spec.md`.
- **Testing**: baseline validation evidence before edits, post-change focused workspace checks, positive checks for supported labels, and negative checks for unsupported labels or missing prerequisites.
