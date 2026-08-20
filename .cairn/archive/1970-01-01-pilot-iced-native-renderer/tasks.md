## Phase 1: Dependency and target gate

- [x] [serial] r[iced_native_renderer.dependency_audit] Select and record the Iced version/revision, license, Rust/MSRV compatibility, backend/features, default-feature decision, dependency tree, duplicate graphics/window crates, Linux runtime assumptions, and update owner before adding the dependency.
- [x] [parallel] r[iced_native_renderer.dependency_audit.scenario] Capture negative metadata evidence for unjustified default features, unsupported toolchain/backend combinations, and accidental Iced reachability from Ratcore or existing renderer defaults.
- [x] [serial] r[iced_native_renderer.pilot_shell] Register experimental `iced` and `iced-native` identities in the policy and add `iced/crates/iced-showcase` as a library-plus-binary package with a dedicated validation profile.
- [x] [parallel] r[iced_native_renderer.pilot_shell.scenario] Prove the package builds as an opt-in native target, reports its selected backend/version, and does not alter existing `rat-showcase`, Ratzilla, or Meteorite launch behavior.

## Phase 2: Pure adapter and visual projection

- [x] [serial] r[iced_native_renderer.runtime_boundary] Define Iced-owned messages and update/view/task ownership that delegates authoritative transitions to Ratcore and executes returned effects only after pure update completes.
- [x] [parallel] r[iced_native_renderer.runtime_boundary.scenario] Test equivalent messages for accepted, rejected, and no-op transitions without exposing Iced `Element`, `Task`, `Subscription`, event, window, or renderer types to Ratcore.
- [x] [serial] r[iced_native_renderer.theme_projection] Implement checked Ratcore-theme-to-Iced style projection for the semantic roles and states required by the pilot.
- [x] [parallel] r[theme_tokens.iced_projection] Wire the checked projection into the shared token source, freshness metadata, and `theme.tokens` preview without generating Iced values in Ratcore.
- [x] [parallel] r[iced_native_renderer.theme_projection.scenario] Test light/dark roles, variants, focus, disabled, warning/danger/success, malformed colors, missing roles, unsupported values, and stale source metadata.
- [x] [serial] r[iced_native_renderer.fixture_slice] Render `theme.tokens`, `chrome.shell`, and workspace-shell positive/negative projections through Iced-owned widgets using shared fixture/model data.
- [x] [parallel] r[iced_native_renderer.fixture_slice.scenario] Test shared identity, action, focus, status, effect, diagnostic, caller-slot, and narrow-layout semantics across the bounded slice.
- [x] [parallel] r[showcase_fixtures.iced_pilot.scenario] Verify stable IDs, labels, states, action identity, disabled state, diagnostics, narrow layout, and explicit unsupported reasons for non-pilot fixtures.

## Phase 3: Input and replay convergence

- [x] [serial] r[iced_native_renderer.input_adapters] Normalize the pilot's Iced keyboard, text, pointer, wheel, drag/capture, modifier, resize, focus, and close events into existing Ratcore inputs at the package boundary.
- [x] [parallel] r[pointer_input_routing.iced_adapter] Route normalized Iced pointer classes through shared hit maps while preserving native event, capture, bubbling, window, and redraw ownership in the shell.
- [x] [parallel] r[iced_native_renderer.input_adapters.scenario] Test supported event mapping plus NaN/infinite/negative/overflow coordinates, invalid scale, unsupported buttons/phases/modifiers, stale capture, disabled targets, and impossible geometry with preserved accepted state.
- [x] [serial] r[iced_native_renderer.replay_evidence] Add an Iced workspace-shell replay adapter and deterministic semantic projection artifact for existing positive and negative scripts without reimplementing reducer behavior.
- [x] [parallel] r[interaction_replay.iced_renderer_artifacts] Register fixture, adapter, path, deterministic content, and BLAKE3 metadata for the Iced semantic replay artifacts.
- [x] [parallel] r[interaction_replay.iced_renderer_artifacts.scenario] Compare Iced authoritative state, focus, task rollup, effects, diagnostics, and BLAKE3 evidence with renderer-neutral accepted outcomes; reject stale or mislabeled artifacts.

## Phase 4: Native proof and truthful parity

- [x] [serial] r[iced_native_renderer.native_smoke] Add deterministic smoke mode that opens one native Iced window, reaches initial render, processes one bounded interaction, emits a version/backend/target/fixture receipt, and exits under a bounded timeout.
- [x] [parallel] r[iced_native_renderer.native_smoke.scenario] Test successful receipt validation and fail-closed missing-display, graphics-adapter, font, timeout, unsupported-platform, and render/init failure reporting without counting compile evidence as render evidence.
- [x] [serial] r[renderer_parity_matrix.iced_pilot_rows] Publish Iced pilot rows and a target/platform/evidence matrix using the experimental scope, with unsupported or untested capabilities and next actions visible.
- [x] [parallel] r[snapshot_docs.iced_pilot_evidence] Register compile, replay, semantic projection, and native-smoke evidence roles separately; add visual snapshot status only if an approved Iced render-capture path produces the bytes.
- [x] [parallel] r[showcase_fixtures.iced_pilot] Add Iced support metadata only for evidenced pilot fixtures and keep every selected unsupported or missing state visible with a reason.

## Phase 5: Decision and verification

- [x] [serial] r[iced_native_renderer.promotion_gate] Measure reuse, adapter duplication, dependency/compile cost, native smoke reliability, platform limits, accessibility gaps, and maintenance ownership and record promote, defer, or remove with revisit criteria.
- [x] [parallel] r[iced_native_renderer.promotion_gate.scenario] Verify promotion opens a separate maintained-stack Cairn, defer retains explicit experimental blockers, and remove deletes the dependency/target without deleting decision evidence.
- [x] [parallel] r[iced_native_renderer.boundary] Add static and metadata checks proving Iced, windowing, graphics, and executor dependencies terminate in `iced-showcase` and do not enter Ratcore, Subwayrat, Meteorite, or reusable default features.
- [x] [parallel] r[iced_native_renderer.boundary.scenario] Run pure Ratcore and existing renderer checks with the Iced package excluded and inspect inverse dependency trees for accidental framework leakage.
- [x] [serial] r[iced_native_renderer.verification] Update Iced, fixture, theme, pointer, replay, snapshot, parity, validation, and README evidence; run focused format/tests, native build/smoke, existing renderer regressions, metadata, hygiene/quality, dependency searches, and Cairn validation/gates; record blockers without weakening evidence roles or global parity requirements.