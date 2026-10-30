# Rats Component IR Codegen Pilot Specification

## Purpose

Defines a bounded, deterministic pilot for generating cross-renderer semantic adapter code from a versioned Rats component IR while preserving Ratcore behavior authority and renderer-owned lifecycle, input, layout, rendering, focus, effects, and caller content.

## Requirements

### Requirement: Component generation inventory

r[rats_component_ir.inventory] The pilot MUST inventory the current Ratcore, Subwayrat, Meteorite, and Iced tabs paths by semantic source, generation candidate, renderer-owned leaf, caller-owned slot, lifecycle/input boundary, evidence owner, and intentional divergence and MUST record a measurable maintained handwritten duplication baseline before generation replaces code.

#### Scenario: Inventory does not classify renderer work as generic boilerplate

r[rats_component_ir.inventory.scenario]
- GIVEN tabs behavior and views span shared and renderer packages
- WHEN the generation inventory is validated
- THEN every responsibility MUST have one authority and evidence path, Iced MUST be recorded with the lifecycle it had when the inventory was taken, renderer event/layout/style/focus/content work MUST NOT be counted as removable shared duplication without justification, and baseline/generated/retained lines MUST remain separately reported.

### Requirement: Simpler-reuse alternatives gate

r[rats_component_ir.alternatives] The pilot MUST compare ordinary shared functions, generic wrappers, declarative macros, and checked code generation for the same tabs responsibilities, including dependency direction, target naming, diagnostics, API compatibility, artifact review, and maintenance cost.

#### Scenario: Codegen is not selected merely because it can emit Rust

r[rats_component_ir.alternatives.scenario]
- GIVEN a helper, generic, or macro removes the measured duplication with less configuration and equal boundaries
- WHEN the alternatives gate is decided
- THEN the change MUST localize or reject the generator slice and MUST NOT introduce placeholder IR, emitters, or checked generated files solely to complete the pilot.

### Requirement: Versioned component IR schema

r[rats_component_ir.schema] The pilot SHALL define raw `rats.component-ir/v1` JSON input and a distinct immutable validated IR covering bounded component and contract identities, allowlisted contract symbols, named parts, states, collections, actions, semantic relations, caller slots, semantic theme roles, normalized input bindings, explicit targets/lifecycle, capabilities/gaps, and declared generated artifacts.

#### Scenario: Malformed or incomplete declarations do not become IR

r[rats_component_ir.schema.scenario]
- GIVEN input has an unknown schema field/version/target/symbol, duplicate identity, dangling part/action/relation, missing slot, excessive bounded collection, contradictory capability, unsupported claim without reason/next action, or experimental target declared maintained
- WHEN parsing and schema validation run
- THEN deterministic source-located diagnostics MUST be returned and no accepted IR or generated output MUST be produced.

### Requirement: Closed and atomic IR validation

r[rats_component_ir.validation] The pilot MUST resolve contract and target references through generator-owned closed symbol tables, escape authored text as data, validate the complete source atomically, and prohibit arbitrary Rust, RSX, CSS, shell, import, callback, executor, token-stream, property-bag, or backend expression escape hatches.

#### Scenario: Source text cannot inject target code

r[rats_component_ir.validation.scenario]
- GIVEN authored input contains code-like snippets, unknown imports or paths, malformed strings, callbacks, shell text, backend properties, or one invalid target among valid targets
- WHEN validation or emission is requested
- THEN the request MUST fail before any output is replaced, MUST identify the rejected source subject, and MUST NOT pass authored bytes through as executable target source.

### Requirement: Tool-only dependency boundary

r[rats_component_ir.boundary] Parser, validator, canonical encoding, manifest, filesystem, and target-emitter behavior MUST remain in a non-published development tool boundary; Ratcore MUST NOT acquire codegen, parser, framework, filesystem, process, macro, or renderer dependencies, and runtime component packages MUST compile from checked Rust without generator execution.

#### Scenario: Runtime behavior does not require the generator

r[rats_component_ir.boundary.scenario]
- GIVEN generated artifacts are already checked in
- WHEN Ratcore, Subwayrat, Meteorite, or the isolated Iced package is built or tested without invoking the codegen tool
- THEN ordinary compilation and shared behavior MUST remain available, no build script or proc macro MAY mutate generated files, and no runtime package MAY depend on generator implementation types.

### Requirement: Explicit renderer emitters

r[rats_component_ir.emitters] V1 SHALL provide explicit emitters for Subwayrat, Meteorite, and Iced bindings, each labeled with its registered renderer lifecycle and each with closed normalized input mappings, target-owned naming, capability validation, and declared outputs; registering another renderer SHALL NOT opt it into generation automatically.

#### Scenario: Target support remains truthful

r[rats_component_ir.emitters.scenario]
- GIVEN a source requests an unknown or out-of-scope target, omits a required binding, marks an unsupported operation supported, collides with another output, or labels an Iced binding with a lifecycle or visual evidence role the registry does not grant
- WHEN target validation runs
- THEN generation MUST fail with deterministic diagnostics and MUST NOT modify renderer scopes, evidence roles, or artifacts.

### Requirement: Deterministic and path-safe generation

r[rats_component_ir.determinism] Generation MUST canonicalize semantic source independently of JSON object order and platform line endings, emit stable ordered bytes, stage and validate the complete output set before replacement, and avoid network, clock, randomness, locale, host-target, display, user configuration, absolute checkout path, and unordered filesystem input.

#### Scenario: Equivalent generation is byte-identical and atomic

r[rats_component_ir.determinism.scenario]
- GIVEN semantically equivalent source orderings, repeated runs, or different absolute checkout roots
- WHEN generation executes
- THEN declared output and manifest bytes MUST be identical; absolute/traversal/symlink-escaping/colliding destinations or any target failure MUST reject the whole operation and preserve every previously accepted artifact.

