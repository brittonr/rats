# Renderer Target Policy Specification Delta

## Purpose

Keeps the renderer policy truthful after the Iced family, target, and evidence adapters are promoted to Maintained and join the default scopes.

## MODIFIED Requirements

### Requirement: Explicit renderer requirement scopes

r[renderer_target_policy.scopes] Generic parity, fixture, evidence, and specialized capability validators MUST resolve an explicit ordered scope of required renderer families or targets instead of relying on scattered literal lists.

#### Scenario: Scope requires only relevant renderers

r[renderer_target_policy.scopes.scenario]
- GIVEN a general family matrix, an Iced target scope, and a specialized Ratzilla embedding matrix
- WHEN each resolves its renderer scope
- THEN the general matrix MUST require the Subwayrat, Meteorite, and Iced families in that order, the Iced target scope MUST require the maintained `iced-native` target, and the embedding matrix MUST retain only its semantically relevant concrete targets.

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
