# Typed application runtime pilot

This document records implementation evidence for `r[application_runtime.*]`. The pilot standardizes a transition shape and adapts the `rat-showcase` event loop; it does not introduce a public runtime framework or a shared Subwayrat/Meteorite executor.

## Source adoption record

| Source | Immutable identity and license | Ideas adapted | Coupling rejected |
| --- | --- | --- | --- |
| Iced book | `iced-rs/book` revision `fae769c12b44fb3aedb3d836332eaf892a0bdc57`; MIT; `Copyright 2024 Héctor Ramón Jiménez` | Explicit state, typed messages, update logic, view logic, and one runtime that delivers interactions and executes effects after update | Iced widgets, `Task`, subscriptions, renderer/window types, executor behavior, and native-renderer assumptions are not Rats cross-renderer APIs. |
| `ratatui-elm` 1.2.1 | `justDeeevin/ratatui-elm` revision `4bc14f64803300058653cde8339a4f152557a2da`; MIT; `Copyright (c) 2025 Devin Droddy` | One terminal-event owner, task results returned as messages, subscriptions joined by the runtime, and reason-based redraw | No direct dependency: the reviewed crate uses Ratatui 0.29 while Rats uses 0.30, mutable domain views, an unbounded message channel, executor-specific features, panic-oriented backend initialization, boolean-only redraw, and `Task::Quit` that explicitly does not cancel pending tasks. |

The Rats implementation is independently authored. No Iced-book or `ratatui-elm` source region was copied, so their notices are recorded as provenance rather than vendored-code notices. Any future source copy must identify the region and preserve its applicable MIT notice.

## Transition convention

A feature may keep its own meaningful types; no universal Ratcore `App` or runtime trait is required. A conforming application transition has:

1. explicit authoritative state and a typed message;
2. accepted state or exact previous state;
3. zero or more declarative effect requests;
4. deterministic typed diagnostics;
5. a logical redraw invalidation plus a subscription projection the runtime diffs;
6. effect results returned through later typed messages.

Existing mappings remain valid:

| Surface | Model/message | Effects and diagnostics | Invalidation mapping |
| --- | --- | --- | --- |
| Ratcore workspace shell | `WorkspaceShellModel` + `WorkspaceShellCommand`; key input may first produce a generation-bound `ResolvedActionBinding`, contextual actions then produce an accepted `ActionRoute` and `WorkspaceContextualActionMessage` | `WorkspaceShellCommandOutput::{effects, diagnostics}`; binding and contextual invocation receipts remain non-executing | An adapter requests redraw only when accepted model/projection state changes; effects remain declarative, and stale catalog/context/route generations produce no runtime message. |
| Meteorite command model | Feature model/message through `met_hooks::use_command_model` | Feature-owned output and diagnostic vectors | Accepted signal commit schedules Dioxus rendering; preserved transitions avoid a signal write. Dioxus owns task and component scheduling. |
| Subwayrat showcase pilot | `application::{Message, Transition}` | Checked work identities, bounded effect delivery, and typed runtime diagnostics | `Invalidation { should_redraw }` is interpreted only by the terminal shell; the frame timer is the `subscriptions(&App)` projection the registry diffs. |

`ratcore` still owns no terminal, renderer, Dioxus signal, executor, filesystem, process, clock read, or async runtime. The provider-neutral deterministic-simulation adapter now observes this transition shape through immutable message/outcome/diagnostic/invalidation/state facts and supplies logical tick, finite choice, event order, and effect result only through separate explicit controls. No observer or ChaosControl handle is stored in authoritative state; see `docs/deterministic-simulation-hooks.md`. The layered key-sequence reducer accepts explicit expiry messages but owns no waiting/timer behavior; see `docs/layered-key-sequence-resolution.md`. The showcase `App` still carries the retained interaction surface, which is renderer state committed by the runtime after a successful draw. Drawing itself is read-only: `draw(frame, &App)` returns one `SurfaceCandidate`, every state-taking widget exposes a by-reference `render_ref`, and a failed draw never returns a candidate, so the previous surface stays routable. When a downstream daemon/service already owns canonical state, even a typed Rats effect remains only a component intent until a frontend adapter attaches current downstream identity, revision, capability, and authorization; see `docs/downstream-application-authority.md`.

