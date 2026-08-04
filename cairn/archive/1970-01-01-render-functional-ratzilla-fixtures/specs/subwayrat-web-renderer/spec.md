# Functional Ratzilla Fixture Specification Delta

## Purpose

Strengthens the Subwayrat web renderer so maintained browser fixture rows render and interact through actual Subwayrat Ratatui implementations rather than catalog context alone.

## ADDED Requirements

### Requirement: Functional fixture implementation registry

r[subwayrat_web_renderer.functional_fixture_registry] The Ratzilla shell MUST maintain an explicit renderer-owned implementation registry for every fixture it marks functionally supported, mapping stable shared fixture identity to real render/state adapters, supported interactions, diagnostics, and evidence without storing renderer callbacks in Ratcore.

#### Scenario: Catalog support requires an implementation

r[subwayrat_web_renderer.functional_fixture_registry.scenario]
- GIVEN a browser catalog row is marked functionally supported by Ratzilla
- WHEN registry/catalog validation runs
- THEN exactly one implementation MUST exist for that fixture and duplicate, unknown, missing, native-only, unsupported-complete, or evidence-free entries MUST be rejected while the gap remains visible.

### Requirement: Typed functional fixture state

r[subwayrat_web_renderer.functional_fixture_state] Fixture selection and interaction MUST pass through typed shell or accepted shared messages and reducers, and event delivery MUST NOT directly fabricate accepted state or effect success.

#### Scenario: Invalid fixture input preserves state

r[subwayrat_web_renderer.functional_fixture_state.scenario]
- GIVEN fixture input is disabled, stale, malformed, unsupported, unknown, or outside accepted hit geometry
- WHEN the functional showcase reducer evaluates it
- THEN the complete prior fixture state MUST be preserved and a deterministic diagnostic or no-op outcome MUST be available without invoking an application effect.

### Requirement: Real Ratzilla fixture rendering

r[subwayrat_web_renderer.functional_fixture_rendering] Maintained Ratzilla fixture support MUST render the actual selected Subwayrat Ratatui widget or package-owned adapter from accepted fixture state in a dedicated viewport; shared catalog labels/evidence MAY accompany but MUST NOT replace the widget render.

#### Scenario: Selected fixture renders implementation-specific content

r[subwayrat_web_renderer.functional_fixture_rendering.scenario]
- GIVEN a supported fixture and accepted state
- WHEN native `TestBackend` and browser Ratzilla frames draw it
- THEN implementation-specific widget content and state MUST be present, normal and bounded edge geometry MUST not panic, and terminal-only lifecycle or process I/O MUST not be required.

### Requirement: Functional fixture runtime evidence

r[subwayrat_web_renderer.functional_fixture_evidence] Each functionally supported Ratzilla fixture MUST have current native render and mounted-browser evidence covering initial render and at least one accepted or intentionally noninteractive state path, plus negative malformed/disabled/unsupported behavior where applicable.

#### Scenario: Labels alone do not prove fixture support

r[subwayrat_web_renderer.functional_fixture_evidence.scenario]
- GIVEN a bundle displays a fixture ID, catalog label, evidence link, or screenshot but does not render the implementation or observe an accepted transition
- WHEN functional evidence is evaluated
- THEN the row MUST remain partial or non-passing and MUST name the missing render or interaction proof.

### Requirement: Functional fixture renderer boundary

r[subwayrat_web_renderer.functional_fixture_boundary] Ratatui buffers, `Frame`, Ratzilla types, browser handles, render loops, implementation registries, and physical event objects MUST remain in Subwayrat renderer/shell packages; Ratcore MAY own only deterministic fixture data, identities, reducers, projections, diagnostics, and evidence policy.

#### Scenario: New fixture does not widen Ratcore authority

r[subwayrat_web_renderer.functional_fixture_boundary.scenario]
- GIVEN another widget is admitted to the browser showcase
- WHEN dependencies and public APIs are inspected
- THEN no renderer/browser/native terminal type or retained callback may enter Ratcore, and application effects MUST remain separately authorized by the owning shell.

### Requirement: Functional fixture verification

r[subwayrat_web_renderer.functional_fixture_verification] The web-renderer gate MUST validate registry/catalog agreement, typed state transitions, native buffers, exact WASM type/link, browser bundle, per-fixture mounted render/interaction, unsupported paths, documentation freshness, and failure seeds before functional support is published.

#### Scenario: Partial fixture set stays truthful

r[subwayrat_web_renderer.functional_fixture_verification.scenario]
- GIVEN some Subwayrat widgets remain native-only, unimplemented, or lack browser interaction evidence
- WHEN the portal and parity matrix are generated
- THEN passing fixtures MAY be listed individually while every gap remains explicit and no whole-Subwayrat browser parity claim is inferred.
