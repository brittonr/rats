## Why

Rats now has shared showcase fixtures and generated snapshot documentation, but the next useful product step is to make cross-renderer parity visible and enforceable. Today a component can be demonstrated in `rat-showcase`, `met-showcase`, generated docs, or snapshots without a single release-facing answer to: which fixtures are shared, which renderer supports them, and which evidence proves that support?

## What Changes

- Define a deterministic parity baseline for representative shared fixtures across Subwayrat and Meteorite.
- Generate or maintain a parity matrix that records fixture IDs, component families, renderer support, documentation targets, snapshot evidence, and explicit unsupported reasons.
- Gate generated component docs and snapshot manifests against that parity baseline.
- Add positive and negative validation for missing fixtures, stale rows, missing artifacts, unsupported renderer labels, and unreasoned renderer gaps.

## Impact

- **Files**: showcase fixture coverage, generated docs metadata, snapshot manifest validation, docs parity matrix.
- **Testing**: positive coverage/doc generation checks and negative diagnostics for stale, missing, duplicate, or unsupported parity entries.
