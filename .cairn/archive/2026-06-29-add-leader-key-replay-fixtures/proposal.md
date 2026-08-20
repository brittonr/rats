## Why

The interaction replay adoption matrix still lists Leader-key coverage as pending. Leader-key menus are high-interaction command surfaces: opening the menu, entering submenus, activating actions, rejecting disabled actions, and dismissing unsupported keys should be proven through renderer-neutral replay before renderer artifacts or screenshots claim parity.

## What Changes

- Add a pure leader-key replay target over the existing `ratcore::leaderkey` state machine.
- Add positive replay coverage for open/root navigation, submenu entry, and action activation.
- Add negative replay coverage for disabled actions, stale focus targets, and unsupported keys.
- Publish replay adoption evidence and update the Cairn interaction replay spec.

## Impact

- **Files**: `ratcore/src/evidence/widgets/*`, replay tests, `docs/interaction-replay-fixtures.md`, and Cairn specs/archive.
- **Testing**: focused `ratcore` replay tests, positive and negative leader-key scripts, quality/pre-commit gate, and Cairn validation/gates.
