## Why

`ratcore/src/workspace_shell/core.rs` is pure and renderer-neutral, but it has grown into a large file that combines identifiers, model types, diagnostics, status rollups, command definitions, reducers, projections, validation, and fixtures. That makes invariants harder to find and increases review cost for changes to the Terminal IDE/workspace shell contract.

## What Changes

- Split the workspace shell core into responsibility-focused modules such as `ids`, `model`, `status`, `diagnostics`, `action`, `reducer`, `projection`, `validation`, and `fixtures`.
- Preserve the existing public `ratcore::terminal_ide_kit` exports and behavior while moving implementation details behind internal modules.
- Keep all workspace shell logic renderer-independent and free of filesystem, process, terminal, browser, clock, and environment dependencies.
- Add positive and negative tests for reducer, validation, projection, and public re-export stability.

## Impact

- **Files**: `ratcore/src/workspace_shell/core.rs`, new `ratcore/src/workspace_shell/*` modules, `ratcore/src/lib.rs` re-export wiring, existing workspace shell tests, and Terminal IDE showcase consumers.
- **Testing**: focused `ratcore` tests, invalid command diagnostics, duplicate/stale ID validation, status rollup tests, public API compile coverage through showcase consumers, and Cairn validation/gates.