## Pre-change runtime inventory

Baseline `cargo test -p rat-showcase` passed 25 unit and 3 integration tests. The original `terminal.rs` behavior was:

| Concern | Pre-change behavior |
| --- | --- |
| physical input | One `crossterm::event::poll`/`read` owner; key press, left click, and wheel events called `App` methods directly. |
| resize | Resize was consumed by the catch-all event branch and became visible on the next unconditional draw. |
| ticks and animation | Every loop iteration called `App::tick`; elapsed input was hard-coded to 50 ms even when input made an iteration complete sooner. |
| redraw | The loop drew before every poll, including after ignored events and while an inactive tab had no visible animation. |
| export | CLI Typst export remained outside the interactive loop and used a separate in-memory terminal backend. |
| setup | Raw mode and alternate-screen/mouse acquisition were imperative and not tracked independently. Cursor hide/show was not explicit. |
| cleanup failure | `?` from draw, poll, or read bypassed normal cleanup; partial setup and panic restoration were not guarded. |

## Subwayrat pilot

`subwayrat/crates/rat-showcase/src/application.rs` now receives only normalized `Input`, `Resize`, explicit elapsed timer, subscription-item, effect-outcome, or ignored-input messages. `terminal/input.rs` is the only Crossterm-to-message adapter. Input and timer messages carry an explicitly shell-supplied observation instant; update logic does not call `Instant::now`. The notification widget gained compatible `*_at` and `is_expired_at` helpers so TTL decisions use the supplied value while existing convenience constructors retain their behavior.

The terminal loop remains the sole physical event reader. It resolves a ready physical event first and leaves an already-due timer ready for the next iteration, so input and timer sources never create competing Crossterm readers. Resize always invalidates immediately. Unsupported physical events become `IgnoredInput` and do not redraw.

### Invalidation policy

- Initial mount redraws once.
- Every transition carries `kind: Accepted | Rejected`. `Rejected` means the reducer refused the message and the model is exactly as it was.
- Accepted normalized keyboard/pointer input redraws immediately. Pointer input that routes to no target, a stale target, or an unsupported target is rejected and does not redraw.
- Keyboard input is accepted conservatively: several legacy widgets do not report whether a key changed them.
- Resize redraws immediately.
- `subscriptions(&App)` is a projection: the animation-timer subscription exists exactly while the model still needs frames (the animated tab, or a pending toast). The shell diffs it against the work registry after every update and starts or cancels work to match; there is no per-transition timer command.
- A due frame exists only while that subscription is active, so the 50 ms deadline appears when the animated tab or a pending toast needs it and disappears when it does not.
- A timer message carries measured elapsed duration into spinner/progress logic and redraws the resulting frame.
- Ignored input is rejected; subscription observations and effect lifecycle diagnostics are accepted without a redraw.

The showcase conservatively treats every supported key message as accepted because several legacy widgets do not expose change results; pointer input reports acceptance from its route, so an unroutable or stale click is a `Rejected` transition. Unsupported backend events are also rejected. A later widget-specific migration may narrow accepted-input invalidation without changing this runtime contract.

### Effect and subscription ownership

Work IDs are checked, non-whitespace strings capped at 96 bytes. The registry rejects more than 64 active records, and a `BTreeMap` gives deterministic shutdown order. The bounded pilot diffs the `subscriptions(&App)` projection into `subscription.animation-timer` records and wraps each draw as `effect.terminal-draw`:

- completion, execution failure, cancellation, replacement, and source closure are typed `WorkOutcome` values;
- keyed replacement terminates the prior ownership record before installing the replacement;
- a bounded FIFO of 16 outcomes preserves completion order and reports pressure instead of blocking or allocating without limit;
- draw and event-source failures return outcomes through `Message::EffectOutcome` before the primary I/O error leaves the loop where practical;
- normal quit leaves the timer to the shutdown sweep, which cancels remaining work in stable ID order;
- no task, subscription, or delivery mutates `App` outside `application::update`.

