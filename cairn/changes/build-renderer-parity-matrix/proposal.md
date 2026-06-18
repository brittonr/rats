## Why

Subwayrat and Meteorite share goals but expose different renderer stacks, crates, showcase surfaces, and accepted Cairn capabilities. Without a deterministic parity matrix, the next best work is ambiguous: a gap might require shared Ratcore extraction, renderer adapter work, showcase evidence, or an explicit decision that the stacks should differ.

## What Changes

- Define a cross-renderer parity matrix covering feature IDs, families, core ownership, renderer support, evidence, unsupported reasons, and next action.
- Validate the matrix so duplicate features, unknown statuses, missing evidence, and unsupported rows without reasons fail deterministically.
- Publish the matrix as roadmap evidence that can drive future Cairn changes.

## Impact

- **Files**: `docs/renderer-parity-matrix.md`, root README links as needed, optional generated fixture or validation data, `cairn/specs/renderer-parity-matrix/spec.md`.
- **Testing**: positive validation for complete/shared rows, negative validation for malformed rows, and focused checks for any generated matrix tooling.
