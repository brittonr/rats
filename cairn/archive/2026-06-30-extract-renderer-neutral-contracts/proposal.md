## Why

The workspace has two renderer stacks, Subwayrat and Meteorite, plus `ratcore` as the pure shared logic crate. Some behavior now exists as parallel renderer-owned models or ad hoc adapters even when the underlying contract is renderer-neutral. Without an explicit extraction gate and inventory, maintainers can either duplicate logic or move too much renderer-specific detail into `ratcore`.

## What Changes

- Add a renderer-neutral contract extraction process for behavior shared by Subwayrat and Meteorite.
- Publish an inventory of candidate shared contracts with owner, current renderer status, extraction rationale, evidence, and next action.
- Define acceptance criteria for moving logic into `ratcore`: pure inputs/outputs, no renderer or I/O dependencies, stable diagnostics, and positive/negative tests.
- Tie shared-core extraction decisions back to the renderer parity matrix so roadmap rows identify whether work belongs in `ratcore`, a renderer adapter, showcase evidence, or an intentional divergence note.

## Impact

- **Files**: `ratcore` modules for accepted pure contracts, renderer parity docs/data, existing Subwayrat and Meteorite adapters, invariant docs/tests, and Cairn specs.
- **Testing**: pure ratcore tests for extracted contracts, renderer adapter compile/tests, positive and negative contract cases, parity matrix validation, and Cairn validation/gates.
