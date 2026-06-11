## Why

Interactive widgets are difficult to regression-test because behavior depends on long sequences of key and mouse inputs. Bugs in spreadsheet editing, nodegraph wiring, leader-key menus, tree navigation, and chrome menus often appear only after a sequence of state transitions. A deterministic replay harness would make those sequences reusable evidence.

## What Changes

- Add a renderer-neutral interaction script format for logical key, mouse, resize, and command events.
- Provide replay runners that feed scripts into pure widget models and thin renderer shells.
- Record deterministic state snapshots and optional render snapshots with BLAKE3 hashes.
- Add positive and negative replay fixtures for happy paths, invalid inputs, stale focus, disabled actions, and boundary geometry.

## Impact

- **Files**: replay fixture schema/source, ratcore test helpers, renderer harness helpers, widget-specific replay tests.
- **Testing**: reusable replay fixtures with positive and negative assertions.
