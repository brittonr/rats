# Renderer Parity Matrix Specification

## Purpose

Defines a deterministic cross-renderer feature parity matrix for choosing future Subwayrat, Meteorite, and Ratcore work.

## Requirements

### Requirement: Renderer parity matrix schema
r[renderer_parity_matrix.schema] The system MUST define a deterministic matrix schema with stable feature ID, feature family, shared core owner, Subwayrat status, Meteorite status, evidence links, unsupported or divergent reason, and next action.

#### Scenario: Feature gap has a single visible row
r[renderer_parity_matrix.schema.scenario]
- GIVEN a feature exists in one renderer, both renderers, neither renderer, or intentionally differs between renderers
- WHEN the parity matrix is authored
- THEN one stable row records the feature family, renderer statuses, shared core owner, evidence, unsupported or divergent reason, and next action.

### Requirement: Renderer parity validation
r[renderer_parity_matrix.validation] The system MUST reject parity matrix rows with duplicate feature IDs, unknown statuses, missing renderer labels, complete statuses without evidence, unsupported or divergent statuses without reasons, and missing next actions for gaps.

#### Scenario: Malformed parity row fails deterministically
r[renderer_parity_matrix.validation.scenario]
- GIVEN a parity matrix row marks Meteorite support as unsupported without a reason or marks Subwayrat support as complete without evidence
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID, renderer label, missing field, and invalid status relationship.

### Requirement: Renderer parity publication
r[renderer_parity_matrix.publication] The system SHOULD publish the validated parity matrix as roadmap evidence that distinguishes shared, Subwayrat-only, Meteorite-only, missing, blocked, and intentionally divergent work.

#### Scenario: Maintainer chooses next work from parity evidence
r[renderer_parity_matrix.publication.scenario]
- GIVEN the validated parity matrix is available in repository documentation
- WHEN a maintainer chooses the next implementation or cleanup slice
- THEN they can identify whether the slice needs shared core extraction, renderer adapter work, showcase evidence, documentation, or an explicit divergence decision.

### Requirement: Overlay semantics parity evidence
r[renderer_parity_matrix.overlay_semantics_evidence] The system SHALL back the `chrome.overlay.shell` renderer parity row with Meteorite overlay semantics evidence that distinguishes shared chrome-frame coverage from intentional web-native or renderer-owned overlay behavior.

#### Scenario: Overlay row cites semantic evidence
r[renderer_parity_matrix.overlay_semantics_evidence.scenario]
- GIVEN Meteorite has both shared desktop chrome frames and browser-native overlay primitives
- WHEN the renderer parity matrix describes `chrome.overlay.shell`
- THEN the Meteorite status and evidence cite the overlay semantics matrix instead of implying pixel-identical rendering or forced migration of every overlay primitive.

### Requirement: Full mouse support matrix
r[renderer_parity_matrix.full_mouse_support_matrix] The system SHALL publish a validated full mouse support matrix with stable capability IDs, event class, surface family, shared core owner, Subwayrat terminal status, Subwayrat Ratzilla status, Meteorite DOM status, evidence links, unsupported or divergent reasons, diagnostics coverage, and next action.

#### Scenario: Mouse support row has actionable status
r[renderer_parity_matrix.full_mouse_support_matrix.scenario]
- GIVEN a mouse capability is complete, partial, unsupported, blocked, or intentionally divergent for one or more renderers
- WHEN the full mouse support matrix is authored
- THEN exactly one stable row records renderer statuses, shared-core owner, evidence, unsupported or divergent reason, diagnostic coverage, and next action, including backend-specific modifier exposure limits when a renderer exposes only a subset of shared modifier metadata.

#### Scenario: Complete status requires proof
r[renderer_parity_matrix.full_mouse_support_matrix.validation]
- GIVEN a matrix row marks a renderer or surface capability as complete
- WHEN matrix validation runs
- THEN the row must cite passing replay, adapter, smoke, or deterministic test evidence, or validation fails with a diagnostic naming the missing evidence field.

### Requirement: Shared core candidate inventory
r[renderer_parity_matrix.shared_core_candidate_inventory] The system MUST publish renderer parity rows or a companion inventory for shared-core extraction candidates, including stable feature ID, feature family, current Subwayrat owner/status, current Meteorite owner/status, proposed `ratcore` owner, extraction status, evidence links, reason for renderer-owned or divergent behavior, and next action.

#### Scenario: Candidate has an explicit owner decision
r[renderer_parity_matrix.shared_core_candidate_inventory.scenario]
- GIVEN a behavior appears in both Subwayrat and Meteorite, appears in one renderer with a planned parity gap, or could be represented by a pure shared model
- WHEN the parity inventory is authored
- THEN exactly one row records whether the behavior should move to `ratcore`, stay renderer-owned, remain blocked, intentionally diverge, or wait for more evidence.

