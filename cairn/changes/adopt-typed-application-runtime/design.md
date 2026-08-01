## Context

Ratcore's extraction gate accepts explicit data, validation, reducers, projections, and diagnostics while rejecting terminal, browser, process, filesystem, clock, and async-runtime ownership. The workspace-shell `CommandOutput` is the strongest existing precedent: an accepted or preserved model is returned with declarative effects and diagnostics. Dioxus workspace components already emit typed intents. The remaining gap is the imperative application runtime, especially the Subwayrat showcase loop.

## Source adoption decision

| Source | Adopt | Adapt | Reject |
| --- | --- | --- | --- |
| Iced book `fae769c` | Model/message/update/view vocabulary; state-first design; side-effect-free view construction; runtime ownership of interaction delivery | Apply the pattern to shared reducers and renderer shells without requiring Iced widget types | Adding Iced to the shared/Subwayrat runtime or treating native-only assumptions as cross-renderer requirements; a dedicated renderer remains separate Cairn work |
| `ratatui-elm` `4bc14f6` | One owner for terminal events; tasks return messages; subscriptions join the event loop | Normalized input, cancellable effects, richer invalidation, fallible lifecycle, Ratatui 0.30 compatibility | Direct dependency on its Ratatui 0.29 `Frame`, mutable domain view, panic-heavy backend setup, detached uncancelled tasks, and boolean-only redraw contract |

If implementation copies source rather than independently adapting an idea, the implementation must preserve the applicable MIT notice and identify copied regions. The preferred implementation is an original, bounded app-shell loop.

## Decisions

### 1. Standardize a transition shape, not a universal trait

**Choice:** Application update logic takes explicit model/message input and produces or applies a deterministic transition containing model changes, zero or more effect requests, diagnostics, and logical invalidation. Existing domain-specific output types may satisfy this shape.

**Rationale:** A mandatory generic trait would add abstraction without improving the current pure contracts. The shape can be documented and tested while each feature retains meaningful command, effect, and diagnostic types.

### 2. Keep authoritative domain state separate from renderer state

**Choice:** View logic receives immutable authoritative domain state. Mutable Ratatui widget state, hit maps, frame caches, Dioxus signals, and component lifecycle handles remain renderer-owned and must not become an alternate source of domain truth.

**Rationale:** Ratatui sometimes requires mutable state during rendering, and Dioxus owns reactive handles. Separating those concerns preserves practical renderer APIs while preventing view-time domain mutation.

### 3. Normalize sources before update logic

**Choice:** The Subwayrat runtime maps physical backend events into an application message vocabulary such as logical input, resize, timer, subscription item, and effect completion before invoking update logic. Raw Crossterm events stay in the app-shell adapter.

**Rationale:** Pure tests and replay fixtures should not require a terminal backend. Existing pointer and key adapters remain the normalization seams.

### 4. Effects complete through messages

**Choice:** Shell-owned effect execution uses stable effect/subscription identities. Completion, failure, cancellation, and source closure return typed messages or diagnostics. Replacing a keyed subscription cancels its predecessor, and quitting attempts to cancel or drain owned work according to a documented policy.

**Rationale:** Detached work must not mutate state out of band or survive shutdown without an explicit owner. Stable IDs also permit deterministic tests.

### 5. Use logical invalidation

**Choice:** Update output distinguishes no redraw, immediate redraw, and ongoing animation/timed invalidation. Wall-clock `Instant` values and waiting remain shell-owned; Ratcore animation reducers continue to receive explicit elapsed values.

**Rationale:** A boolean cannot distinguish idle no-op events from an animation that needs another frame. Unconditional 50 ms redraw wastes work, while blocking all timers would regress spinners and effects.

### 6. Restore terminal state through an idempotent guard

**Choice:** Setup records each successfully acquired terminal capability. Guard cleanup unwinds only acquired capabilities, is safe to invoke more than once, and reports restoration failures without hiding the primary run error. Panic restoration is attempted without claiming infallibility.

**Rationale:** Current `?` propagation after `run_loop` can skip cleanup. The previous lifecycle Cairn documented this divergence; this change closes it while preserving explicit mouse capture and tick ownership.

### 7. Do not force the runtime onto Meteorite

**Choice:** Meteorite components continue to use Dioxus execution and signal facilities, but shared semantics enter through typed intents and reducers. Cross-renderer parity compares messages, accepted models, effects, and diagnostics, not executor implementations.

**Rationale:** The common asset is the functional application contract, not a shared event-loop implementation. The focused `adapt-dioxus-command-model-binding` Cairn owns any reusable Dioxus read/dispatch hook and the command-palette production/replay convergence pilot. This change consumes that boundary as evidence when available and does not duplicate its hook or widget scope.

## Validation strategy

- Replay representative logical input and effect-completion messages without a terminal.
- Verify ignored or rejected events preserve accepted state and request no redraw.
- Verify accepted state changes request redraw and animation requests continue only while active.
- Verify keyed task replacement, cancellation, task error, source closure, and quit behavior.
- Exercise setup failure, draw/poll/read failure, normal return, and panic cleanup where the test harness can observe terminal commands.
- Preserve existing mouse capture, resize, TachyonFX timing, export, and browser boundary decisions.

## Risks / Trade-offs

- A runtime refactor can touch a large showcase file; extraction must stay focused and preserve public widget APIs.
- Selective redraw may expose code that previously relied on incidental periodic ticks. Such dependencies must become explicit timer or animation requests.
- Panic hooks are process-global. Prefer a guard plus a narrowly scoped hook and restore the previous hook.
- Runtime-generalization pressure is likely. Do not extract a public runtime crate until the app-shell pilot has at least two real consumers or a clearly reusable tested seam.