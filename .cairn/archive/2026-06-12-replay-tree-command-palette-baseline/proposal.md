## Why

`ratcore::interaction_replay` defines renderer-neutral replay machinery, but Rats still needs a concrete adoption slice for widgets where regressions are most likely. Tree navigation and command palette selection are high-value because they combine focus, filtering, movement, disabled states, and cancellation behavior across both toolkit families.

## What Changes

- Add committed replay fixtures for tree navigation and command palette filtering, movement, selection, cancellation, and disabled action handling.
- Keep widget state reducers pure and deterministic so replay scripts can run without terminal or browser I/O.
- Record state snapshot evidence with BLAKE3 hashes for accepted replay outcomes.
- Add negative replay fixtures for stale focus, out-of-bounds movement, unknown commands, malformed text input, and unsupported events.

## Impact

- **Files**: `ratcore` replay fixtures/tests, tree and command palette adapter helpers, optional showcase evidence metadata.
- **Testing**: positive replay scripts for happy paths and negative scripts that prove deterministic diagnostics.
