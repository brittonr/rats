## Why

`subwayrat/crates/rat-showcase/src/main.rs` is still the highest-friction modularity hotspot in the workspace. It mixes CLI parsing, terminal setup, event-loop orchestration, tab-local demo state, key handling, rendering, export generation, and fixture/parity evidence in one large file. That makes small showcase updates hard to review and increases the chance that a tab-local change affects process-shell behavior.

## What Changes

- Finish the behavior-preserving extraction of the showcase binary into a thin entrypoint plus `cli`, `terminal`, `app`, `export`, and `tabs/*` modules.
- Move each high-volume tab behind a stable tab module seam for state, input actions, rendering, help metadata, and export contribution.
- Preserve existing CLI help, tab order, keybinding hints, Typst export ordering, fixture/parity content, and validation evidence.
- Add positive and negative tests for tab routing, missing export contributors, invalid tab IDs, and unsupported tab actions.

## Impact

- **Files**: `subwayrat/crates/rat-showcase/src/main.rs`, new or expanded `subwayrat/crates/rat-showcase/src/{cli,terminal,app,export,state}.rs`, `subwayrat/crates/rat-showcase/src/tabs/*`, focused showcase tests, and showcase shell evidence docs if export snapshots move.
- **Testing**: baseline help/export capture, package-scoped `rat-showcase` check, tab routing unit tests, invalid-route negative tests, export parity checks, and Cairn validation/gates.
