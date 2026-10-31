# Dioxus command-model binding evidence

## Source-adoption record

Rats reviewed `mibes404/dioxus_tea` package `dioxus-tea` version `0.1.10` at revision `627f0b96f8a168f443c73f19bc0e92b8f8cb2bda`.

- Its workspace requests Dioxus `0.7.0`. The reviewed upstream `Cargo.lock` resolves Dioxus `0.7.9`; Rats now resolves Dioxus `0.7.10`.
- Its package metadata declares `MIT OR Apache-2.0`. The repository `LICENSE` contains the MIT license and copyright notice `Copyright (c) 2025 Marcel Ibes`.
- The reviewed upstream package tests and strict Clippy check passed.
- Independently adapted ideas: an explicit read-only model handle, typed message dispatch, optional caller-owned context sharing, and ordinary Rust reducer tests.
- Rejected coupling: the Dioxus-owned `TeaModel` trait, mandatory `Default + Clone + PartialEq`, implicit default initialization, in-place model-only updates, render-time `send`, and pure updates deferred through `use_coroutine` plus an unbounded receiver.
- Rats adds no `dioxus-tea` dependency and copies no upstream implementation. `met-hooks` implements the binding against Rats transition needs; Ratcore models implement no Dioxus-owned trait.
- If source is copied later, the copied region must be identified and the applicable MIT notice (or the selected alternative license terms) preserved. This record does not authorize calling independently adapted architecture a source copy.

## Binding contract

`met_hooks::use_command_model` accepts an explicit one-shot initializer and a typed update function. `CommandModelBinding::state` returns a Dioxus `ReadSignal`; there is no public writable signal or arbitrary model mutation API. `dispatch` calls update once, writes only an accepted next model, completes the write before returning, and returns typed output and diagnostics without executing them.

The binding does not require model-wide `Default`, `Clone`, or `PartialEq` bounds and defines no model trait. It creates no context, coroutine, channel, subscription, executor, or async task. An application may explicitly provide the copyable handle through Dioxus context, but reusable components do not depend on that choice.

Reentrant dispatch from inside an update function is unsupported. Effects and follow-up messages run only after `dispatch` releases its model read and returns. Async work remains application-owned.

## Command-palette behavior inventory and policy decision

Before migration, production and replay behaved differently:

| Behavior | Former Dioxus component | Former replay target | Shared production policy |
| --- | --- | --- | --- |
| Filtering | Ratcore fuzzy score over labels | ASCII substring over ID or label | Ratcore fuzzy score over label and typed action ID; label matches retain highlight positions |
| Movement | Wrap at both edges | Reject edge movement during replay validation | Explicit `Wrap`, `Clamp`, or `Reject` model input; both current adapters select `Wrap` |
| Open/reset | `open=true` effect cleared query and row index | Constructed open-like state; no open message | Explicit initial `open`; `Open` clears query, selection, and cancellation and activates the first result |
| Active row | Renderer-owned vector index; query reset to zero | Replay-owned index clamped after text | Stable `ActionId`; query resets to the first result; candidate replacement preserves a still-visible ID or repairs to the first result |
| Cancellation | Immediate `on_close`; no behavior model | Set replay-only `cancelled` | Reducer sets closed/cancelled and emits `Close`; Dioxus invokes `on_close` after dispatch |
| Disabled actions | No item enablement metadata | Disabled records and replay validation | Disabled rows remain navigable; activation is rejected with typed reason and preserved state |
| Selection/close | `on_select(String)` only | Set replay-only selected action | Reducer sets selected ID and closed state and emits `Select`; Dioxus invokes `on_select` but does not also invoke `on_close` |
| Empty results | Arrow/Enter no-op | Index clamped; Enter no-op | Movement and activation reject with `NoMatchingAction`; state is preserved |
| Candidate changes | Props rescored against local signals | Static candidate vector | Typed replacement; preserve/repair active ID; reject an invalid replacement atomically |
| Invalid IDs | Primitive strings were accepted | Primitive strings were accepted | Empty and duplicate `ActionId` values fail closed with stable diagnostics |

