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
