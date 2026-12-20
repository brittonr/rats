# Declarative Control Center and Generation Diff Switcher Specification Delta

## Purpose

Defines `ratcore::control_center`, native GPU Iced panels (`iced-widgets::control_center`, mountable on `iced-layer-shell` `Overlay`), and TUI/Dioxus/mobile parity adapters for typed declarative setting toggles bound to live Nickel diff previews and an atomic `onix activate` generation rollback rail targeting `<1s` rollback.

## ADDED Requirements

### Requirement: Typed declarative setting toggles bound to live Nickel diff previews

r[declarative_control_center.typed_nickel_toggles] `ratcore::control_center` MUST provide a pure `ControlCenterModel` exposing typed setting controls (Onix 6-pack theme ID, density mode `compact`/`studio`/`zen`, motion preference `FullSpring`/`OnTwos`/`Reduced`, shader preset, and declared host/mesh boolean or enum policies) that deterministically compute a live `NickelDiffPreview` (exact attribute path, previous value, proposed value, and schema validity) on every toggle without mutating committed system state until explicitly applied, rejecting invalid combinations closed before emitting any `ApplyNickelPatchEffect`.

#### Scenario: Toggling theme and density projects exact live Nickel diff and blocks invalid values

r[declarative_control_center.typed_nickel_toggles.scenario]
- GIVEN a `ControlCenterModel` initialized with `theme = "op-xy"` and `density = "studio"`
- WHEN the user toggles `theme` to `"braun-tp1"` and `density` to `"zen"`
- THEN the live `NickelDiffPreview` MUST contain exact diff lines for `theme.pack` (`"op-xy"` -> `"braun-tp1"`) and `theme.density` (`"studio"` -> `"zen"`), committed state MUST remain unchanged until `Apply`, and probing an unknown pack ID `"invalid-pack"` MUST fail schema validation with a typed diagnostic and emit zero effects.

### Requirement: Generation diff switcher and atomic `onix activate` rollback rail

r[declarative_control_center.generation_rollback_rail] `ControlCenterModel` MUST include a `GenerationRail` displaying ordered immutable system generations (generation number, timestamp label, BLAKE3 closure digest, active indicator, and summarized Nickel/package diff against the active generation) and supporting 1-action rollback or switch intents that emit a generation-guarded `ActivateGenerationEffect { target_generation, target_budget_ms: 1_000 }`; overlapping activation requests while an activation is in flight MUST be rejected with `ControlCenterDiagnostic::ActivationInProgress`, and a host-reported rollback outcome MUST restore the confirmed active generation pointer cleanly.

#### Scenario: Concurrent rollback is blocked and failed activation restores confirmed active generation

r[declarative_control_center.generation_rollback_rail.scenario]
- GIVEN a `GenerationRail` with active generation `42` and rollback target `41`
- WHEN the user activates generation `41` (issuing generation-slot 1), immediately attempts to activate generation `40` while slot 1 is in flight, and then receives `ActivationOutcome::RolledBack { active_generation: 42, reason: "smoke failed" }`
- THEN the overlapping request for `40` MUST be rejected with `ControlCenterDiagnostic::ActivationInProgress`, and upon receiving `RolledBack`, the confirmed active generation MUST remain `42` with the typed failure diagnostic visible and any uncommitted draft toggles preserved.

### Requirement: Cross-surface parity and honest evidence separation for all five OS primitives

r[declarative_control_center.cross_surface_and_evidence] `iced-widgets::control_center` (using Onix 6-pack tokens, HiDPI snapping, and 120 Hz springs), Subwayrat, Meteorite, and mobile shells MUST drive the Control Center and Generation Rail strictly through `ratcore::control_center` and reproduce byte-identical `rats-sim` receipts; workspace parity docs MUST record `rats-sim` receipts separately from Linux Wayland (`zwlr_layer_shell_v1`), Linux PTY, exact-Chromium, and Android device runtime smoke receipts, keeping Windows, macOS, and iOS runtime cells missing until direct host receipts exist.

#### Scenario: Simulation receipt cannot satisfy Wayland or browser runtime cells for Control Center

r[declarative_control_center.cross_surface_and_evidence.scenario]
- GIVEN passing four-surface `rats-sim` model receipts for `ControlCenterModel` and no mounted Linux Wayland or exact-Chromium run
- WHEN renderer parity evidence is validated
- THEN the `rats-sim` behavioral parity cell MUST pass while the Wayland native-smoke and Meteorite browser-runtime cells MUST remain missing with an explicit next action.
