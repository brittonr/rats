# Arlan Vault Interactive Component Ports Specification

## Purpose

Defines controlled Rust models, typed intents, renderer adapters, and authority
boundaries for the nine interactive Vault component studies.

## ADDED Requirements

### Requirement: Complete interactive entry batch

r[arlan_vault_interaction_ports.entries] The system SHALL implement the catalogued defining behavior for exactly `liquid-ui`, `squircle`, `cursors`, `typer`, `color-depth`, `ghosty-reveal`, `dia-gradient`, `vector-editor`, and `amo` as attributed Rust ports with one stable fixture and support row per entry.

#### Scenario: Entry completion is exact

r[arlan_vault_interaction_ports.entries.scenario]
- GIVEN a port lacks its reviewed control/interaction behavior, source mapping, fixture, ownership policy, fallback, or renderer evidence
- WHEN batch completion is evaluated
- THEN that exact slug MUST remain incomplete rather than inheriting status from a generic button, editor, reveal, or animation component.

### Requirement: Controlled bounded component models

r[arlan_vault_interaction_ports.model] Interactive ports MUST use stable identities, validated finite effect-specific state/geometry, caller-supplied authoritative snapshots, pure reducers, logical inputs, typed intents, explicit animation inputs, and deterministic diagnostics; renderer-local ephemeral state MUST NOT become a second source of application truth.

#### Scenario: Rejected interaction preserves authority

r[arlan_vault_interaction_ports.model.scenario]
- GIVEN geometry is malformed or oversized, a snapshot is stale, an input transition is invalid, or a capability is denied
- WHEN the reducer evaluates the interaction
- THEN it MUST preserve the last accepted caller snapshot, return a stable diagnostic or denied intent, and MUST NOT mutate, persist, authorize, or execute external state.

### Requirement: Renderer-owned component adapters

r[arlan_vault_interaction_ports.adapters] Subwayrat and Meteorite adapters MUST normalize physical input through existing logical contracts and MUST own their layout, measurement, hit regions, pointer capture, focus, paint, DOM/CSS/SVG/video or Ratatui lifecycle while preserving shared component identity, state, intent, motion, and diagnostics.

#### Scenario: Pointer and keyboard routes agree

r[arlan_vault_interaction_ports.adapters.scenario]
- GIVEN a component operation has pointer and keyboard forms
- WHEN each renderer normalizes and applies those forms to the same accepted snapshot
- THEN they MUST produce the same typed semantic intent or documented unsupported result, while physical events, geometry, focus APIs, and presentation remain renderer-owned.

### Requirement: Downstream state and effect authority

r[arlan_vault_interaction_ports.authority] Caller text, vector documents, selected presets, content/media identities, revisions, persistence, authorization, and effects MUST remain application-owned; reusable components MAY emit typed intents only and application edges MUST attach fresh downstream facts before validation and execution.

#### Scenario: Hover cannot authorize playback

r[arlan_vault_interaction_ports.authority.scenario]
- GIVEN `amo` emits a play request from hover, focus, or activation
- WHEN the request reaches the application edge
- THEN the edge MUST attach the current media identity/revision, capability, authorization, mute/autoplay policy, and effect owner before playback, and denial MUST preserve poster/fallback state without hidden retry or persistence.

### Requirement: Interactive accessibility and motion

r[arlan_vault_interaction_ports.accessibility] Every interactive port MUST define semantic identity, focus behavior, labelled controls, keyboard access, non-hover operation, and reduced-motion/static behavior; decorative cursor output MUST preserve the platform pointer, focus indicator, and semantic tree.

#### Scenario: Component remains operable without pointer motion

r[arlan_vault_interaction_ports.accessibility.scenario]
- GIVEN keyboard-only input, reduced motion, autoplay denial, or non-visual access
- WHEN a port is presented
- THEN meaningful state and controls MUST remain available through semantic/keyboard paths and a static description or poster, with unsupported drag or visual operations explicitly reported.

### Requirement: Effect-specific geometry boundary

r[arlan_vault_interaction_ports.geometry] Shared liquid joins, superellipse samples, vector points/bounds, typer phases, reveals, and gradient controls MUST remain bounded effect-specific values and MUST NOT create a generic scene, arbitrary SVG/path command channel, CSS property bag, or renderer handle in Ratcore.

#### Scenario: Geometry reuse stays narrow

r[arlan_vault_interaction_ports.geometry.scenario]
- GIVEN two ports both use paths, rectangles, gradients, or transforms
- WHEN common code is considered
- THEN only validated mathematical helpers or effect-specific semantics MAY be shared; a production generic drawing API requires its own accepted scene-promotion Cairn.

### Requirement: Interactive port verification

r[arlan_vault_interaction_ports.verification] Completion MUST include all nine source/notice mappings, defining/malformed fixtures, controlled-state and authority tests, keyboard/pointer replay, focus/semantic and reduced-motion evidence, Ratatui artifacts, mounted browser interactions, lifecycle cleanup, support rows, dependency checks, package checks, docs, and Cairn gates.

#### Scenario: Visual snapshot cannot prove interaction authority

r[arlan_vault_interaction_ports.verification.scenario]
- GIVEN a component has matching static artifacts
- WHEN interaction or effect support is claimed
- THEN matching replay/runtime evidence and authority checks MUST also exist for the exact target; otherwise interaction/effect status MUST remain unproven or unsupported.
