# Subwayrat Web Renderer Specification Delta

## Purpose

Adds a functional Ratzilla implementation of the shared read-only knowledge workflow.

## ADDED Requirements

### Requirement: Read-only knowledge workflow adapter

r[subwayrat_web_renderer.knowledge_workflow_adapter] Subwayrat MUST adapt shared knowledge snapshots, navigation, search, and intents without taking document or effect authority.

#### Scenario: Shared knowledge fixture builds the adapter

r[subwayrat_web_renderer.knowledge_workflow_adapter.scenario]
- GIVEN valid application-supplied knowledge documents and topology
- WHEN the Subwayrat adapter builds its projection
- THEN it MUST expose capture, outline, tags, backlinks, agenda, markdown, search, and graph-summary facts with stable shared identities.

### Requirement: Renderer-owned knowledge state

r[subwayrat_web_renderer.knowledge_workflow_state] The adapter MUST keep focus, viewport, panel, layout, measurement, and hit-region state in the Subwayrat renderer boundary.

#### Scenario: Invalid local state preserves accepted state

r[subwayrat_web_renderer.knowledge_workflow_state.scenario]
- GIVEN stale measurement, disabled content, missing targets, malformed topology, narrow geometry, or out-of-bounds input
- WHEN adapter state is evaluated
- THEN it MUST preserve prior accepted state and return a deterministic diagnostic or explicit bounded fallback.

### Requirement: Real knowledge rendering

r[subwayrat_web_renderer.knowledge_workflow_rendering] The adapter MUST render implementation-specific knowledge content through Ratatui rather than substituting catalog labels or evidence text.

#### Scenario: Native buffer contains workflow content

r[subwayrat_web_renderer.knowledge_workflow_rendering.scenario]
- GIVEN a supported shared knowledge fixture
- WHEN a native Ratatui test backend draws the adapter
- THEN the buffer MUST contain selected workflow data, state, and diagnostics for normal and bounded edge geometry without panic.

### Requirement: Typed knowledge interaction

r[subwayrat_web_renderer.knowledge_workflow_interaction] Keyboard and pointer input MUST normalize into logical actions that can emit typed knowledge intents but cannot execute application effects.

#### Scenario: Activation produces intent only

r[subwayrat_web_renderer.knowledge_workflow_interaction.scenario]
- GIVEN a current enabled knowledge target
- WHEN accepted keyboard or pointer activation occurs
- THEN the adapter MUST emit one typed intent and MUST NOT mutate documents, open a URI, write a file, or fabricate effect success.

### Requirement: Knowledge fixture registry entry

r[subwayrat_web_renderer.knowledge_workflow_registry] The Ratzilla functional registry MUST map `knowledge.workflow` to exactly one real Subwayrat adapter with declared interactions and evidence.

#### Scenario: Label-only support fails

r[subwayrat_web_renderer.knowledge_workflow_registry.scenario]
- GIVEN the catalog lists `knowledge.workflow` but the registry lacks rendering or interaction evidence
- WHEN registry validation runs
- THEN the row MUST remain non-passing and the missing implementation or evidence MUST stay visible.

### Requirement: Mounted knowledge runtime evidence

r[subwayrat_web_renderer.knowledge_workflow_runtime] The knowledge fixture MUST have exact WASM, bundle, and mounted Chromium evidence for render, interaction, rejection, resize, remount, and cleanup.

#### Scenario: Mounted interaction proves accepted intent

r[subwayrat_web_renderer.knowledge_workflow_runtime.scenario]
- GIVEN the exact Ratzilla bundle is mounted in maintained Chromium
- WHEN the harness sends supported keyboard and pointer input
- THEN it MUST observe the intended accepted state or intent marker, zero authorized effects, and inert behavior after cleanup.

### Requirement: Knowledge workflow boundary

r[subwayrat_web_renderer.knowledge_workflow_boundary] Ratcore MUST retain only knowledge identities, topology, validation, navigation, search, projections, diagnostics, and typed intents.

#### Scenario: Adapter does not promote a scene API

r[subwayrat_web_renderer.knowledge_workflow_boundary.scenario]
- GIVEN the Subwayrat adapter needs terminal layout or graph presentation
- WHEN dependencies and public APIs are checked
- THEN geometry, hit maps, Ratatui buffers, Ratzilla types, browser handles, and callbacks MUST remain outside Ratcore.

### Requirement: Knowledge workflow verification

r[subwayrat_web_renderer.knowledge_workflow_verification] The feature MUST have fixture, adapter, buffer, browser, registry, authority, dependency, failure, and freshness evidence.

#### Scenario: One admitted fixture does not prove full parity

r[subwayrat_web_renderer.knowledge_workflow_verification.scenario]
- GIVEN all knowledge-workflow checks pass
- WHEN portal and parity status are published
- THEN they MUST admit only `knowledge.workflow` and MUST NOT claim whole-Subwayrat, pixel, accessibility, hardware-input, effect, or downstream parity.