#### Scenario: Candidate inventory rejects incomplete rows
r[renderer_parity_matrix.shared_core_candidate_inventory.validation]
- GIVEN a shared-core candidate row omits the proposed owner, duplicates a feature ID, marks extraction complete without tests, marks renderer-owned without a reason, or marks a gap without a next action
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID and missing or inconsistent field.

### Requirement: Animation parity matrix rows
r[renderer_parity_matrix.animation_rows] The system MUST publish renderer parity matrix rows for animation and effects capabilities, including stable feature ID, feature family, shared core owner, Subwayrat status, Meteorite status, TachyonFX or CSS/Dioxus adapter evidence, divergence reason, diagnostics coverage, and next action.

#### Scenario: Animation gap has an explicit next action
r[renderer_parity_matrix.animation_rows.scenario]
- GIVEN a terminal animation exists through TachyonFX, a web animation exists through Meteorite CSS/Dioxus, or shared animation semantics are missing
- WHEN the renderer parity matrix is authored
- THEN the animation row names the shared-core owner, renderer statuses, evidence, divergence reason, diagnostics coverage, and next action instead of implying pixel-identical behavior or hiding a renderer-only implementation.

#### Scenario: Incomplete animation row fails validation
r[renderer_parity_matrix.animation_rows.validation]
- GIVEN an animation parity row marks a renderer complete without evidence, marks a renderer divergent without a reason, omits the shared-core owner, or lacks a next action for a gap
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID, renderer label, missing field, and invalid status relationship.

### Requirement: Embedded Ratzilla surface rows
r[renderer_parity_matrix.embedded_ratzilla_surface_rows] The system MUST publish renderer parity rows for Meteorite-hosted Ratzilla surfaces, including stable feature ID, feature family, shared core owner, Subwayrat terminal status, Subwayrat Ratzilla status, Meteorite embedded-Ratzilla status, Meteorite native-DOM status, evidence links, divergence reason, diagnostics coverage, and next action.

#### Scenario: Embedded support does not imply native DOM parity
r[renderer_parity_matrix.embedded_ratzilla_surface_rows.scenario]
- GIVEN a Subwayrat fixture renders inside Meteorite by mounting a Ratzilla terminal surface
- WHEN the renderer parity matrix describes that fixture or capability
- THEN the matrix records embedded-Ratzilla evidence separately from native Meteorite DOM evidence and keeps any missing Dioxus projection visible with an explicit next action.

#### Scenario: Invalid embedded parity row fails validation
r[renderer_parity_matrix.embedded_ratzilla_surface_rows.validation]
- GIVEN a parity row marks Meteorite native-DOM support complete using only embedded Ratzilla evidence, omits the embedded surface evidence, omits a divergence reason, or lacks a next action for native DOM parity
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID, renderer column, missing field, and invalid status relationship.

### Requirement: Renderer scope policy

r[renderer_parity_matrix.renderer_scope_policy] Generic renderer parity rows MUST validate against an explicit ordered renderer-family scope from the renderer target policy, while specialized target/backend matrices MUST retain their separately named concrete renderer scopes.

#### Scenario: Generic and specialized matrices expand independently

r[renderer_parity_matrix.renderer_scope_policy.scenario]
- GIVEN a new experimental renderer family and native target are registered
- WHEN general feature parity, full mouse, browser, and embedded-Ratzilla rows are validated
- THEN only scopes that explicitly include the experimental family or target MUST require its cell, and existing specialized matrices MUST NOT gain or omit columns implicitly.

### Requirement: Iced parity cells

r[renderer_parity_matrix.iced_pilot_rows] The renderer parity evidence MUST publish an Iced cell for every general parity row after the Subwayrat and Meteorite cells, and an Iced capability matrix for the selected theme, chrome, dialog, workspace, input, replay, visual, and accessibility capabilities, including target and platform status, evidence roles, unsupported or untested reasons, diagnostics coverage, and next action.

#### Scenario: Iced evidence does not imply parity it lacks

r[renderer_parity_matrix.iced_pilot_rows.scenario]
- GIVEN an Iced capability has compile, replay, semantic projection, native-smoke, visual, partial, missing, or unsupported status
- WHEN renderer parity is published
- THEN each Iced status and evidence role MUST stay visible beside the Subwayrat and Meteorite cells, a Windows, macOS, or Wayland path without a direct receipt MUST stay missing, and no Iced status MAY change a Subwayrat or Meteorite cell or claim full Iced component parity.