### Requirement: Checked generated artifact lifecycle

r[rats_component_ir.artifacts] Every generated file MUST carry source identity/hash, schema version, generator version, target identity, and do-not-edit metadata, and a checked manifest MUST bind the complete declared output set to repository-relative paths and byte hashes. Explicit generate and non-mutating check commands SHALL be available.

#### Scenario: Artifact drift fails closed

r[rats_component_ir.artifacts.scenario]
- GIVEN an artifact is missing, extra, stale, edited, duplicated, undeclared, points outside approved roots, or would overwrite a handwritten destination
- WHEN generation freshness is checked
- THEN validation MUST fail with the exact source/target/path reason, MUST NOT mutate the checkout in check mode, and normal Cargo builds MUST NOT regenerate or repair the artifact implicitly.

### Requirement: Generated tabs adapter pilot

r[rats_component_ir.tabs_pilot] One accepted tabs IR source MUST generate maintained Subwayrat and Meteorite adapter/binding modules and an isolated Iced binding while delegating accepted model construction, reduction, projection, semantics, and diagnostics to the existing Ratcore tabs contract.

#### Scenario: Equivalent semantic input converges across generated bindings

r[rats_component_ir.tabs_pilot.scenario]
- GIVEN equivalent tabs state and normalized horizontal/vertical navigation, manual/automatic activation, pointer activation, controlled selection commit, catalog replacement, disabled/hidden entries, or rejected identities
- WHEN generated target bindings process the inputs
- THEN maintained targets MUST agree on accepted state, typed outputs, semantics, and diagnostics, while unsupported Iced behavior MUST remain reasoned and renderer event objects, focus, layout, styles, and content MUST remain local.

### Requirement: Tabs compatibility preservation

r[rats_component_ir.compatibility] Generated maintained bindings MUST preserve established public tabs entrypoints or an explicitly reviewed compatibility layer, state authority, transition ordering, accepted/preserved outcomes, semantic projections, diagnostics, adapter receipts, and renderer-owned views and caller slots.

#### Scenario: Generator adoption does not redesign tabs

r[rats_component_ir.compatibility.scenario]
- GIVEN generated modules replace handwritten adapter duplication
- WHEN pre-pilot and generated API/behavior evidence is compared
- THEN selection ownership, focus semantics, projection identities, diagnostic behavior, receipt bytes, and caller content MUST remain compatible, and codegen MUST NOT justify moving physical focus, event lifecycle, rendering, layout, or style into shared/generated authority.

### Requirement: Downstream application authority preservation

r[rats_component_ir.downstream_authority] Generated bindings MUST remain component/frontend-edge adapters over caller-supplied accepted state, identities, generations, and capabilities and MUST NOT allocate durable application objects, define external protocol or storage authority, persist caller state, select external handlers, authorize commands, or execute application effects.

#### Scenario: Generated Rats binding cannot become Tile authority

r[rats_component_ir.downstream_authority.scenario]
- GIVEN a downstream Tile frontend owns canonical resource/view/action identities, revisions, focus/input/capture policy, persistence, and revision-fenced daemon commands
- WHEN it consumes a generated Rats component binding
- THEN adaptation MUST occur explicitly at the frontend edge, generated code MUST NOT import or redefine Tile core/protocol types, any output MUST remain a typed component intent requiring Tile translation and authorization, and optional downstream compilation MUST NOT be reported as Rats semantic or runtime proof.

### Requirement: Evidence-role separation

r[rats_component_ir.evidence] The pilot MUST report source/manifest freshness, compilation, semantic adapter behavior, renderer runtime, visual output, physical focus, and platform accessibility as separate evidence roles for each target.

#### Scenario: Generated bytes are not runtime or visual proof

r[rats_component_ir.evidence.scenario]
- GIVEN canonical IR and generated artifact hashes are fresh and generated packages compile
- WHEN renderer support is summarized
- THEN semantic behavior MUST still require adapter receipts, runtime/visual/focus/accessibility claims MUST retain their own evidence or unsupported status, and generated Iced artifacts MUST NOT complete an Iced cell without its own adapter receipts and evidence roles.

### Requirement: Measured promotion gate

r[rats_component_ir.promotion_gate] Closeout MUST record handwritten duplication removed, retained renderer code, IR/tool/generated cost, target exceptions, dependency and execution cost, diagnostic/review quality, API/behavior preservation, and one decision: promote a bounded follow-up, retain experimentally, localize through simpler reuse, or reject.

#### Scenario: Tabs cannot stabilize a universal DSL

r[rats_component_ir.promotion_gate.scenario]
- GIVEN the tabs generator and checks pass
- WHEN broader adoption is considered
- THEN a separate Cairn MUST name and justify a second component family before the IR or authoring format becomes stable/public, and tabs success MUST NOT authorize automatic migration of chrome, command palettes, overlays, editors, virtualized collections, or custom paint.

### Requirement: Component IR pilot verification

r[rats_component_ir.verification] Closeout MUST publish the accepted source/manifest evidence, baseline and outcome metrics, runtime and downstream-authority boundaries, target capability status, exact validation commands/results, unresolved risks, and selected promotion outcome in repository documentation.

#### Scenario: Closeout leaves no hidden generator authority

r[rats_component_ir.verification.scenario]
- GIVEN the pilot is ready to close
- WHEN formatting, deterministic generation checks, focused package tests, metadata, dependency boundaries, hygiene/quality, and Cairn gates run
- THEN no stale artifact, unapproved API/dependency, build-time mutation, renderer-scope promotion, hidden unsupported operation, or claim of universal rendering generation MAY remain undocumented or passing implicitly.
