# Subwayrat Web Renderer Specification

## Purpose

Defines a Ratzilla-backed browser rendering path for Subwayrat ratatui widgets while keeping reusable widget crates backend-neutral and preserving native crossterm shells.

## Requirements

### Requirement: Baseline wasm evidence
r[subwayrat_web_renderer.baseline_wasm_evidence] The system MUST record baseline evidence that distinguishes pure/shared wasm support, current Subwayrat widget wasm blockers, native crossterm support, and the target Ratzilla web-rendering path.

#### Scenario: Baseline names the blocker
r[subwayrat_web_renderer.baseline_wasm_evidence.scenario]
- GIVEN `ratcore` and `rat-canvas` compile for `wasm32-unknown-unknown` but `rat-widgets` fails through crossterm
- WHEN baseline evidence is recorded for the web renderer change
- THEN the evidence names the passing packages, failing package, failing backend dependency, exact command, and the intended next action.

### Requirement: Backend-neutral Subwayrat widgets
r[subwayrat_web_renderer.backend_neutral_widgets] Reusable Subwayrat widget crates SHALL depend on ratatui without selecting crossterm by default, and native binaries, examples, or integration shells SHALL opt into crossterm explicitly.

#### Scenario: Widget crate compiles for wasm without crossterm
r[subwayrat_web_renderer.backend_neutral_widgets.scenario]
- GIVEN a reusable Subwayrat widget crate contains ratatui render code but no terminal lifecycle code
- WHEN `cargo check --target wasm32-unknown-unknown` runs for that crate
- THEN the crate compiles without building crossterm, while native showcase checks still compile with the crossterm backend enabled.

### Requirement: Ratzilla web showcase shell
r[subwayrat_web_renderer.ratzilla_shell] The system SHALL provide a Ratzilla-backed Subwayrat web showcase shell that initializes a ratatui terminal with a web backend, renders selected Subwayrat widgets, and keeps browser setup isolated from reusable widget crates.

#### Scenario: Web shell renders selected widget content
r[subwayrat_web_renderer.ratzilla_shell.scenario]
- GIVEN the Subwayrat web showcase starts in a browser-compatible wasm build
- WHEN the Ratzilla render loop draws the selected demo state
- THEN the web terminal displays the selected Subwayrat widget labels, state IDs, and help text without requiring crossterm raw mode, alternate screen, or terminal process I/O.

### Requirement: Platform-neutral input adapters
r[subwayrat_web_renderer.input_adapters] Ratzilla keyboard and mouse events SHALL be converted at the web shell boundary into platform-neutral Subwayrat or Ratcore actions, and unsupported browser events SHALL become deterministic no-op or diagnostic outcomes.

#### Scenario: Unsupported browser input fails safely
r[subwayrat_web_renderer.input_adapters.scenario]
- GIVEN the web shell receives an unsupported key, unknown mouse button, out-of-bounds grid coordinate, or modifier combination with no mapped action
- WHEN the input adapter evaluates the event
- THEN it returns a deterministic no-op or diagnostic result and does not mutate widget state.

### Requirement: Web showcase evidence
r[subwayrat_web_renderer.web_showcase_evidence] The system SHOULD publish focused build or smoke evidence for the Ratzilla web showcase, including the wasm command, rendered fixture or widget IDs, unsupported native-only paths, and any browser/backend assumptions.

#### Scenario: Web evidence distinguishes complete and unsupported paths
r[subwayrat_web_renderer.web_showcase_evidence.scenario]
- GIVEN selected Subwayrat widgets render through the Ratzilla web showcase and other native-only examples remain unsupported
- WHEN web showcase evidence is generated or documented
- THEN it marks rendered widgets as supported with command evidence and keeps unsupported examples visible with explicit reasons instead of silently omitting them.

### Requirement: Linkable Ratzilla wasm artifact
r[subwayrat_web_renderer.linkable_wasm_artifact] The system MUST produce a linked `wasm32-unknown-unknown` artifact for the `rat-ratzilla` binary without unresolved runtime symbols.

#### Scenario: Web showcase links for wasm
r[subwayrat_web_renderer.linkable_wasm_artifact.scenario]
- GIVEN the root workspace dependencies and `rat-ratzilla` web shell are checked out
- WHEN `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla` runs from the repository root
- THEN the command succeeds and no `_critical_section_1_0_acquire` or `_critical_section_1_0_release` unresolved-symbol diagnostics are emitted.

