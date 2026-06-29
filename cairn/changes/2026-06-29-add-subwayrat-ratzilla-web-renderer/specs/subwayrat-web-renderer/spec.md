# Subwayrat Web Renderer Specification Delta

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
