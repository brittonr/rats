# Ratatui terminal lifecycle and inline viewport decision

This document is evidence for `r[ratatui_integration.terminal_lifecycle]` and `r[ratatui_integration.inline_viewport_decision]`. It records the current Rats decision against Ratatui's `run`, `init`, `try_init`, `restore`, `try_restore`, `TerminalOptions`, `Viewport::Inline`, and `Terminal::insert_before` APIs.

## App-shell lifecycle audit

`rat-showcase` currently owns terminal setup in `subwayrat/crates/rat-showcase/src/terminal.rs`:

| Lifecycle concern | Current owner | Current behavior | Ratatui helper decision |
| --- | --- | --- | --- |
| raw mode | `rat-showcase` terminal shell | calls `crossterm::terminal::enable_raw_mode()` before terminal construction | Keep manual until a fallible helper path proves identical mouse/error behavior. |
| alternate screen | `rat-showcase` terminal shell | enters `EnterAlternateScreen` before constructing `Terminal` | Keep manual because the shell also batches mouse capture with screen setup. |
| mouse capture | `rat-showcase` terminal shell | enables `EnableMouseCapture` and dispatches left click, scroll up, and scroll down events | Keep manual; Ratatui lifecycle helpers do not by themselves encode the app's mouse-capture contract. |
| draw loop | `run_loop` | draws every tick and dispatches input after `crossterm::event::poll` | Compatible with Ratatui `run` in principle, but current loop owns app tick timing and event dispatch explicitly. |
| resize redraw | `run_loop` | redraws on the next normal loop iteration after terminal events | Positive baseline is the existing `rat-showcase` check; no special helper required. |
| normal cleanup | `run_interactive` | disables raw mode, leaves alternate screen, and disables mouse capture after `run_loop` returns | Candidate for `try_restore` only after failure-path restoration is made explicit. |
| setup/restore errors | `run_interactive` return value | propagates `std::io::Result` from setup, draw, poll, read, and cleanup calls | Future improvement: split setup/restore into a guard so failed draw/poll still attempts cleanup. |
| panic cleanup | not explicitly guarded in `rat-showcase` | no local panic hook/guard in the showcase shell | Documented divergence; add a guard or Ratatui helper migration before claiming panic cleanup. |

## Lifecycle decision

The current accepted behavior is **manual app-shell lifecycle with documented divergence**. Do not migrate `rat-showcase` to `ratatui::run` or `ratatui::init` until the migration preserves:

- raw mode and alternate screen setup;
- mouse capture and mouse dispatch for click/scroll events;
- app-owned tick timing;
- normal cleanup;
- deterministic error reporting for failed setup, draw, event read, and restore;
- a reviewed panic/early-return cleanup story.

Positive evidence:

- `./tools/check-workspace.sh rat-showcase` checks the showcase binary still compiles with the current lifecycle shell.
- `./tools/check-workspace.sh ratcore` keeps shared terminal/interaction projections pure.

Negative/edge evidence:

- Failed setup or draw currently returns `std::io::Result` and does not silently continue.
- Panic cleanup is not yet claimed; it is recorded as a divergence until a guard or helper migration owns it.
- Unsupported helper paths are explicit: helpers that cannot express mouse capture plus app tick timing are not accepted for this shell yet.

## Inline viewport decision

`rat-inline` is currently a specialized inline scrollback renderer backed by pure Ratcore view-tree reconciliation in `ratcore/src/inline.rs` and renderer-owned Ratatui code in `subwayrat/crates/rat-inline`.

Decision: **keep `rat-inline` specialized for now, with documented divergence from Ratatui native inline viewport APIs**.

| Inline concern | Current evidence | Native `Viewport::Inline` decision |
| --- | --- | --- |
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

Baseline checks before this docs-only decision:

```bash
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh ratcore
nix develop ./ratcore -c cargo test -p rat-inline
```

All three passed before recording this decision. Post-change Cairn validation/gates cover the lifecycle package and accepted spec sync/archive.