Intentional visible changes are ID-search support, disabled row metadata, typed callback identity, explicit closed model state after selection, and diagnostics for empty-result commands. `PaletteItem::new` and its existing shortcut/icon/group builders remain; string IDs still enter through the constructor. `on_select` now receives canonical `ActionId` rather than `String`; consumers needing text call `as_str()` or `into_inner()`.

The baseline fixture `command-palette.selection.baseline` still produces state BLAKE3 `7ad050cc3224d537b6628fcddea3b5c622d4d53e479cea1868a2679cd2cbe61a`; no accepted fixture bytes changed. Policy differences outside that baseline are covered by reducer and negative replay tests instead of silently rewriting a hash.

## Ownership and convergence

- Ratcore owns `CommandPaletteModel`, candidate validation, typed messages, movement policy, fuzzy matching, active repair, outputs, and diagnostics.
- `met-hooks` owns only signal storage and synchronous accepted/preserved dispatch.
- `met-command-palette` owns controlled props, RSX, DOM key and pointer conversion, focus, icon/shortcut rendering, and callback execution. Its production update edge enters `reduce_command_palette_through_prompt`, which returns the accepted command-model transition; Ratcore's tests keep the shared prompt reducer in parity with it where they overlap; see `docs/prompt-completion-sessions.md`.
- `CommandPaletteReplayTarget` owns replay focus/bounds checks and snapshot formatting, but delegates query, movement, activation, disabled handling, cancellation, and repair to `reduce_command_palette`.

Direct-model/replay parity tests run equivalent query and activation messages and compare query, active `ActionId`, and selected `ActionId`. Dioxus adapter tests prove key conversion and accepted/preserved mapping; hook `VirtualDom` tests prove synchronous commit/rerender and no write on rejection.

## Promotion boundary

This remains an action-specific command-palette binding, not a universal state framework or shared executor. Shared query/candidate/history/acceptance behavior is bounded by the later prompt-session contract; action identity, contextual eligibility, callbacks and effects remain outside that generic core. Tree, table, searchable-select, date-picker, tooltip, popover, workspace-shell, and unrelated application state remain unmigrated. Any wider adoption, public compatibility promise, automatic context, async runtime ownership, or subscription design requires a follow-up Cairn with a behaviorally valuable reducer seam and focused evidence.

## Verification

Run from the repository development shell:

```text
cargo test -p ratcore
cargo test -p met-hooks
cargo test -p met-command-palette
cargo check -p met-showcase --all-targets
./meteorite/check-command-model-boundaries.sh
```

The boundary script checks workspace metadata rather than transitive source text: Ratcore has no Dioxus/Meteorite dependency, neither Ratcore nor Meteorite declares `dioxus-tea`, and the binding does not directly add `futures-util` or channel/coroutine ownership.

Closeout results on 2026-08-01:

- `cargo test -p ratcore`: 279 unit tests and 13 doctests passed. The command-palette baseline retained BLAKE3 `7ad050cc3224d537b6628fcddea3b5c622d4d53e479cea1868a2679cd2cbe61a`.
- `cargo test -p met-hooks`: 11 tests passed, including one-shot initialization, update-call count, sequential synchronous commits, rejected-state non-invalidation, explicit unsupported reentrancy, no convenience model bounds, and optional explicit context.
- `cargo test -p met-command-palette`: 6 tests passed, including key/pointer mapping, action projection, callback routing, disabled/stale behavior, cancellation, candidate changes, query, and selection.
- `cargo check --workspace --all-targets` and focused `met-showcase` checks passed with only unrelated existing warnings.
- Focused formatting, strict no-dependency Clippy for `met-hooks` and `met-command-palette`, capped workspace Clippy inspection for the new Ratcore files, and `check-command-model-boundaries.sh` passed. Workspace-wide strict Ratcore Clippy remains blocked by broad pre-existing denied lints outside this pilot.
- Cairn validation remains infrastructure-blocked because `cairn-policy/generated/cairn-policy.json` is absent; the change content, requirement references, and task closure were reviewed without weakening that gate.
