## Context

- `mobile/folio/app/Cargo.toml` declares `[workspace]` (standalone), `rust-version = "1.96"`, `iced` at `ibaryshnikov/iced` rev `1296490` with features `advanced`, `fira-sans`, `image`, `tiny-skia`, `thread-pool`, `wayland`, `x11`, and Android-only `iced_winit`, `winit`, `android-activity`, `jni`, `wgpu`.
- `AGENTS.md` and `docs/downstream-application-authority.md`: downstream applications are consumers; Ratcore and reusable defaults must not import downstream types; a one-way adapter carries a fresh snapshot in and typed intents out.
- `ratcore::focus` exposes `ModalFrame` for nested modal focus; `ratcore::theme_tokens` validates contrast (`ratcore/src/palette/adaptive/`); `WorkRegistry` is defined in `subwayrat/crates/rat-showcase/src/application/operation.rs`.
- No Rats package mentions posture or hinge.
- `meteorite/crates/meteorite` already re-exports all reusable `met-*` crates with a `web` feature.

## Decisions

### 1. Folio consumes Rats by path; Folio stays its own workspace

**Choice:** `folio-reader` adds `ratcore` and `iced-widgets` as path dependencies and keeps `[workspace]` and its own `Cargo.lock`. The Iced pin in Folio must equal the root workspace pin, checked by the Iced boundary rail.

**Rationale:** Folio has Android-only dependencies (`wgpu`, `android-activity`) and an MSRV the root workspace does not share; joining the root workspace would drag them into every root build.

### 2. Extract only what a second consumer can prove

**Choice:** A primitive enters Ratcore only with an Iced adapter in `iced-widgets` and an `iced-showcase` fixture that uses it without Folio. Folio-specific rules (EPUB positions, chapter-ends-on-left spreads, running heads) stay in Folio.

**Rationale:** The headless contract checklist (`docs/headless-component-contracts.md`) requires cross-adapter evidence; a primitive with one consumer is just Folio code in the wrong crate.

### 3. Posture layout takes facts, not platform objects

**Choice:** The posture primitive accepts window size, an optional fold rectangle, fold orientation, and posture (`flat`, `half-opened`) as validated values and returns a layout projection: pane count, pane rectangles, hinge gap, and a tabletop split. It never reads a platform API. Folio's `FoldTracker.java` stays the fact source.

**Rationale:** Facts-in/projection-out is the Ratcore boundary; it also lets `rats-sim` drive posture changes as lifecycle facts.

### 4. Back stack is a projection over modal frames

**Choice:** The back stack orders open surfaces (sheet, drawer, modal, reader overlay) as `ModalFrame` entries and answers "what does Back close" as a typed intent. Closing is caller-committed. No second modal-state copy exists.

**Rationale:** Reuses the accepted nested-modal-focus model instead of adding a parallel stack.

### 5. Task slots are promoted, not reinvented

**Choice:** The generation-guarded slot contract (issue → generation, completion accepted only for the current generation, supersede and cancel as typed outcomes) moves from `rat-showcase`'s `WorkRegistry` into Ratcore; `rat-showcase` and Folio both consume it. Execution stays in each shell.

**Rationale:** One convention for stale-completion rejection; `rats-sim` invariants then apply to both consumers.

### 6. Reading themes are theme tokens

**Choice:** Paper, Sepia, Night, and Black become token sets validated by `ratcore::theme_tokens` contrast rules at each of Folio's text-contrast levels. A failing combination fails a Folio test rather than shipping.

**Rationale:** Uses the existing contrast validator; adds evidence where Folio currently has none.

### 7. Facades re-export; they never define

**Choice:** `subwayrat`, `meteorite`, `rats-iced`, `rats-sim`, and `ratcore` facades contain only `pub use` of `public-library` packages of their stack and feature flags. They contain no types, functions, or traits, never re-export `evidence-fixture`, `application`, `rats-verify`, or `rats-xtask` packages, and carry the inventory role `facade`.

**Rationale:** A facade that defines items becomes a second home for API and a hidden abstraction layer.

### 8. Graduation is evidence-gated and monotone

**Choice:** Maturity moves `experimental → preview → maintained`; publication moves `not-approved → approved → published`. Promotion to `maintained` needs a named owner, documented public API, package-scoped rails, supported host-portability cells for each declared target, and at least two consumers one of which is outside its own showcase. `approved` additionally needs an owner decision, semver policy, MSRV, license and notice audit, and `cargo package` success. A facade's maturity and publication may not exceed the minimum of its members.

**Rationale:** Makes `preview / not-approved` an exit-able state with checkable criteria rather than a permanent label.

## Authority Boundaries

- Folio owns books, positions, audio, sync sources, persistence, Android lifecycle, and all decisions about its own content. Shared primitives receive values and return projections and intents; Folio commits.
- Ratcore and `iced-widgets` must not depend on `folio-engine` or name any Folio type.
- Facades own nothing but their re-export lists.

## Non-Claims

- No publication, no `maintained` promotion of any package in this change unless its criteria are met with fresh evidence.
- No claim that Folio is complete or ready to replace the GPUI Folio; `mobile/folio-cutover` rules stay.
- No posture support claim for devices other than the Pixel 9 Pro Fold path already used.

## Failure and Rollback

- Each primitive cutover in Folio is a separate commit; if Folio host tests or a device posture check regress, that commit is reverted and the primitive stays unshipped in Folio.
- If a primitive cannot get a second consumer, it stays in Folio and is dropped from this change rather than landing in Ratcore.
- If the facade rule cannot hold for an existing `meteorite` umbrella feature, the feature is moved to its owning `met-*` crate.
