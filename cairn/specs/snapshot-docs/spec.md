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
