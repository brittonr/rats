# Ratatui terminal lifecycle and inline viewport decision

This document is evidence for `r[ratatui_integration.terminal_lifecycle]` and `r[ratatui_integration.inline_viewport_decision]`. It records the current Rats decision against Ratatui's `run`, `init`, `try_init`, `restore`, `try_restore`, `TerminalOptions`, `Viewport::Inline`, and `Terminal::insert_before` APIs.

## App-shell lifecycle audit

`rat-showcase` owns terminal setup in `subwayrat/crates/rat-showcase/src/terminal.rs` and tracks capabilities in `terminal/guard.rs`:

| Lifecycle concern | Current owner | Current behavior | Ratatui helper decision |
| --- | --- | --- | --- |
| raw mode | lifecycle guard | records successful `enable_raw_mode` and disables only when acquired | Keep manual because the app needs capability-level failure accounting. |
| alternate screen | lifecycle guard | enters and records alternate screen separately | Keep manual so partial setup can unwind without claiming unacquired state. |
| cursor | lifecycle guard | explicitly hides after alternate-screen entry and shows during cleanup | Keep explicit; panic/early-error restoration uses the same path. |
| mouse capture | lifecycle guard + input adapter | records capture and normalizes left click and wheel events | Keep manual; generic Ratatui helpers do not encode this app's mouse contract. |
| draw loop | typed terminal runtime | draws only for logical invalidation and owns the sole Crossterm poll/read path | Keep app-owned for normalized messages, explicit elapsed timers, and bounded work outcomes. |
| resize redraw | typed terminal runtime | `Event::Resize` becomes a typed resize message and redraws immediately | No special helper required. |
| normal cleanup | lifecycle guard | disables mouse, shows cursor, leaves alternate screen, then disables raw mode | Explicit cleanup reports all failures. |
| setup/runtime errors | guard + `finish_run` | cleanup runs after partial setup, draw error, poll/read error, or normal return; primary errors remain first | Do not replace with a panic-oriented helper. |
| panic cleanup | guard `Drop` | stack unwinding attempts idempotent restoration | Bounded claim only: abort, kill, double panic, and broken terminal drivers are not recoverable. |

## Lifecycle decision

The accepted behavior is **manual app-shell lifecycle with an idempotent capability guard**. The guard preserves raw mode, alternate screen, cursor, and mouse ownership while the typed runtime preserves one event reader and explicit animation timing.

Positive evidence:

- Recorder tests cover full and partial acquisition, ordered/idempotent cleanup, and unwind restoration.
- Error tests preserve the primary `io::ErrorKind` while reporting cleanup-only and primary-plus-cleanup failures.
- `./tools/check-workspace.sh rat-showcase` checks the integrated shell, and `./tools/check-workspace.sh ratcore` keeps shared interaction projections pure.

Negative/edge evidence:

- Cleanup continues after one restoration operation fails and never claims an unacquired capability.
- Unsupported physical events are typed no-ops rather than competing event readers.
- Panic restoration is an attempt during ordinary stack unwinding, not an infallibility claim.
- `ratatui::run`/`init` remain rejected while they cannot express the same mouse, capability-reporting, typed-message, and timer contract.

## Inline viewport decision

`rat-inline` is currently a specialized inline scrollback renderer backed by pure Ratcore view-tree reconciliation in `ratcore/src/inline.rs` and renderer-owned Ratatui code in `subwayrat/crates/rat-inline`.

Decision: **keep `rat-inline` specialized for now, with documented divergence from Ratatui native inline viewport APIs**.

| Inline concern | Current evidence | Native `Viewport::Inline` decision |
| --- | --- | --- |
| keyed widget reconciliation | Ratcore retains opaque state across keyed reorders only when the widget type also matches; type changes discard old state | Preserve type-safe state ownership if a native viewport replaces the current reconciler. |
| scrollback growth | `rat-inline` tests cover commit callbacks when content overflows | Preserve current semantics before wrapping native inline viewport. |
| frame diffing | `identical_frames_produce_empty_diff` proves deterministic no-op diffs | Native viewport does not replace the existing diff contract. |
| resize / width changes | rat-inline owns width-sensitive rendering and markdown/text output | Keep specialized until width-change behavior is compared against native viewport output. |
| commit callbacks | `commit_callback_fires_on_overflow` proves callbacks fire when rows leave the viewport | Native viewport integration must preserve callback timing before adoption. |
| zero-height / shrinking content | pure Ratcore commit computation returns deterministic empty or bounded commit sets | Treat zero-height and shrinking content as no-op/fallback cases unless a future adapter proves native behavior. |
| backend setup failure | renderer shell owns backend setup, Ratcore owns no terminal handles | Native backend failures remain shell diagnostics, never Ratcore state mutation. |

## Functional-core boundary

- Ratcore owns view nodes, reconciliation, commit computation, and deterministic tests only.
- `rat-inline` and app shells own Ratatui buffers, terminal handles, native viewport options, and side effects.
- Future integration may wrap `Viewport::Inline` behind an imperative shell, but accepted behavior must still be proven through the current pure tests and focused package checks.

## Validation evidence

Focused checks:

```bash
cargo fmt --check -p rat-showcase
cargo test -p rat-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh ratcore
nix develop ./ratcore -c cargo test -p rat-inline
bash subwayrat/check-application-runtime-boundaries.sh
```

The inline-viewport checks preserve the original specialized-renderer decision. The runtime checks cover the later lifecycle-guard acceptance; detailed source, transition, effect, invalidation, and failure evidence lives in `docs/application-runtime.md`.
