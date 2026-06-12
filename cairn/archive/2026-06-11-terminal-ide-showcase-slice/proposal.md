## Why

The terminal IDE kit has a pure shell core in `ratcore`, but the Subwayrat showcase does not expose a visible flow for operators to inspect it. The accepted spec calls for a showcase flow; a narrow first slice should make the shell regions, shared command metadata, adapters, diagnostics, and reusable panels visible without building a full IDE application.

## What Changes

- Add a `Terminal IDE` tab to `rat-showcase`.
- Render a deterministic sample workspace using `ratcore::terminal_ide_kit` regions and action projections.
- Show project navigation, editor content, preview/status areas, command metadata, diff output, and diagnostics in one integrated flow.
- Add a focused export/test assertion so the showcase slice stays discoverable.

## Impact

- **Files**: `cairn/changes/terminal-ide-showcase-slice/*`, `subwayrat/crates/rat-showcase/*`.
- **Testing**: run `cargo test -p rat-showcase terminal_ide`, `cargo test -p ratcore terminal_ide_kit`, and `cargo check -p rat-showcase` with `RUSTC_WRAPPER=` to avoid the local sccache artifact issue.
