# Snapshot Docs Specification

## Purpose

Defines the `snapshot-docs` capability.

## Requirements

### Requirement: Snapshot manifest
r[snapshot_docs.manifest] The system MUST define a snapshot manifest that records fixture ID, renderer, artifact path, BLAKE3 artifact hash, dimensions or logical size, generator version metadata, and source fixture references.

#### Scenario: Manifest binds rendered example evidence
r[snapshot_docs.manifest.scenario]
- GIVEN a fixture-backed component example has been rendered by a supported renderer
- WHEN the snapshot manifest is generated
- THEN it records the fixture ID, renderer label, artifact path, logical size, BLAKE3 hash, and generation metadata needed to verify freshness.

### Requirement: Snapshot docs generator
r[snapshot_docs.generator] The system SHALL generate component documentation pages from fixture metadata, rendered artifacts, state tables, keyboard or pointer controls, edge cases, and code snippets.

#### Scenario: Component page comes from real fixtures
r[snapshot_docs.generator.scenario]
- GIVEN a component fixture has rendered snapshot artifacts and documentation metadata
- WHEN the docs generator runs
- THEN it emits a page containing the rendered examples, states, controls, edge cases, and code snippets from the fixture source.

### Requirement: Rat Typst terminal snapshots
r[snapshot_docs.rat_typst] The system SHOULD use `rat-typst` as the terminal snapshot renderer for Subwayrat examples when a TUI fixture has a terminal rendering.

#### Scenario: TUI fixture produces Typst evidence
r[snapshot_docs.rat_typst.scenario]
- GIVEN a Subwayrat component fixture can render into a terminal buffer
- WHEN the snapshot pipeline runs the TUI renderer
- THEN it produces a Typst-backed artifact and records its BLAKE3 hash in the snapshot manifest.

### Requirement: Snapshot validation diagnostics
r[snapshot_docs.validation] The system MUST reject stale hashes, missing fixtures, missing artifacts, duplicate IDs, unsupported renderer labels, and changed output with deterministic diagnostics.

#### Scenario: Stale snapshot fails freshness check
r[snapshot_docs.validation.scenario]
- GIVEN a component output changes without regenerating the corresponding snapshot artifact or manifest entry
- WHEN snapshot validation runs
- THEN it reports the stale artifact and expected manifest fields without rewriting files implicitly.

### Requirement: Snapshot docs publication workflow
r[snapshot_docs.publication] The system SHOULD document the maintainer workflow for regenerating, reviewing, and verifying visual snapshot documentation.

#### Scenario: Maintainer reviews snapshot changes
r[snapshot_docs.publication.scenario]
- GIVEN a maintainer intentionally updates component visuals or fixture metadata
- WHEN they regenerate snapshot docs
- THEN the documented workflow explains which manifests, artifacts, hashes, and generated pages must be reviewed before committing.

### Requirement: Parity manifest gate
r[snapshot_docs.parity_manifest_gate] The system SHALL verify that every fixture in the parity baseline has generated documentation and snapshot manifest entries for each supported renderer, including BLAKE3 artifact hashes and deterministic diagnostics for missing or stale evidence.

#### Scenario: Supported parity row has evidence
r[snapshot_docs.parity_manifest_gate.scenario]
- GIVEN a parity baseline row marks a fixture as supported by a renderer
- WHEN snapshot documentation validation runs
- THEN the validator requires a generated component page and a matching snapshot manifest entry with a fresh BLAKE3 artifact hash for that renderer.

### Requirement: Real artifact baselines
r[snapshot_docs.real_artifact_baselines] The system MUST publish checked-in snapshot artifacts for the `dialog.basic`, `chrome.shell`, and `theme.tokens` fixtures for every supported renderer in the shared snapshot baseline, with BLAKE3 hashes computed from the exact checked-in artifact bytes.

#### Scenario: Baseline artifacts validate against manifest hashes
r[snapshot_docs.real_artifact_baselines.scenario]
- GIVEN the checked-in shared snapshot baseline artifacts exist under `docs/generated/snapshots/`
- WHEN snapshot validation compares the manifest to the artifact bytes
- THEN `dialog.basic`, `chrome.shell`, and `theme.tokens` have fresh `subwayrat-typst` and `meteorite-dom` evidence entries with matching BLAKE3 hashes.

### Requirement: Generated manifest publication
r[snapshot_docs.generated_manifest_publication] The system SHALL publish generated documentation evidence from the snapshot manifest, including a manifest table and component pages that cite renderer labels, artifact paths, logical sizes, generator metadata, source fixture references, and BLAKE3 hashes.

#### Scenario: Generated docs cite real snapshot evidence
r[snapshot_docs.generated_manifest_publication.scenario]
- GIVEN the shared snapshot manifest is regenerated
- WHEN documentation evidence is reviewed
- THEN the checked-in generated docs list the real artifact paths and BLAKE3 hashes instead of placeholder evidence strings.

### Requirement: Registered evidence adapter mapping

r[snapshot_docs.evidence_adapter_registry] Snapshot manifests and parity evidence gates MUST resolve supported evidence adapters and family/target mappings through the renderer target registry, and MUST distinguish visual renderer output from semantic or route-summary evidence.

#### Scenario: Wrong or unknown adapter fails validation

r[snapshot_docs.evidence_adapter_registry.scenario]
- GIVEN a manifest uses an unknown adapter, maps an adapter to the wrong target, duplicates a required evidence role, or supplies semantic projection bytes where visual renderer evidence is required
- WHEN snapshot validation runs
- THEN it MUST reject the entry with deterministic diagnostics while preserving accepted artifact bytes and hashes.

### Requirement: Truthful Iced evidence roles

r[snapshot_docs.iced_pilot_evidence] Iced evidence MUST register compile, pure replay, semantic projection, native render smoke, and visual snapshot as distinct roles, and a role MAY be marked complete only by an artifact or receipt produced through its approved adapter path.

#### Scenario: Semantic output cannot satisfy visual evidence

r[snapshot_docs.iced_pilot_evidence.scenario]
- GIVEN the Iced adapter produces deterministic semantic projection bytes and a separate offscreen visual capture bound to its exact target
- WHEN snapshot documentation status is evaluated
- THEN semantic projection MAY be complete with its own hash, visual snapshot MAY be complete only from the capture produced through the visual adapter and MUST remain pending or unsupported with a reason on every other target, native smoke MUST be evaluated from its separate receipt, and semantic bytes relabeled as visual MUST be rejected.
