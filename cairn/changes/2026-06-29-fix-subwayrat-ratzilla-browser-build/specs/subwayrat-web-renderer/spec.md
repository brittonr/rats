# Subwayrat Web Renderer Specification Delta

## Purpose

Strengthens the Ratzilla-backed Subwayrat browser rendering path so a passing web-renderer claim requires a linked wasm artifact and a maintained browser bundle gate, not only wasm typechecking.

## Requirements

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