#### Scenario: Missing critical-section backend fails closed
r[subwayrat_web_renderer.linkable_wasm_artifact.critical_section_negative]
- GIVEN the wasm dependency graph enables a ratatui/Ratzilla path that requires `critical-section`
- WHEN no compatible critical-section implementation is available for the wasm build
- THEN validation reports the missing backend as a web-renderer blocker instead of recording the web showcase as passed.

### Requirement: Browser bundle validation
r[subwayrat_web_renderer.browser_bundle_validation] The system SHALL provide a maintained validation path that builds the `rat-ratzilla` browser bundle from the checked-in `Trunk.toml` and `index.html` assets.

#### Scenario: Trunk bundle builds checked-in assets
r[subwayrat_web_renderer.browser_bundle_validation.scenario]
- GIVEN the repository-supported dev shell or validation wrapper is active
- WHEN the browser bundle validation command runs for `subwayrat/crates/rat-ratzilla`
- THEN Trunk or the selected browser bundler is available, consumes the checked-in assets, and writes a browser-loadable bundle artifact.

#### Scenario: Missing bundler is reported as unsupported evidence
r[subwayrat_web_renderer.browser_bundle_validation.missing_tool_negative]
- GIVEN the browser bundle validation command is requested in an environment without Trunk or the selected bundler
- WHEN validation evaluates prerequisites
- THEN it fails closed with a diagnostic naming the missing tool, requested profile, and supported setup path.

### Requirement: Web-renderer validation profile
r[subwayrat_web_renderer.validation_profile] The system SHALL expose a repository-owned validation profile for Subwayrat web rendering that does not depend on hard-coded Nix store paths.

#### Scenario: Web profile covers typecheck, link, bundle, and smoke tests
r[subwayrat_web_renderer.validation_profile.scenario]
- GIVEN a developer wants to verify Subwayrat web rendering from the repository root
- WHEN the Subwayrat web validation profile runs
- THEN it executes the wasm typecheck, linked wasm build, browser bundle build, and native `rat-ratzilla` smoke tests, and records evidence for each step.

#### Scenario: Stale helper paths do not mask web build status
r[subwayrat_web_renderer.validation_profile.stale_helper_negative]
- GIVEN a legacy helper script contains stale absolute toolchain paths
- WHEN the Subwayrat web validation profile runs
- THEN the profile uses maintained repo tooling or reports the helper as stale, and it does not treat `cargo: command not found` as web-renderer success.

### Requirement: Accurate web evidence status
r[subwayrat_web_renderer.accurate_web_evidence_status] The system SHOULD publish web-renderer evidence that marks the Ratzilla showcase as passed only after the linked wasm build and browser bundle validation have passed.

#### Scenario: Evidence separates typecheck from browser-ready build
r[subwayrat_web_renderer.accurate_web_evidence_status.scenario]
- GIVEN wasm typechecking succeeds but the linked wasm build or browser bundle validation fails
- WHEN web-renderer evidence is generated or documented
- THEN it records typecheck as passed, records the failing build or bundle step with its blocker, and does not present the Ratzilla browser renderer as fully working.

### Requirement: Full mouse input adapters
r[subwayrat_web_renderer.full_mouse_input_adapters] The Ratzilla web renderer SHALL use shared mouse input adapter outcomes for supported click, double-click, movement, enter, exit, nonprimary button, context-like, and diagnostic paths, and SHALL keep backend-missing or unsupported mouse features visible in web-renderer evidence.

#### Scenario: Web mouse events update through shared outcomes
r[subwayrat_web_renderer.full_mouse_input_adapters.scenario]
- GIVEN the Ratzilla web showcase receives supported mouse events over rendered Subwayrat hit regions
- WHEN the web shell normalizes the events
- THEN state updates flow through shared pointer route outcomes rather than hard-coded primary-button-only action IDs.

#### Scenario: Missing web mouse event support is not marked complete
r[subwayrat_web_renderer.full_mouse_input_adapters.unsupported]
- GIVEN Ratzilla or the selected browser backend does not expose a mouse capability needed by the full support matrix
- WHEN web-renderer evidence is generated
- THEN the evidence names the unsupported capability, affected surface, and next action instead of marking the web renderer as fully supported.

