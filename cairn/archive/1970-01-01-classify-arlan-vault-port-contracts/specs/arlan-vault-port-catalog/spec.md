# Arlan Vault Port Catalog Specification

## Purpose

Defines the complete, attributed, bounded, renderer-honest program contract for
porting the 39-entry Arlan Vault reference snapshot into Rats-owned Rust code.

## ADDED Requirements

### Requirement: Immutable reference snapshot validation

r[arlan_vault_port_catalog.snapshot] The port program MUST validate the checked-in Arlan Vault manifest, entry/source counts, per-file checksums, source URLs, license indication, and non-vendored asset inventory before using the snapshot, and MUST fail on drift rather than silently refreshing reference or generated files.

#### Scenario: Changed reference bytes stop a port

r[arlan_vault_port_catalog.snapshot.scenario]
- GIVEN an extracted prompt, source file, manifest row, or checksum differs from the reviewed snapshot
- WHEN the port catalog is generated or validated
- THEN validation MUST fail with the affected slug/path and MUST NOT update a Rust target, attribution record, support status, or evidence claim.

### Requirement: Complete and exclusive port roster

r[arlan_vault_port_catalog.roster] The catalog MUST assign every manifest slug exactly once to the reviewed raster-field, material/shader, or interactive-component batch with a stable port ID and no implicit catch-all.

#### Scenario: Roster drift remains visible

r[arlan_vault_port_catalog.roster.scenario]
- GIVEN a slug is missing, duplicated, unknown, assigned to two batches, or newly appears upstream
- WHEN catalog validation runs
- THEN it MUST return a deterministic diagnostic naming the slug and conflict and MUST NOT report complete inventory coverage.

### Requirement: Bounded effect-port ownership contract

r[arlan_vault_port_catalog.contract] Every port row MUST name finite semantic inputs and state, explicit elapsed-time and entropy inputs, logical interactions, resource and capability facts, reduced-motion behavior, renderer degradation, authority owner, and required evidence; Ratcore MUST contain only pure bounded semantics and renderer/application shells MUST own measurement, paint, resources, scheduling, and effects.

#### Scenario: Ambient renderer authority cannot enter Ratcore

r[arlan_vault_port_catalog.contract.scenario]
- GIVEN a proposed shared model reads a clock or RNG, acquires media, shapes text, accesses DOM/Canvas/WebGL/CSS/SVG/Ratatui/terminal state, performs I/O, stores a renderer handle, or executes an application effect
- WHEN the row or dependency boundary is validated
- THEN it MUST be rejected before implementation and the relevant renderer or application owner MUST be named.

### Requirement: Scene-intent defer boundary

r[arlan_vault_port_catalog.scene_boundary] Vault ports MUST use effect-specific semantic models and immutable projections and MUST NOT introduce a production generic scene IR, unrestricted drawing command list, arbitrary properties, renderer escape hatch, or mutable graphics source of truth under this program.

#### Scenario: Port demand does not bypass scene promotion

r[arlan_vault_port_catalog.scene_boundary.scenario]
- GIVEN two adapters could draw similar rectangles, paths, or particles
- WHEN a shared representation is proposed
- THEN only the bounded effect-specific semantics MAY be accepted, while a general scene API MUST remain deferred until a separate Cairn satisfies the existing two-maintained-consumer promotion gate.

### Requirement: Source adoption and asset-rights record

r[arlan_vault_port_catalog.source_adoption] Every used reference region MUST record its checked-in path/checksum, upstream URL, adaptation class, target path, and notice disposition; substantially copied or translated source MUST retain the MIT notice, while media/font/image/audio/video/model rights MUST remain separate and unknown unless independently verified.

#### Scenario: Source and asset rights are not conflated

r[arlan_vault_port_catalog.source_adoption.scenario]
- GIVEN a port translates MIT-labelled source that references a non-vendored asset
- WHEN adoption evidence is generated
- THEN the source translation and its notice MAY be accepted, but the asset MUST remain unavailable or caller-supplied until its own provenance and authorization are recorded.

### Requirement: Evidence-grade support states

r[arlan_vault_port_catalog.evidence] Port status MUST distinguish unsupported, approximated, semantic-only, compile-only, deterministic snapshot, and direct runtime evidence for each exact renderer target, and Ratzilla-through-Ratatui MUST NOT count as an independent graphics adapter.

#### Scenario: Approximation cannot become exact support

r[arlan_vault_port_catalog.evidence.scenario]
- GIVEN a terminal cell adapter approximates a browser shader or a canonical hash exists without a mounted runtime
- WHEN support is summarized
- THEN the row MUST retain its approximation or semantic evidence grade and MUST NOT claim pixel parity, browser runtime, GPU execution, or a second independent renderer.

### Requirement: Catalog verification

r[arlan_vault_port_catalog.verification] The change MUST publish the port plan, generated roster/source/ownership/evidence tables, malformed fixtures, dependency-direction checks, focused profile results, and Cairn gate results before an implementation batch starts.

#### Scenario: Implementation starts from a validated contract

r[arlan_vault_port_catalog.verification.scenario]
- GIVEN a dependent implementation change is selected
- WHEN its first port task runs
- THEN the exact slug, source mapping, owners, limits, fallbacks, target scopes, and evidence obligations MUST already validate in the accepted catalog.
