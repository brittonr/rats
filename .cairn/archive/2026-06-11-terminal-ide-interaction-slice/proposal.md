## Why

The `Terminal IDE` showcase tab currently proves static composition, but the accepted scenario says the operator navigates files, invokes commands, opens panels, and views previews. A small interaction slice should make those behaviors deterministic and testable without turning the showcase into a full IDE application.

## What Changes

- Add a pure Terminal IDE showcase interaction state and reducer.
- Wire tab-local keys for tree navigation, preview toggling, command palette selection, and focused test/task status updates.
- Render the selected file, preview visibility, command selection, focus, and task status from that state.
- Add positive and negative tests for state transitions and disabled actions.

## Impact

- **Files**: `cairn/changes/terminal-ide-interaction-slice/*`, `cairn/specs/terminal-ide-kit/spec.md`, `subwayrat/crates/rat-showcase/src/main.rs`.
- **Testing**: run `cargo test --locked -p rat-showcase terminal_ide`, `cargo test --locked -p rat-showcase help_mentions_typst_export_without_running_tui`, `cargo check --locked -p rat-showcase`, and Cairn validation/gates with the explicit Cairn policy.