### Requirement: Ratzilla mouse modifier extraction
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction] The Ratzilla web shell SHALL extract every mouse modifier field exposed by the selected Ratzilla backend into shared `PointerModifiers`, and SHALL record unavailable modifier fields as explicit backend limitations in web-renderer evidence.

#### Scenario: Exposed mouse modifiers reach Ratcore
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction.scenario]
- GIVEN a Ratzilla mouse event reports control, alt, or shift as active
- WHEN the web shell adapts the event into a shared pointer input
- THEN the normalized pointer event and web input outcome preserve those active modifiers without hard-coding a primary-button-only action.

#### Scenario: Missing meta modifier remains visible
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction.meta_unavailable]
- GIVEN the selected Ratzilla event type does not expose mouse meta-key state
- WHEN web-renderer evidence is recorded
- THEN the evidence names meta-key extraction as a backend limitation instead of marking meta selection parity as complete.

### Requirement: Mouse smoke evidence
r[subwayrat_web_renderer.mouse_smoke_evidence] The Subwayrat web renderer SHOULD publish maintained smoke evidence for representative mouse event sequences, including click, double-click, movement or hover, context or nonprimary action, wheel or unsupported-wheel diagnostic, drag or capture, release, cancel, and unsupported event diagnostics.

#### Scenario: Browser smoke proves shared route outcomes
r[subwayrat_web_renderer.mouse_smoke_evidence.scenario]
- GIVEN the Ratzilla web showcase is built with checked-in assets and a maintained browser or fallback smoke runner is available
- WHEN the smoke runner dispatches representative mouse events over known hit regions
- THEN it records shared route outcomes or deterministic diagnostics for each event class and does not mark unsupported backend capabilities as passed.

### Requirement: Shared fixture navigation
r[subwayrat_web_renderer.shared_fixture_navigation] The Ratzilla web showcase SHALL expose browser navigation for selected shared showcase fixture IDs by deriving fixture labels, renderer support, evidence text, and unsupported reasons from shared fixture or browser-showcase catalog data while keeping Ratzilla and browser setup isolated from reusable widget crates.

#### Scenario: Ratzilla web shell displays shared fixture context
r[subwayrat_web_renderer.shared_fixture_navigation.scenario]
- GIVEN the shared fixture catalog marks selected fixtures as visible in the Subwayrat browser showcase
- WHEN the Ratzilla web showcase renders its browser shell
- THEN the shell displays stable fixture IDs, labels, renderer support status, evidence text, and help or launch context without requiring crossterm raw mode or terminal process I/O.

#### Scenario: Invalid fixture navigation fails safely
r[subwayrat_web_renderer.shared_fixture_navigation.validation]
- GIVEN the Ratzilla web showcase receives an unknown fixture ID, an unsupported renderer row, missing catalog evidence, or stale fixture metadata
- WHEN navigation state is built or selected
- THEN it returns deterministic diagnostics or unsupported rows and leaves the previous valid selection unchanged instead of panicking or silently hiding the gap.

### Requirement: Browser portal evidence
r[subwayrat_web_renderer.browser_portal_evidence] The Subwayrat web-renderer validation evidence SHOULD include browser-portal status that distinguishes Ratzilla typecheck, linked wasm build, browser bundle, smoke coverage, shared fixture navigation, unsupported native-only paths, and missing browser tooling.

#### Scenario: Portal evidence separates web statuses
r[subwayrat_web_renderer.browser_portal_evidence.scenario]
- GIVEN the browser showcase portal consumes the Ratzilla web entry
- WHEN focused web validation or evidence generation runs
- THEN it reports separate status for wasm typecheck, linked wasm build, browser bundle, smoke coverage, shared fixture navigation, and unsupported native-only paths rather than presenting one ambiguous success state.

#### Scenario: Missing browser tooling fails closed
r[subwayrat_web_renderer.browser_portal_evidence.validation]
- GIVEN Trunk, Chromium, or the selected browser smoke prerequisite is unavailable
- WHEN portal evidence validation is requested
- THEN it records a deterministic setup diagnostic naming the missing tool, affected validation scope, and supported setup path instead of marking portal evidence complete.
