## Why

Ratatui now exposes `run`, `init`, `try_init`, `restore`, `TerminalOptions`, `Viewport`, inline rendering helpers, panic-hook restoration, and clearer guidance for when to construct `Terminal` manually. `rat-showcase` still owns raw-mode and alternate-screen setup directly, while `rat-inline` implements a separate scrollback renderer rather than documenting how it relates to Ratatui's native inline viewport path.

Manual lifecycle code can be correct, but the workspace lacks a decision record for when to use Ratatui's helpers, when to keep manual crossterm setup, and how inline rendering should interact with `Viewport::Inline` / `Terminal::insert_before`.

## What Changes

- Audit app shells and inline renderers against Ratatui's current lifecycle helpers.
- Migrate `rat-showcase` or future app shells to `run` / `try_init` / `try_restore` when behavior and mouse capture needs can be preserved.
- Decide whether `rat-inline` should wrap Ratatui's native inline viewport APIs or remain a specialized renderer with documented divergence.
- Add positive and negative lifecycle tests or smoke evidence for cleanup, resize, mouse capture, panic/error restoration, and inline viewport behavior.

## Impact

- **Files**: `subwayrat/crates/rat-showcase/src/terminal.rs`, `subwayrat/crates/rat-inline/*`, docs covering terminal lifecycle/inline rendering, `docs/ratatui-coverage.md`, and this Cairn delta under `ratatui-integration`.
- **Testing**: baseline `rat-showcase` behavior evidence, post-change showcase check, pure `rat-inline` tests, terminal lifecycle smoke where practical, negative setup/restore diagnostics, and Cairn validation/gates when available.
