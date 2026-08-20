## Why

The shared tabs pilot proves deterministic model, reducer, projection, semantic,
and thin-adapter agreement, but `docs/headless-component-contracts.md` still
classifies both maintained adapter focus capabilities as partial because the
checked receipts never mount the components or exercise renderer focus. A
shared semantic hash cannot prove that a Dioxus element becomes the browser's
focused element or that a concrete terminal event reaches the Subwayrat adapter
and produces the expected focused presentation.

Freya's pinned headless testing runner demonstrates a useful testing pattern:
mount production components, deliver renderer events, settle the real runtime,
query bounded state/layout/semantics, and optionally render evidence. Rats
should independently adapt that pattern to its existing fixture and evidence
architecture without adopting Freya's runtime, Skia tree, arbitrary node
inspection, ambient polling, or framework state.

## What Changes

- Record a pinned Freya source-adoption audit and the exact pre-change Rats tabs
  behavior, adapter, focus, target, and evidence baseline.
- Define a finite tabs-only mounted scenario manifest derived from existing
  `TabsState`, `TabsMessage`, `TabsProjection`, semantic IDs, and adapter
  vocabularies rather than introducing another reducer or generic test-driver
  API.
- Add a focused Meteorite Dioxus/browser fixture that mounts the production tabs
  adapter/component path, receives browser key and pointer events, and observes
  actual DOM focus plus accepted shared state through stable fixture
  correlation.
- Add a focused Subwayrat terminal fixture that mounts the production projected
  tab bar, routes concrete Crossterm events through the production adapter and
  application update path, renders through Ratatui, and obtains direct PTY
  runtime evidence on the exact admitted native target.
- Cover manual and automatic activation, horizontal and vertical navigation,
  Home/End, disabled/hidden skipping, pointer focus-before-selection,
  caller-controlled commit, focus entry/loss, stale or unsupported input,
  remount, and cleanup.
- Publish bounded normalized receipts that keep shared semantic, mounted browser
  focus, native terminal runtime, accessibility-tree, and visual evidence roles
  distinct. Infrastructure failure, stale artifacts, or a test backend cannot
  silently satisfy a direct runtime cell.
- Fix only adapter or focused component wiring exposed by these scenarios;
  shared selected/focused authority, renderer-owned geometry/lifecycle, and
  caller-owned content remain unchanged.

## Out of Scope

- A universal component harness, public driver trait, component inspector,
  reflection/property bag, arbitrary tree query API, renderer plugin system, or
  generated component IR.
- A Freya, Skia, Torin, Ragnarok, AccessKit, or Freya-testing dependency, or a
  new native renderer family.
- Pixel parity, screenshot approval, hardware keyboard/mouse proof, screen-reader
  usability, assistive action delivery, terminal-native accessibility, or
  Windows/macOS/Wayland support claims.
- Reworking unrelated components, global focus architecture, application
  authorization, effect execution, persistence, or downstream state.
- Treating a Ratatui `TestBackend`, pure replay, DOM attribute record, semantic
  hash, or synthetic event dispatch alone as direct mounted focus evidence.

## Impact

- **Files**: tabs evidence/scenario data, focused Meteorite and Subwayrat fixture
  binaries or packages, tooling-only browser/PTY runners, generated bounded
  receipts, a focused workspace profile, renderer/headless documentation, and
  boundary checks.
- **Dependencies**: Freya never enters Cargo metadata. Browser and PTY tooling
  remain evidence-only; Ratcore and reusable/default component dependency
  graphs do not acquire browser automation, Crossterm lifecycle, Skia, async
  runtime, or inspection dependencies.
- **Compatibility**: existing tabs state, reducer, projections, adapter receipts,
  public components, and maintained renderer scopes remain compatible. A wiring
  fix must preserve existing semantic receipt hashes unless a separately
  documented accepted semantic change is required.
- **Privacy**: receipts contain only repository-owned fixture IDs, closed status
  and diagnostic values, generations, hashes, and exact target/tool identities;
  raw DOM, terminal bytes, browser objects, paths, environment, and user text are
  excluded.
- **Testing**: source and baseline audit, scenario validation, production-path
  unit tests, mounted browser event/focus tests, direct PTY terminal tests,
  malformed/stale/cleanup negatives, repeated receipt comparison, dependency
  boundaries, focused package checks, host/evidence classification, and Cairn
  gates.
