## Context

Subwayrat and Meteorite already consume pure Ratcore contracts, but they share some assumptions: both existing maintained evidence pipelines ultimately project into terminal cells or DOM-oriented artifacts. Iced introduces a native application architecture with framework-owned messages, tasks, subscriptions, windows, layout, theme/style values, and graphics backend state. That difference is useful only if the adapter remains thin and exercises shared semantics rather than reimplementing them.

The pilot follows `generalize-renderer-target-policy`: `iced` is an experimental renderer family, `iced-native` is its concrete target, and pilot evidence is required only by an Iced-specific scope. Existing global Subwayrat/Meteorite completion remains unchanged until an explicit promotion change expands maintained scopes.

## Decisions

### 1. Audit before pinning the framework

**Choice:** Before editing workspace dependencies, record the selected Iced package version/revision, release date, license, Rust/MSRV compatibility, native backend and feature set, default-feature decision, resolved dependency tree, duplicate graphics/window dependencies, supported Linux display/backend assumptions, and update owner. Pin one compatible release in the lockfile and enable only justified features.

**Rationale:** Iced's API and backend features evolve, and its transitive graph is materially larger than Ratcore. Dependency cost and reproducibility are part of the pilot result.

### 2. Keep the first implementation private and app-owned

**Choice:** Add `iced/crates/iced-showcase` as a library-plus-binary package. Pure adapter/projection modules live in the package library for ordinary tests; the binary owns the Iced application and native window. No umbrella crate, reusable component suite, or public cross-framework facade is created in this pilot.

**Rationale:** One consumer is not enough evidence for a stable adapter API. A library target still allows tests without opening a window.

### 3. Reuse transition semantics, not an executor

**Choice:** Iced event handlers produce an Iced-owned message enum. Update logic converts relevant messages into existing Ratcore commands/events, applies pure reducers, and translates declarative outputs into Iced-owned tasks or local actions after the reducer returns. Iced subscriptions, task execution, timers, window close, and redraw scheduling remain in the Iced shell.

The typed application-runtime Cairn remains a semantic reference only. The pilot does not depend on the Subwayrat runtime implementation and does not move Iced runtime types into a common trait.

**Rationale:** Cross-renderer value comes from equivalent accepted state, effects, diagnostics, and invalidation intent, not identical executors.

### 4. Use a bounded representative surface slice

**Choice:** The pilot renders:

- `theme.tokens` to test semantic colors, emphasis, variants, focus, disabled, warning, danger, and success styling;
- `chrome.shell` to test action identity, title/status/menu projections, disabled state, narrow layout, and caller-owned content slots;
- `workspace-shell.positive` and `workspace-shell.negative` replay results to test tabs, panes, focus, task status, diagnostics, and declarative effects.

No additional fixture is marked supported unless it has equivalent adapter and evidence coverage. Unsupported catalog entries remain visible with reasons.

**Rationale:** This slice covers visual semantics, structural desktop UI, high-level state transition, and failure behavior without starting a full widget port.

### 5. Keep theme translation local

**Choice:** Ratcore continues to expose renderer-neutral semantic theme tokens. The Iced package maps those roles into Iced color, border, spacing, text, container, button, and state-style values. Conversion rejects malformed colors, missing required roles, unsupported values, and stale source metadata before constructing framework styles.

**Rationale:** Iced's theme/style API is renderer-owned. Shared token identity and semantics are reusable; framework style objects are not.

### 6. Normalize input with checked geometry

**Choice:** The Iced adapter covers the event classes needed by the pilot: key press/release as available, text input where used, primary/secondary buttons, movement/hover, wheel, drag/capture phases used by the shell, modifiers, resize, focus, and close request. Floating-point physical/logical coordinates and scale factors are converted through an explicit policy to Ratcore coordinate space.

NaN/infinite values, negative or overflowing coordinates, zero/invalid scale, unsupported buttons/phases/modifiers, stale targets, and impossible geometry return deterministic adapter or shared-router diagnostics and preserve accepted state. Native event objects are never stored in Ratcore.

**Rationale:** Coordinate conversion is a real cross-renderer boundary and must not be hidden behind unchecked casts.

### 7. Prove reducer convergence through replay

**Choice:** Existing workspace-shell positive and negative logical scripts run against the same authoritative Ratcore model/reducer through an Iced replay adapter. Evidence compares accepted state, focus, effects, task rollups, diagnostics, and state hash. An Iced semantic projection artifact may be generated, but it is labeled separately from a live visual snapshot.

**Rationale:** Replay proves shared behavior without depending on graphics determinism. It must not substitute for native renderer smoke.

### 8. Require a bounded native render receipt

**Choice:** The pilot binary supports a deterministic smoke mode that selects fixed fixtures, opens one native window, completes initial layout/render, injects or handles one bounded interaction through the application message path, emits a receipt naming target triple, Iced version/backend, fixture IDs, transition result, and exit reason, then closes successfully. The harness uses a bounded timeout and reports missing display, graphics adapter, font, or backend support explicitly.

A compile check alone cannot mark native rendering complete. If the repository's validation environment cannot provide a real display/backend path, the pilot remains blocked from promotion until equivalent native evidence is obtained and checked in.

**Rationale:** Semantic artifacts plus compilation can pass while the actual window/backend path fails.

### 9. Keep evidence claims typed and truthful

**Choice:** Register separate evidence roles for compile, pure replay, semantic projection, and native render smoke. Pixel or renderer snapshots are marked complete only if bytes come from an approved Iced render capture path. Pilot docs name unsupported accessibility, platform, backend, and event gaps rather than inheriting claims from Dioxus or Ratatui.

**Rationale:** Different evidence proves different layers. The registry must prevent one role from satisfying another.

### 10. End with an explicit promotion decision

**Choice:** Closeout records one outcome:

- **promote**: keep the experimental package and open a follow-up Cairn for maintained scopes, public API/naming, platform matrix, accessibility, visual baselines, and broader fixtures;
- **defer**: keep the package opt-in/experimental with named blockers and revisit triggers;
- **remove**: remove the workspace dependency and runnable target while preserving the decision/evidence document.

No outcome silently converts the pilot into a maintained third component stack.

**Rationale:** The pilot exists to measure reuse and cost, not predetermine adoption.

## Validation strategy

- Audit `cargo tree -e features` and dependency ownership before and after adding Iced.
- Unit-test theme conversion and Iced-message-to-Ratcore input conversion without opening a window.
- Test accepted and rejected input, coordinate boundaries, unsupported event classes, stale targets, and impossible geometry.
- Replay workspace-shell positive and negative scripts and compare authoritative state/effects/diagnostics with accepted hashes.
- Compile the library, tests, and native binary through a dedicated workspace profile.
- Execute bounded native smoke and validate its receipt; record environment blockers without recasting build evidence as render evidence.
- Search dependency direction to prove Iced is absent from Ratcore, Subwayrat, Meteorite, and reusable defaults.
- Run focused formatting, package tests, existing renderer regression slices, hygiene/quality, and Cairn gates.

## Risks / Trade-offs

- Native graphics/window initialization may be unavailable in headless CI. That is a promotion blocker unless a truthful virtual/native harness is established.
- Iced compile time and dependency size may outweigh reuse. The promotion gate treats that as a legitimate defer/remove outcome.
- Framework layout and accessibility semantics differ from terminal and DOM. Parity remains semantic and capability-specific, not pixel-identical.
- A local adapter can drift into a parallel domain model. Replay and dependency-boundary tests must keep Ratcore authoritative.
- Iced API churn may make a public component suite expensive. The pilot intentionally makes no stability promise.