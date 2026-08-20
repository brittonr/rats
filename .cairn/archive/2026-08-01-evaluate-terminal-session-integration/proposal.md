## Why

The terminal IDE kit models workspaces, panes, task status, focus, actions, and effect requests but intentionally leaves PTYs and subprocesses to applications. `iced_term` demonstrates a useful terminal-emulator feature set—per-session identity, PTY event subscriptions, terminal-mode bindings, focus, selection, resize, scrolling, hyperlinks, and split instances—but it is tightly coupled to Iced 0.14 and exposes several panic, direct-link-opening, and channel-failure behaviors that do not satisfy Rats boundaries.

Adding a terminal emulator without a concrete consumer would introduce a large process, parser, rendering, security, and platform surface. This Cairn creates a go/no-go gate and, only if approved, a bounded adapter plan based on `alacritty_terminal` or another engine rather than a direct `iced_term` dependency.

## What Changes

- Record the reviewed `iced_term` revision, capability inventory, license, transitive engine, and direct-integration rejection.
- Require a named native/Tauri application consumer and a renderer/platform matrix before adding terminal-emulation dependencies.
- Define the candidate separation among pure session descriptors/projections, an app-owned PTY/terminal service, and renderer-owned Ratatui or Dioxus adapters.
- Specify acceptance criteria for typed intents, events, snapshots, effects, bounded/coalesced redraw signaling, bindings, security policy, and deterministic diagnostics without implementing the engine in this change.
- Keep URI opening, clipboard, process spawning, environment, working directory, and browser transport under application policy.
- Record an explicit approve, defer, or reject decision. Approval opens a separate bounded implementation Cairn; it does not add dependencies in this exploration.

## Out of Scope

- Implementing or prototyping a PTY, terminal engine, renderer adapter, or public terminal API in this change.
- Adding Iced as a renderer or taking a direct dependency on `iced_term`.
- Writing a VT parser or PTY implementation from scratch when an audited engine can be used.
- Spawning local PTYs in standalone browser WASM.
- Claiming native Meteorite DOM parity from an embedded Ratzilla or terminal-cell surface.
- Persisting live terminal engines, process IDs, raw environment variables, or PTY handles.
- Full shell-product features such as SSH session management, multiplexer compatibility guarantees, shell integration, or secret storage.

## Impact

- **Files**: decision/evidence docs, renderer parity matrix, terminal IDE documentation, and an accepted terminal-session integration gate/specification.
- **Dependencies**: no new terminal, Iced, Alacritty, PTY, executor, clipboard, or URI-opening dependency in this exploration. Any approved implementation requires a follow-up Cairn and private/feature-gated dependency audit.
- **Testing**: local spec/requirement validation, dependency-tree evidence proving no implementation dependency was added, capability/platform consistency checks, existing focused Ratcore checks, and Cairn gates.
- **Source reviewed**: `iced_term` revision `53e15281363d7db7add19115def5d8cdaab67bad` (0.8-era API, MIT) using Iced 0.14 and `alacritty_terminal` 0.25.1.