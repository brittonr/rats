## Why

Rats already uses renderer-neutral commands, reducers, effect requests, typed intents, and deterministic diagnostics in focused Ratcore modules, especially the workspace shell. The application shells do not yet apply one equally explicit runtime contract. `rat-showcase` mixes terminal lifecycle, physical event dispatch, periodic ticking, model mutation, and unconditional redraw in one loop, and an error returned by the loop can bypass terminal cleanup.

The Iced architecture and `ratatui-elm` provide useful reference shapes: typed messages, explicit update and view logic, task results returned as messages, subscriptions merged by the runtime, and redraw only when needed. Direct framework adoption is not appropriate: Rats has separate Ratatui and Dioxus renderers, `ratatui-elm` 1.2.1 depends on Ratatui 0.29 while the workspace uses 0.30, and its lifecycle, mutable view, task cancellation, and error behavior do not satisfy the current Rats boundary.

## What Changes

- Define a Rats application-runtime convention for typed messages, explicit update logic, immutable domain views, declarative effects, diagnostics, and logical invalidation.
- Keep the convention compatible with plain Rust reducers instead of requiring a universal runtime trait in Ratcore.
- Adapt the useful `ratatui-elm` event/task/subscription model into a Subwayrat app-shell pilot without taking a direct dependency on `ratatui-elm` or Iced.
- Refactor the `rat-showcase` shell so terminal input, resize, timer, and effect-completion events enter through one typed message boundary.
- Add an RAII lifecycle guard that attempts to restore raw mode, alternate screen, cursor, and mouse capture on normal return, early error, and panic where practical.
- Replace unconditional redraw with explicit invalidation while preserving animation deadlines and responsive resize behavior.
- Record source revisions, adopted ideas, rejected coupling, and validation evidence.

## Out of Scope

- Replacing Dioxus' runtime or forcing Ratatui and Dioxus to share one executor. The focused `adapt-dioxus-command-model-binding` Cairn owns the reusable Dioxus read/dispatch binding and command-palette production/replay pilot; this runtime change owns only the cross-renderer application contract.
- Moving terminal handles, clocks, futures, filesystem access, or renderer state into Ratcore.
- Adding PTY terminal emulation or application persistence; those have separate Cairns.
- Rewriting every Subwayrat widget around a framework-level `App` trait.
- Claiming that renderer-local focus, layout caches, or component lifecycle state must be immutable.

## Impact

- **Files**: `subwayrat/crates/rat-showcase/src/terminal.rs`, focused showcase shell/runtime modules, `docs/ratatui-terminal-lifecycle.md`, `docs/rat-showcase-shell.md`, `docs/ratcore-invariants.md`, and a new accepted application-runtime specification.
- **Dependencies**: no Iced or `ratatui-elm` dependency; any executor/channel dependency requires an explicit app-shell feature and dependency audit.
- **Testing**: pure message/update tests, invalidation tests, task/subscription cancellation and closure tests, terminal lifecycle failure tests where practical, existing mouse/animation checks, focused `rat-showcase` and `ratcore` checks, and Cairn gates.
- **Sources reviewed**: Iced book revision `fae769c12b44fb3aedb3d836332eaf892a0bdc57` and `ratatui-elm` revision `4bc14f64803300058653cde8339a4f152557a2da`.