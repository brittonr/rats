## Why

The workspace already has useful validation entrypoints, but contributors still need to remember which labels exist, which checks require a dev shell, and how to interpret failures from pre-commit, Octet, formatting, and package tests. Tightening the tooling should make supported profiles explicit, failures deterministic, and evidence easy to cite.

## What Changes

- Add named validation profiles for common focused checks and quality gates.
- Improve prerequisite and unsupported-profile diagnostics so failures name the requested profile and supported alternatives.
- Record concise validation receipts or evidence snippets for package, showcase, metadata, formatting, and quality profiles.

## Impact

- **Files**: `tools/check-workspace.sh`, validation helper scripts as needed, `docs/workspace-validation.md`, `README.md`, `cairn/specs/workspace-validation/spec.md`.
- **Testing**: positive profile checks, negative unsupported-profile checks, missing-prerequisite diagnostics, and focused checks for any changed scripts.
