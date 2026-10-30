# Renderer Target Policy Specification

## Purpose

Defines the `renderer-target-policy` capability.

## Requirements

### Requirement: Renderer identity taxonomy

r[renderer_target_policy.taxonomy] Renderer component families, concrete runtime targets, and evidence adapters MUST use distinct identity domains, and every hardcoded renderer label or required-renderer list MUST be classified by the domain and validation scope it represents.

#### Scenario: Equal text does not erase renderer roles

r[renderer_target_policy.taxonomy.scenario]
- GIVEN a concrete target and evidence adapter use the same label text
- WHEN renderer metadata is validated or projected
- THEN each value MUST retain its target or adapter identity, MUST NOT satisfy a field from the other domain implicitly, and ambiguous legacy labels MUST have an explicit compatibility mapping.

### Requirement: Pure renderer registry

r[renderer_target_policy.catalog] Ratcore MUST provide a deterministic renderer registry containing renderer families, targets, target-to-family parents, evidence adapters, adapter-to-target mappings, lifecycle state, labels, and replacement or retirement reasons where applicable.

#### Scenario: Invalid registry relationship fails closed

r[renderer_target_policy.catalog.scenario]
- GIVEN registry data has empty or duplicate IDs, an unknown parent, a mismatched adapter target, a retired entry without a reason, or an unregistered reference
- WHEN registry validation runs
- THEN it MUST return stable diagnostics naming the identity domain, subject, and invalid relationship without partially accepting the registry.

### Requirement: Explicit renderer requirement scopes

r[renderer_target_policy.scopes] Generic parity, fixture, evidence, and specialized capability validators MUST resolve an explicit ordered scope of required renderer families or targets instead of relying on scattered literal lists.

#### Scenario: Scope requires only relevant renderers

r[renderer_target_policy.scopes.scenario]
- GIVEN a general family matrix, an Iced target scope, and a specialized Ratzilla embedding matrix
- WHEN each resolves its renderer scope
- THEN the general matrix MUST require the Subwayrat, Meteorite, and Iced families in that order, the Iced target scope MUST require the maintained `iced-native` target, and the embedding matrix MUST retain only its semantically relevant concrete targets.

### Requirement: Renderer policy diagnostics

r[renderer_target_policy.validation] Renderer policy validation MUST reject duplicate, unknown, missing, wrong-kind, retired, or out-of-scope renderer cells and MUST preserve evidence, unsupported-reason, and next-action requirements of the consuming matrix.

#### Scenario: Experimental evidence cannot satisfy maintained parity

r[renderer_target_policy.validation.scenario]
- GIVEN an experimental target has compile or replay evidence but is not a maintained member of the global parity scope
- WHEN global completion is evaluated
- THEN the experimental evidence MUST remain visible in its pilot scope and MUST NOT satisfy, broaden, or weaken the maintained completion claim.

### Requirement: Specialized renderer matrix preservation

r[renderer_target_policy.specialized_matrices] Registering a renderer target MUST NOT automatically add it to specialized browser, embedding, pointer, platform, or backend matrices; each specialized matrix MUST name and validate the concrete targets relevant to its capability.

#### Scenario: Unrelated target does not create meaningless cells

r[renderer_target_policy.specialized_matrices.scenario]
- GIVEN an experimental native target is registered and a matrix describes Meteorite-hosted Ratzilla embedding
- WHEN the specialized matrix is validated
- THEN its existing required surface columns MUST remain unchanged unless a focused specification explicitly adds the native target.

### Requirement: Renderer policy compatibility

r[renderer_target_policy.compatibility] The default maintained scopes and evidence mappings MUST preserve existing Subwayrat/Meteorite labels, support facts, generated paths, artifact bytes, dimensions, generator metadata, and BLAKE3 hashes unless an intentional migration is separately documented, and a default scope MAY gain a maintained family or evidence adapter only through such a documented migration that leaves every Subwayrat and Meteorite fact, path, byte, dimension, generator label, and digest unchanged.

#### Scenario: Default policy is byte-compatible

r[renderer_target_policy.compatibility.scenario]
- GIVEN current feature parity, fixture parity, and shared snapshot baselines validate before policy migration
- WHEN the same data is validated through the default registry scopes
- THEN semantic results and checked-in generated artifact bytes and hashes MUST remain unchanged or the change MUST name and justify each migration.

#### Scenario: A promoted family extends the baseline additively

r[renderer_target_policy.compatibility.promotion]
- GIVEN a family is promoted to Maintained and added to the default parity, fixture, and visual scopes
- WHEN the shared baselines are regenerated and validated
- THEN every added row, cell, manifest entry, and artifact MUST be additive, the Subwayrat and Meteorite output MUST be byte-identical to its pre-promotion digests, and a row whose new-family cell is missing, complete without evidence, unsupported without a reason, or partial or missing without a next action MUST fail with a stable diagnostic naming the row and the family.

### Requirement: Renderer-free policy boundary

r[renderer_target_policy.boundary] Renderer registries, requirement scopes, lifecycle rules, evidence mappings, and validators in Ratcore MUST remain pure in-memory data and MUST NOT depend on renderer frameworks, runtime handles, graphics/windowing APIs, DOM or terminal types, I/O, clocks, environment state, or executors.

#### Scenario: Policy validates without a renderer

r[renderer_target_policy.boundary.scenario]
- GIVEN built-in and malformed renderer policies are constructed in a Ratcore test
- WHEN registry, scope, and mapping validation runs
- THEN all outcomes MUST be deterministic without initializing Ratatui, Ratzilla, Dioxus, Iced, a browser, a terminal, a window, or a graphics backend.

### Requirement: Renderer policy verification

r[renderer_target_policy.verification] Policy adoption MUST publish inventory, malformed-policy, default compatibility, specialized-scope, dependency-direction, generated-evidence, focused package, lint, and Cairn evidence before another renderer relies on the registry.

#### Scenario: Verification proves extension without weakened evidence

r[renderer_target_policy.verification.scenario]
- GIVEN generic consumers have migrated to scopes and specialized matrices retain explicit columns
- WHEN closeout validation runs
- THEN evidence MUST show a third experimental renderer can be represented, existing maintained baselines remain stable, malformed declarations fail closed, and no renderer dependency entered Ratcore.
