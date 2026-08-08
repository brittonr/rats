## Phase 1: Controlled interaction rails

- [x] [serial] r[arlan_vault_interaction_ports.model] Define stable component IDs, validated effect-specific parameters/geometry, bounded state, controlled snapshot/reducer contracts, typed intents, explicit animation inputs, and deterministic diagnostics.
- [x] [parallel] r[arlan_vault_interaction_ports.model.scenario] Test malformed/oversized geometry, stale snapshots, invalid transitions, grapheme boundaries, pointer-capture loss, denied capabilities, and previous-state preservation.
- [x] [serial] r[arlan_vault_interaction_ports.adapters] Add Subwayrat and Meteorite adapters through existing logical input, focus, pointer, theme, and animation contracts with renderer-owned layout/paint/lifecycle.

## Phase 2: Geometry and editor components

- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `liquid-ui` with bounded card snapshots, typed drag intents, deterministic join topology/softness, and renderer-owned SDF/cell presentation.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `squircle` with validated superellipse parameters, deterministic outline sampling, and truthful cell/SVG divergence.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `vector-editor` with bounded typed control points, selection/drag/keyboard-step intents, derived bounds/path projection, and caller-owned document revisions.

## Phase 3: Type, depth, reveal, and gradient components

- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `typer` with grapheme-aware phases, explicit progress, merged-state projection, static completion, and editable caller text.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `color-depth` with closed technique/preset controls, semantic theme roles, copy intent, and renderer-owned CSS/cell layers.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `ghosty-reveal` with validated direction/softness/duration/easing, caller content, explicit progress, and static visible fallback.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `dia-gradient` with finite bars/colors/curve/blur controls, deterministic reveal, and terminal approximation metadata.

## Phase 4: Cursor and media interaction

- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `cursors` with semantic cursor modes, renderer-local physical pointer facts, preserved platform focus/pointer affordances, and decorative-output semantics.
- [x] [parallel] r[arlan_vault_interaction_ports.entries] Port `amo` with hover/focus/activation state, poster fallback, typed play/pause/reset requests, and application/browser-owned source authorization and autoplay validation.
- [x] [serial] r[arlan_vault_interaction_ports.authority] Prove ports neither shadow-persist caller state nor execute media/clipboard/download effects and attach current IDs, revisions, capabilities, and authorization only at application edges.
- [x] [parallel] r[arlan_vault_interaction_ports.geometry] Keep liquid/squircle/vector/typer/reveal/gradient geometry effect-specific and reject generic scenes, arbitrary paths/property bags, or renderer handles in Ratcore.

## Phase 5: Accessibility, replay, and gates

- [x] [parallel] r[arlan_vault_interaction_ports.accessibility] Add semantic identities, focus/keyboard and non-hover operation, preserved platform pointer/focus affordances, reduced motion, and static/media-denied fallbacks.
- [x] [parallel] r[arlan_vault_interaction_ports.adapters.scenario] Add logical keyboard/pointer replay fixtures, semantic tests, reduced-motion paths, terminal projections, mounted browser lifecycle, teardown, and unsupported-operation visibility; retain physical focus/pointer-capture and per-effect visual behavior at lower unproven grades.
- [x] [serial] r[arlan_vault_interaction_ports.verification] Validate all nine defining fixtures/source mappings, package and web checks, authority/dependency boundaries, accessibility evidence, support rows, docs, quality, and Cairn gates.

## Current status

The nine effect-specific Ratcore interaction projections, controlled replay,
typed non-authorizing intents, authority-preservation tests, both gallery
surfaces, six-state fixtures, and deterministic mounted receipts are complete.
Physical focus/pointer capture and per-effect visual parity remain explicitly
outside the promoted evidence.

## Validation notes

- `tools/check-arlan-vault-runtime.sh runtime` passed the focused semantic/authority tests, twice-run Linux PTY and pinned-Chromium gallery paths, artifact freshness, privacy, and failure-path checks.
- `./tools/check-workspace.sh hygiene` passed.
- `./tools/check-workspace.sh quality` ran and remains fail-closed on 4,256 workspace findings (2,114 unique unbaselined IDs across 145 files); no baseline, lint, or stable-ID policy was weakened for closeout.
