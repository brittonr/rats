## Context

Rats has renderer-neutral workspace shell and pointer contracts, but no terminal-emulation engine. A terminal emulator combines at least four distinct concerns:

1. session metadata and lifecycle projections;
2. PTY/process and terminal parser ownership;
3. grid/snapshot delivery and redraw scheduling;
4. renderer input, focus, selection, clipboard, and URI policy.

These concerns must not collapse into Ratcore or a reusable component API. `iced_term` is a reference implementation for behavior, not a compatible backend crate: its backend uses Iced size/modifier types, its view is an Iced canvas widget, and direct integration would add an unrelated rendering stack.

## Source adaptation decision

Adapt from `iced_term` revision `53e1528`:

- stable per-session routing across split panes;
- explicit terminal commands and backend events;
- one PTY subscription per live terminal;
- terminal-mode-sensitive keyboard and mouse bindings;
- focus-aware input;
- cell-measurement-driven resize;
- selection, scrollback, cursor, theme, and hyperlink capability inventory.

Do not reproduce:

- direct `open::that` URI execution inside the terminal backend;
- panic on channel closure, invalid color, or URI-open failure;
- silent loss of important events through opportunistic `try_send`;
- renderer/framework types in backend or shared contracts;
- full-grid cloning as the only redraw publication strategy;
- caller-supplied IDs without duplicate/stale validation.

Copied code, if any, must preserve MIT attribution. Prefer integration with the underlying terminal engine through original Rats adapters.

## Decisions

### 1. Require a consumer and capability gate

**Choice:** No terminal engine dependency is added until evidence names a native or Tauri application consumer, required capabilities, supported platforms, renderer target, process/security owner, and maintenance fallback.

**Rationale:** The current showcase is evidence infrastructure, not by itself sufficient product demand for a PTY stack.

A valid approval names at least:

- why subprocess-backed terminal content is needed instead of task-output text;
- native OS targets and browser/Tauri transport expectations;
- one first renderer and one bounded interaction flow;
- required VT/mouse/selection/clipboard/URI behavior;
- dependency size, MSRV, license, and release/update policy;
- who owns shell selection, environment, working directory, and process shutdown.

### 2. Preserve three implementation layers

**Choice:**

- Ratcore may own pure IDs, requested capabilities, lifecycle/status projections, binding policy inputs, and diagnostics only when multiple renderers consume them.
- A private app service owns PTY spawn, parser/engine state, input bytes, process exit, resize calls, and resource cleanup.
- Ratatui/Dioxus adapters own physical events, cell measurement, focus handoff, rendering, clipboard integration, and URI confirmation UI.

**Rationale:** This follows the established extraction gate and keeps process side effects out of shared crates.

### 3. Use a Rats-owned protocol

If approved, the bounded protocol should distinguish:

- **intent**: spawn, write bytes, resize cells, scroll, start/update/end selection, focus, close;
- **event**: spawned, dirty, title changed, bell, exited, failed, capability changed;
- **snapshot**: renderer-neutral visible cells/cursor/selection/hyperlink metadata with a monotonic revision, if a shared snapshot proves necessary;
- **effect**: open URI, read/write clipboard, request confirmation, or application-level process action;
- **diagnostic**: duplicate/stale ID, invalid size, unsupported mode, channel closure, process failure, decode/engine failure, and policy denial.

No Alacritty, Iced, Crossterm, Dioxus, DOM, or OS handle type crosses the pure public seam.

### 4. Separate state delivery from redraw delivery

**Choice:** PTY output is applied to the terminal engine without routing every byte through an unbounded UI message queue. The renderer receives coalescible dirty revisions, while exit, failure, title, bell, and capability changes use reliable ordered delivery or explicit overflow diagnostics.

**Rationale:** Output bursts should coalesce redraw work without losing terminal state or lifecycle facts.

### 5. Make process and external actions policy-controlled

**Choice:** Shell program, arguments, environment, working directory, URI opening, and clipboard access are validated by the application. Hyperlink detection yields metadata/effects; it never launches an external process from parser or renderer code.

**Rationale:** Terminal content is untrusted and can contain malicious paths, escape sequences, or links.

### 6. Treat browser support as a transport divergence

**Choice:** Standalone browser WASM cannot spawn a local PTY. Meteorite browser support, if required, must use a Tauri/native bridge or an authenticated remote terminal transport with a separate Cairn. A DOM rendering adapter does not by itself satisfy process support.

**Rationale:** Renderer parity and process availability are different capabilities.

### 7. A defer outcome is valid

**Choice:** If the gate lacks a consumer or acceptable dependency/security evidence, close the change with a documented defer status, capability matrix, and revisit trigger. Do not create placeholder terminal APIs in Ratcore.

**Rationale:** An explicit no-go decision prevents speculative shared abstractions and accidental dependency creep.

## Follow-up implementation evidence if approved

This exploration does not implement a terminal service. An approval decision must open a separate Cairn whose acceptance evidence includes:

- pure ID/capability/diagnostic tests without a process;
- fake terminal service tests for spawn, dirty coalescing, title, exit, failure, stale messages, close, and overflow;
- native PTY integration smoke with deterministic commands and bounded timeout;
- renderer tests for resize rounding/clamping, focus arbitration, global shortcut versus terminal binding policy, selection, scroll, cursor, Unicode/wide cells, and mouse modes;
- security tests for denied URI, invalid shell/cwd/env, clipboard denial, and untrusted title/link content;
- resource tests for duplicate session, close during output, process exit, dropped renderer, and application shutdown.

## Exploration validation

- Check that the capability matrix separates process, transport, rendering, and input claims for all four renderer/platform cells.
- Check that every approval criterion has a named owner, evidence target, failure policy, and unsupported fallback.
- Prove through dependency metadata that this exploration adds no terminal engine, PTY, Iced, clipboard, URI-opening, or executor dependency.
- Record approve, defer, or reject status in terminal IDE and renderer parity evidence without creating placeholder APIs.

## Closeout decision

**Defer.** The workspace has no concrete native or Tauri application consumer, interactive subprocess workflow that exceeds task-output rendering, first renderer/OS commitment, process-security owner, or dependency/update budget. `docs/terminal-session-integration.md` records the source audit, four-target capability matrix, candidate boundary, ownership, delivery, security, binding, pilot evidence, dependency proof, and revisit triggers. No implementation dependency or placeholder API is approved. A maintained consumer must pass the gate and open a bounded follow-up Cairn before any private prototype; public API, second-renderer, and browser/remote transport work require subsequent explicit decisions.

## Risks / Trade-offs

- `alacritty_terminal` is an internal engine with API churn; pinning and update ownership are necessary.
- Terminal snapshots can be expensive. Revisioned/coalesced publication needs measurement before becoming public API.
- Nested terminal input in a Ratatui app has shortcut and mouse-capture conflicts. Focus policy must be explicit.
- Dioxus DOM-per-cell rendering may not perform adequately; canvas or another renderer can be considered only after measurement.
- A prototype can accidentally become a public compatibility promise. Keep it private and feature-gated until capability and failure evidence is complete.