The pilot adds no executor, thread, future, coroutine, or channel dependency. A future real async effect adapter must preserve these identities/outcomes and requires a focused dependency review.

## Terminal lifecycle guard

`terminal/guard.rs` records successful acquisition of raw mode, alternate screen, hidden cursor, and mouse capture separately. Cleanup disables mouse capture, shows the cursor, leaves the alternate screen, and disables raw mode while continuing after individual restoration failures.

Cleanup is idempotent. Explicit completion reports all cleanup failures; if the run already failed, its `io::ErrorKind` and primary message remain first and cleanup details are appended. `Drop` attempts the same restoration during early return and stack unwinding. This is practical panic restoration, not a claim that process abort, double panic, killed processes, or broken terminal drivers are recoverable.

Recorder tests cover complete setup, partial setup, duplicate cleanup, cleanup failure continuation, primary-plus-cleanup errors, cleanup-only errors, and unwind cleanup. The real shell uses the same generic guard methods as the recorder.

## Renderer boundary

Meteorite continues to use Dioxus signal/runtime ownership through `met-hooks`; it does not depend on the Subwayrat shell. Shared workspace-shell and command-palette evidence compares accepted Ratcore state, typed effects, and diagnostics. Contextual workspace action evidence additionally compares accepted registration/context targets and typed runtime-message identities after generation revalidation; UI applicability is not effect authorization. Checked-in Subwayrat and Meteorite workspace replay artifacts are projections of the same pure replay result, not evidence of one executor.

`subwayrat/check-application-runtime-boundaries.sh` checks workspace metadata and source ownership: no Iced or `ratatui-elm` dependency in this application-runtime slice, while the Iced packages `iced-widgets` and `iced-showcase` are the only workspace members allowed to depend on Iced, and each must; no executor/channel addition to `rat-showcase`, no renderer dependency in Ratcore, no Meteorite dependency on `rat-showcase`, and no Crossterm/Ratatui/Dioxus or ambient clock/event read in the application update files.

The same script enforces the view contract. A `fn render|draw|view` that draws a `Frame`, `Buffer`, or `Rect` may not take `&mut self` — the sole exception is the `ScrollableList` compatibility method that the Elm ledger retracts — and no such function body may assign a field of `self` or of the supplied state or call `set`/`write`/`borrow_mut`/`resize` on them. Renderer-owned facts (a pane's area, a viewport extent) reach the widget from the host as reported values, and every state-taking widget carries a render-does-not-mutate test that paints twice at two heights and compares the state afterwards.

## Verification

Focused commands:

```text
cargo fmt --check -p rat-showcase -p rat-widgets
cargo test -p rat-showcase -p rat-widgets
cargo check -p rat-showcase
cargo test -p ratcore
bash subwayrat/check-application-runtime-boundaries.sh
./tools/check-workspace.sh metadata rat-showcase ratcore hygiene quality
```

The focused post-change test run passed 48 `rat-showcase` unit tests, 3 export integration tests, 159 `rat-widgets` unit tests, and its doctests. Strict no-dependency Clippy passed for both touched packages. Tests cover typed accepted/preserved/ignored messages, explicit elapsed and notification time, resize, active/idle animation, effect ordering/replacement/failure/cancellation/source closure/backpressure/shutdown, physical-event normalization, lifecycle failures, and renderer-independent shared replay baselines.

Workspace `metadata`, `rat-showcase`, `ratcore`, and `hygiene` profiles passed. The root quality command failed closed before reaching the touched renderer packages: its Ratcore run reported 113 stable IDs absent from the current baseline, all in pre-existing Ratcore files outside this pilot. No baseline ID was added or lint weakened; the focused Clippy and boundary checks remain the touched-package lint evidence.

Cairn proposal/design/tasks gates and strict validation were attempted. All remain infrastructure-blocked because `cairn-policy/generated/cairn-policy.json` is absent; that blocker does not relax Rust formatting, tests, dependency boundaries, or focused lint checks.
