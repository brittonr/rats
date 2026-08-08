# Arlan Vault Showcase Parity Specification

## Purpose

Defines complete fixture registration, renderer-honest showcase surfaces, and
evidence-grade closeout for all 39 Arlan Vault ports.

## ADDED Requirements

### Requirement: Complete Vault fixture catalog

r[arlan_vault_showcase.catalog] The existing shared showcase catalog MUST contain exactly one stable `vault.<slug>` fixture for every reviewed reference-manifest entry, joined to its accepted port batch, Rust implementation receipt, source/notice mapping, renderer scope, defining behavior, controls, support facts, and evidence links.

#### Scenario: Catalog joins fail closed

r[arlan_vault_showcase.catalog.scenario]
- GIVEN a reference, port, implementation, attribution, renderer-scope, fixture, or evidence row is missing, duplicate, unknown, stale, or contradictory
- WHEN the Vault fixture catalog validates
- THEN it MUST return deterministic diagnostics naming the slug and join and MUST NOT silently omit the entry or report 39-port completion.

### Requirement: Vault edge and fallback states

r[arlan_vault_showcase.states] Every Vault fixture MUST include its defining normal state and MUST declare applicable reduced-motion/static, missing-resource, capability-denied, malformed/oversized, and unsupported-renderer states with bounded inputs, expected diagnostics, visibility, and next actions.

#### Scenario: Unsupported state remains visible

r[arlan_vault_showcase.states.scenario]
- GIVEN a shader, media resource, exact pixel operation, interaction, or terminal capability is unavailable
- WHEN coverage and showcases are built
- THEN the fixture MUST remain visible with its fallback or unsupported reason and MUST NOT disappear or be represented by a successful unrelated state.

### Requirement: Renderer-owned Vault showcase surfaces

r[arlan_vault_showcase.surfaces] `rat-showcase` and `met-showcase` SHALL render the same validated fixture identities, labels, controls, state names, attribution, support grades, diagnostics, and evidence links through renderer-owned presentation; Ratzilla MAY deliver the Ratatui surface but MUST remain the same graphics projection for parity counting.

#### Scenario: Shared facts do not require shared pixels

r[arlan_vault_showcase.surfaces.scenario]
- GIVEN a fixture is exact in Meteorite and approximated, static-only, or unsupported in Subwayrat
- WHEN both surfaces display it
- THEN shared semantic facts MUST agree, renderer divergence MUST remain visible, and neither surface MUST claim pixel-identical or independent-adapter parity.

### Requirement: Vault accessibility and lifecycle

r[arlan_vault_showcase.accessibility] Showcase ports MUST expose concise effect descriptions, labelled controls, focus/keyboard paths for meaningful interaction, reduced-motion/static decisions, decorative semantic treatment, and lifecycle cleanup; hidden or inactive cards MUST NOT retain unnecessary animation, media, pointer capture, observers, or graphics resources.

#### Scenario: Hidden gallery item is quiescent

r[arlan_vault_showcase.accessibility.scenario]
- GIVEN a Vault item is hidden, unmounted, reduced to static output, or loses its renderer capability
- WHEN the showcase updates
- THEN active scheduling and renderer resources MUST be stopped/released as applicable while semantic state, diagnostics, and fallback descriptions remain coherent.

### Requirement: Evidence-grade Vault parity

r[arlan_vault_showcase.evidence] Support rows MUST bind fixture/state, exact target and adapter, source/build/command/profile hashes, artifact paths and BLAKE3 hashes, evidence grade, divergence, and next action; semantic, compile, snapshot, mounted runtime, screenshot, and platform/GPU evidence MUST remain non-promoting grades.

#### Scenario: Stale or weaker evidence cannot complete a cell

r[arlan_vault_showcase.evidence.scenario]
- GIVEN a receipt is stale, targets another adapter/profile/GPU, is only compile/snapshot/screenshot evidence, or covers a terminal approximation
- WHEN an exact runtime/visual cell is evaluated
- THEN completion MUST fail and the weaker evidence MAY remain visible only at its actual grade.

### Requirement: Representative mounted runtime coverage

r[arlan_vault_showcase.runtime] The closeout suite SHALL include fresh direct receipts for representative terminal-cell, Canvas, CSS/SVG, WebGL multipass/context-loss, media-denial, pointer/keyboard, reduced-motion, missing-resource, and teardown paths; an individual port MAY claim runtime only when its exact path is covered by a matching direct receipt or parameterized harness case.

#### Scenario: Representative suite does not overgeneralize

r[arlan_vault_showcase.runtime.scenario]
- GIVEN one effect from a mechanism family passes a mounted test
- WHEN another effect's support is summarized
- THEN the second effect MUST remain at its own evidenced grade unless the receipt explicitly identifies and exercises its exact adapter/fixture path.

### Requirement: Vault port documentation

r[arlan_vault_showcase.docs] Generated documentation MUST publish all 39 rows, source attribution and notice dispositions, renderer support/divergence, accessibility and motion behavior, resource requirements, evidence links and grades, launch/validation commands, and explicit non-claims.

#### Scenario: Documentation is generated from accepted facts

r[arlan_vault_showcase.docs.scenario]
- GIVEN port status, source mapping, or evidence changes
- WHEN docs freshness is checked
- THEN stale hand-edited output MUST fail and regenerated docs MUST derive from the validated catalog rather than a separate completion list.

### Requirement: Vault program verification

r[arlan_vault_showcase.verification] An all-ports completion claim MUST require validated results from the catalog and all three implementation batches, exact 39-entry fixture coverage, focused package/web/runtime checks, artifact freshness, authority/dependency/accessibility/hygiene/quality checks, and Cairn gates, without weakening any existing workspace policy.

#### Scenario: Partial batch blocks program completion

r[arlan_vault_showcase.verification.scenario]
- GIVEN any exact slug, batch requirement, fixture join, renderer support reason, attribution obligation, validation profile, or required gate is incomplete or blocked
- WHEN program closeout runs
- THEN the program MUST remain incomplete and report the blocker without marking unrelated completed ports failed or promoting their evidence.
