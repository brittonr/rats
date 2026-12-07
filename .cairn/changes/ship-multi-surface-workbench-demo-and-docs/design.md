## Context

- `docs/elm-refactor-ledger.md`: one authoritative model per app; `update` pure as `update(&mut Model, msg) -> Transition`; `view` reads `&Model`; effects are values; external facts enter as messages; no second copy of a value; no universal `App`/`Runtime` trait.
- `rat-showcase` already has `subscriptions(&App) -> Vec<Subscription>` diffed by `WorkRegistry`; `rat-ratzilla` has a pure `update(&WebShowcaseModel, &WebShowcaseState, Message) -> Transition`; `met-showcase` uses one `use_signal(AppModel)` + `dispatch(AppMessage)`; Iced is TEA natively.
- The `meteorite-ratzilla-embedding` capability already defines a host mount contract, shared catalog selection, a Ratzilla input boundary, lifecycle failure handling, and idempotent cleanup.
- `developer-onboarding` requires one maintained Linux terminal first path, a starter using public APIs, direct PTY evidence for it, and at most five copyable commands before the first starter run.

## Decisions

### 1. The model crate is renderer-free and plain

**Choice:** `rats-workbench` depends only on Ratcore and exports `AppModel`, `AppMessage`, `Effect`, `Transition`, `update`, `subscriptions`, and projection functions. Shells call these directly. No trait is defined for shells to implement.

**Rationale:** Demonstrates the accepted transition convention without inventing the universal runtime trait the project rejects.

### 2. Shells are thin and named by stack

**Choice:** `rat-workbench` (Crossterm TUI binary and Ratzilla `wasm32` entry), `iced-workbench` (desktop binary and library for `mobile/iced-workbench-mobile`), and `met-workbench` (Dioxus DOM and the portal). Each shell normalizes physical input to logical strokes, resolves bindings through the canonical catalog, dispatches `AppMessage`, executes effects, and renders projections.

**Rationale:** Matches existing package-naming globs and the established split between reusable adapters and application shells.

### 3. Same behavior is proven by model receipts, not pixels

**Choice:** One `rats-sim` fixture of logical inputs, effect outcomes, and resize facts runs against each shell's dispatch path and produces a canonical `AppModel` receipt; all surfaces must match byte for byte. Each surface separately produces its own runtime smoke on its exact target. Pixel comparison across renderers is not attempted.

**Rationale:** Model equality is the claim; renderer output legitimately differs. Role separation keeps model receipts from standing in for runtime evidence.

### 4. The portal has exactly one model

**Choice:** The portal host owns the only `AppModel`. The DOM pane renders projections; the embedded Ratzilla pane receives projections through the embedding mount and returns typed intents. Neither pane stores model state beyond genuinely local UI state.

**Rationale:** Ledger invariant 6 forbids a second copy kept in sync; two live copies would also make time travel ambiguous.

### 5. Time travel replays; it never mutates history

**Choice:** The portal records an append-only log of accepted and rejected `AppMessage`s, including effect outcomes as messages. Scrubbing to step N rebuilds the model by replaying steps `1..=N` from the initial model with pure `update`; no effect is executed during replay. While scrubbed, new input is rejected with a typed diagnostic unless the user chooses "return to live" or "branch here" (truncate the log at N). Export writes the log as a `rats-sim` fixture; import replays one.

**Rationale:** Pure replay is the only time-travel semantics that cannot diverge from live behavior, and it reuses `rats-sim`'s fixture format.

### 6. README is product-first within the onboarding contract

**Choice:** The README opens with what Rats is and the four-layer architecture, then a quickstart of at most five commands whose first run is the maintained `rat-starter`, followed by the Workbench on each surface with its exact evidence status. `cargo xtask check readme-quickstart` extracts and executes the commands.

**Rationale:** Satisfies the accepted `developer-onboarding` requirements without modifying them, while leading with the product.

### 7. Publication readiness is gated, publication is owner-decided

**Choice:** `ratcore 0.1` readiness means `cargo package -p ratcore` lists only intended files, `cargo publish --dry-run -p ratcore` passes, `rust-version`, `readme`, `documentation`, `keywords`, and `categories` are set, `ratcore/CHANGELOG.md` and a semver policy exist, a public-API inventory is checked in as the semver baseline, governance modules are absent, and `cargo xtask matrix check --require-fresh pure-core` passes for every target the crate declares. The inventory moves to `published` only after the owner records the decision and runs `cargo publish`.

**Rationale:** Publishing is irreversible on crates.io; readiness must be complete and evidence-backed before an owner makes that call.

## Authority Boundaries

- `rats-workbench` owns Workbench state and rules; shells own physical input, effects execution, rendering, and platform lifecycle; the portal host owns the single live model and the message log.
- Ratcore owns family behavior; the Workbench consumes it and adds no shared abstraction.
- The owner alone decides publication.

## Non-Claims

- No Windows, macOS, or iOS claim; no native accessibility claim; no pixel parity across renderers.
- The Workbench is a demonstration application, not a maintained product API.
- Readiness is not publication.

## Failure and Rollback

- A surface that cannot reproduce the model receipt is shown as `partial` in the README and parity docs with the gap; the other surfaces still ship.
- If the portal's embedded Ratzilla mount fails, the portal renders the DOM pane alone with the embedding lifecycle diagnostic, per the existing failure boundary.
- If `--require-fresh pure-core` fails for a target, that target is removed from ratcore's declared targets or the release waits; it is never declared without fresh evidence.
