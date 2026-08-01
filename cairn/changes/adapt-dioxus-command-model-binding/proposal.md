## Why

Rats already has renderer-neutral commands, reducers, typed effects, deterministic diagnostics, and interaction replay in Ratcore, but some Meteorite components still keep behavioral state in several Dioxus signals and implement transitions directly inside event closures. The clearest gap is the command palette: `met-command-palette` owns query and active-row signals plus keyboard behavior, while `CommandPaletteReplayTarget` maintains a separate model with different filtering, movement, disabled-action, cancellation, and initialization semantics. Replay can therefore pass without proving the behavior mounted by Dioxus.

`dioxus-tea` demonstrates a useful small binding shape: a read-only signal handle, typed message dispatch, optional context sharing, and ordinary Rust tests for model updates. Direct adoption is not appropriate. The crate couples its model trait to a Dioxus-dependent package, requires `Default + Clone + PartialEq`, defers synchronous updates through an unbounded coroutine, and does not return Elm-style commands, effects, subscriptions, or diagnostics. Rats already has richer pure reducer outcomes and explicit renderer boundaries.

## What Changes

- Record the reviewed `dioxus_tea` revision, version, license metadata, useful binding ideas, rejected coupling, and no-direct-dependency decision.
- Add a minimal Rats-owned Dioxus command-model binding in `met-hooks` with explicit initialization, read-only model access, synchronous typed dispatch, and typed reducer outcomes.
- Keep authoritative models, messages, validation, effects, and diagnostics outside Dioxus; the binding stores a signal and adapts pure transitions but does not execute domain effects or expose arbitrary signal writes.
- Promote command-palette interaction behavior from replay-only modeling into a production Ratcore reducer driven by stable action identity and the existing fuzzy/action projections.
- Make both `met-command-palette` and `CommandPaletteReplayTarget` adapt the same production reducer, with explicit policy for movement, disabled actions, cancellation, open/reset, stale candidates, and result-set changes.
- Preserve the command palette's controlled `open`, `on_select`, and `on_close` component boundary and record any intentional behavior change rather than silently choosing between the current renderer and replay implementations.
- Add pure reducer, binding, component-adapter, replay-convergence, dependency-direction, and focused package evidence before considering the binding for more widgets.

## Out of Scope

- Adding `dioxus-tea`, Iced, Redux, or another application-state framework as a dependency.
- Replacing Dioxus signals, stores, contexts, component lifecycle, or executor facilities.
- Introducing a universal Ratcore runtime trait or forcing all domain reducers into one output type.
- Routing a synchronous pure reducer through an unbounded coroutine or executing filesystem, network, clock, process, browser, or async work inside the binding.
- Rewriting workspace-shell or leader-key shared cores, which already have renderer-neutral state-machine boundaries.
- Migrating tree, table, searchable-select, date-picker, tooltip, or popover state in this first pilot.
- Making application-global context mandatory for reusable components.

## Impact

- **Files**: `meteorite/crates/met-hooks`, `meteorite/crates/met-command-palette`, a focused command-palette module in `ratcore`, `ratcore::interaction_replay` command-palette adapters/fixtures, `docs/interaction-replay-fixtures.md`, and a new Dioxus binding evidence document.
- **Dependencies**: no `dioxus-tea` or new async/channel dependency; Ratcore remains free of Dioxus and Meteorite dependencies.
- **Coordination**: this change follows `adopt-semantic-ratcore-identifiers` so the command-palette reducer consumes the canonical `ActionId` instead of making another primitive action identity durable.
- **Testing**: pure model transitions, explicit initialization, accepted/preserved state, synchronous ordering, disabled/stale selection, empty and changing results, open/reset/cancel behavior, production/replay parity, existing component API compatibility, focused `ratcore`, `met-hooks`, `met-command-palette`, `met-showcase`, dependency-direction, quality, and Cairn checks.
- **Source reviewed**: `mibes404/dioxus_tea` version `0.1.10`, revision `627f0b96f8a168f443c73f19bc0e92b8f8cb2bda`; workspace metadata declares `MIT OR Apache-2.0` while the repository `LICENSE` contains MIT text. The reviewed package tests and strict Clippy check passed; no source copying is planned.
