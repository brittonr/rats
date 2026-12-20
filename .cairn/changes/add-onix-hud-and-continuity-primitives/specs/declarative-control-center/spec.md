# Declarative Control Center and Generation Diff Switcher Specification Delta

## Purpose

Defines `ratcore::control_center` (100% pure, zero-IO, and Aspen-crate-free), native GPU Iced panels (`iced-widgets::control_center`, mountable on `iced-layer-shell` `Overlay`), and thin TUI/Dioxus/mobile Aspen adapters for typed declarative setting toggles emitting capability-gated Nickel diff previews, mandatory `kiln aspen-world verify-dag` gates, and atomic `onix activate` generation rollback intents targeting `<1s` rollback backed by **Aspen World Commit audit receipts**.

## ADDED Requirements

### Requirement: Capability-gated declarative setting toggles bound to live Nickel diff previews

r[declarative_control_center.typed_nickel_toggles] `ratcore::control_center` MUST provide a pure `ControlCenterModel` exposing typed setting controls (Onix 6-pack theme ID, density mode `compact`/`studio`/`zen`, motion preference `FullSpring`/`OnTwos`/`Reduced`, shader preset, and declared host/mesh boolean or enum policies) that deterministically compute a capability-gated live `NickelDiffPreview` (exact attribute path, previous value, proposed value, required Aspen Capability Authority lease scope, and schema validity) on every toggle without mutating committed system state until explicitly applied, rejecting invalid combinations or missing capability grants closed before emitting any `ApplyNickelPatchEffect` or `VerifyAspenWorldDagEffect`.

#### Scenario: Toggling theme and density projects capability-gated Nickel diff and blocks invalid or unauthorized patches

r[declarative_control_center.typed_nickel_toggles.scenario]
- GIVEN a `ControlCenterModel` initialized with `theme = "op-xy"` and `density = "studio"`
- WHEN the user toggles `theme` to `"braun-tp1"` and `density` to `"zen"`
- THEN the live `NickelDiffPreview` MUST contain exact diff lines for `theme.pack` (`"op-xy"` -> `"braun-tp1"`) and `theme.density` (`"studio"` -> `"zen"`) paired with its Aspen Capability Authority gate requirement, committed state MUST remain unchanged until capability-authorized `Apply`, and probing an unknown pack ID `"invalid-pack"` or applying without a valid capability grant MUST fail closed with a typed diagnostic and emit zero mutation effects.

### Requirement: `kiln aspen-world verify-dag` gate, generation diff switcher, and atomic `onix activate` rollback rail backed by Aspen World Commit audit receipts

r[declarative_control_center.generation_rollback_rail] `ControlCenterModel` MUST include a `GenerationRail` displaying ordered immutable system generations (generation number, timestamp label, canonical BLAKE3 Aspen World Commit audit digest, `kiln aspen-world verify-dag` gate status, active indicator, and summarized Nickel/package diff against the active generation) and supporting 1-action switch or rollback intents that enforce a passing `kiln aspen-world verify-dag` gate before emitting a generation-guarded `ActivateGenerationEffect { target_generation, world_commit_digest, target_budget_ms: 1_000 }`; failed or missing DAG verification MUST fail closed with `ControlCenterDiagnostic::DagVerificationFailed`, overlapping activation requests while an activation is in flight MUST be rejected with `ControlCenterDiagnostic::ActivationInProgress`, and every activation or rollback outcome MUST record its canonical Aspen World Commit audit receipt while restoring the confirmed active generation pointer cleanly on rollback.

#### Scenario: Unverified DAG blocks activation, concurrent rollback is blocked, and failed activation restores confirmed active generation with Aspen World Commit receipt

r[declarative_control_center.generation_rollback_rail.scenario]
- GIVEN a `GenerationRail` with active generation `42` (verified Aspen World Commit receipt `blake3:gen42`), verified rollback target `41`, and unverified candidate `43` whose `kiln aspen-world verify-dag` gate failed
- WHEN the user attempts to activate unverified generation `43`, then activates verified generation `41` (issuing generation-slot 1), immediately attempts to activate generation `40` while slot 1 is in flight, and then receives `ActivationOutcome::RolledBack { active_generation: 42, world_commit_digest: "blake3:gen42", reason: "smoke failed" }`
- THEN activating `43` MUST fail closed with `ControlCenterDiagnostic::DagVerificationFailed` and zero `ActivateGenerationEffect`, the overlapping request for `40` MUST be rejected with `ControlCenterDiagnostic::ActivationInProgress`, and upon receiving `RolledBack`, the confirmed active generation MUST remain `42` with its Aspen World Commit audit receipt intact, the typed failure diagnostic visible, and any uncommitted draft toggles preserved.

### Requirement: Cross-surface parity, Aspen-crate-free kernel boundary, and honest evidence separation for all five OS primitives

r[declarative_control_center.cross_surface_and_evidence] `iced-widgets::control_center` (using Onix 6-pack tokens, HiDPI snapping, and 120 Hz springs), Subwayrat, Meteorite, and mobile shells MUST drive the Control Center and Generation Rail strictly through pure `ratcore::control_center` (with zero Tokio, Iroh, Molten, or Aspen crate imports in `ratcore`, keeping Aspen Capability Authority, `kiln aspen-world verify-dag`, and `onix activate` execution in thin shell adapters) and reproduce byte-identical `rats-sim` receipts; workspace parity docs MUST record `rats-sim` receipts separately from Linux Wayland (`zwlr_layer_shell_v1`), Linux PTY, exact-Chromium, and Android device runtime smoke receipts, keeping Windows, macOS, and iOS runtime cells missing until direct host receipts exist.

#### Scenario: Simulation receipt cannot satisfy Wayland or browser runtime cells for Control Center

r[declarative_control_center.cross_surface_and_evidence.scenario]
- GIVEN passing four-surface `rats-sim` model receipts for `ControlCenterModel` and no mounted Linux Wayland or exact-Chromium run
- WHEN renderer parity evidence is validated
- THEN the `rats-sim` behavioral parity cell MUST pass, `cargo xtask hygiene` MUST confirm zero Tokio/Iroh/Molten/Aspen crate dependencies in `ratcore`, and the Wayland native-smoke and Meteorite browser-runtime cells MUST remain missing with an explicit next action.
