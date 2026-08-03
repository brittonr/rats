> Gate outcome: code generation was rejected at Phase 1. Checked items in later phases record evaluated, intentionally unactivated obligations under `rats_component_ir.alternatives.scenario`; no placeholder schema, IR, emitter, manifest, or generated module was created.

## Phase 1: Baseline and approach gate

- [x] [serial] r[rats_component_ir.inventory] Inventory shared contract, adapter, view, lifecycle, input, semantics, theme, slot, evidence, and divergence ownership for the current tabs paths in Ratcore, Subwayrat, Meteorite, and Iced and record a maintained duplication baseline.
- [x] [parallel] r[rats_component_ir.inventory.scenario] Reject duplicate/missing inventory rows, unowned behavior, renderer leaves classified as generation candidates without reasons, Iced classified as maintained, and baseline counts that mix generated output with deleted handwritten duplication.
- [x] [serial] r[rats_component_ir.alternatives] Compare ordinary helper functions, generic wrappers, declarative macros, and checked code generation against the same tabs responsibilities, dependency direction, diagnostics, API compatibility, and review cost.
- [x] [parallel] r[rats_component_ir.alternatives.scenario] Prove the selected codegen slice removes meaningful target repetition; otherwise record a localize/reject outcome without introducing placeholder IR or generated modules.

## Phase 2: Versioned IR and validation

- [x] [serial] r[rats_component_ir.schema] Define `rats.component-ir/v1` raw JSON input and immutable typed IR for component/contract identities, allowlisted symbols, named parts, states, collections, actions, relations, slots, theme roles, normalized inputs, targets, capabilities, and artifacts.
- [x] [parallel] r[rats_component_ir.schema.scenario] Add positive tabs source plus negative unknown-version/field/symbol/target, duplicate identity, dangling relation, missing slot, excessive-size, unsupported-claim, missing-reason, and experimental-lifecycle cases.
- [x] [serial] r[rats_component_ir.validation] Implement parse diagnostics, canonical source identity, complete validation before IR construction, closed symbol resolution, string escaping, and atomic rejection without arbitrary code or property escape hatches.
- [x] [parallel] r[rats_component_ir.validation.scenario] Reject embedded Rust/RSX/CSS/shell snippets, malformed text, unknown imports/paths/callbacks, invalid capability combinations, and partial output from any invalid source.
- [x] [serial] r[rats_component_ir.boundary] Create the non-published tooling boundary for parser, validator, manifest, and emitters while keeping Ratcore and runtime component crates independent from generator/parser/filesystem/process/framework coupling.
- [x] [parallel] r[rats_component_ir.boundary.scenario] Prove Ratcore behavior still executes and renderer packages still build from checked source without running or depending on the generator.

## Phase 3: Deterministic target generation

- [x] [serial] r[rats_component_ir.emitters] Implement explicit Subwayrat, Meteorite, and experimental Iced emitters with target-owned names, closed normalized input mappings, capability validation, and no automatic opt-in for newly registered renderers.
- [x] [parallel] r[rats_component_ir.emitters.scenario] Reject unknown/out-of-scope targets, missing required mappings, unsupported operations marked supported, target collisions, and experimental Iced output declared maintained or visual.
- [x] [serial] r[rats_component_ir.determinism] Make generation byte-deterministic, environment-independent, staged, and path-safe across equivalent source ordering, repeated runs, and different checkout paths.
- [x] [parallel] r[rats_component_ir.determinism.scenario] Test network/time/random/locale/host independence, path traversal, absolute paths, symlink escape, output collisions, unordered traversal, and all-or-nothing rollback on failure.
- [x] [serial] r[rats_component_ir.artifacts] Check in generated headers and a manifest containing source hash, schema/generator version, target, output path/hash, and complete declared output membership; add explicit generate and non-mutating check commands.
- [x] [parallel] r[rats_component_ir.artifacts.scenario] Reject stale, missing, extra, edited, duplicated, undeclared, or handwritten-destination artifacts and prove normal Cargo builds never generate or modify workspace files.

## Phase 4: Tabs pilot and evidence

- [x] [serial] r[rats_component_ir.tabs_pilot] Generate Subwayrat and Meteorite tabs adapters/bindings plus an isolated Iced pilot binding from one accepted tabs source while reusing the existing Ratcore model, reducer, projection, semantics, and diagnostics.
- [x] [parallel] r[rats_component_ir.tabs_pilot.scenario] Exercise horizontal/vertical keys, manual/automatic activation, pointer activation, controlled selection commit, catalog replacement, disabled/hidden entries, rejected identities, and unsupported Iced behavior across generated bindings.
- [x] [serial] r[rats_component_ir.compatibility] Preserve established public tabs entrypoints, transition ordering, accepted/preserved state, semantic projection, diagnostics, adapter receipt, and renderer-owned view/content behavior or provide an explicitly reviewed compatibility layer.
- [x] [parallel] r[rats_component_ir.compatibility.scenario] Compare pre-pilot and generated behavior/API evidence and reject codegen as justification for changing selection authority, physical focus, rendering, layout, styling, or caller slot ownership.
- [x] [serial] r[rats_component_ir.downstream_authority] Validate that generated bindings preserve caller-owned identities/generations only through explicit inputs/intents and contain no durable allocation, protocol/storage DTO, authorization, external handler selection, or effect execution; record current downstream API consumers without making them generator targets.
- [x] [parallel] r[rats_component_ir.downstream_authority.scenario] Prove a Tile-shaped caller can adapt its own view/action identities at the frontend edge while generated code neither imports Tile nor mutates/persists/routes Tile state, and classify any optional downstream compile result separately from semantic evidence.
- [x] [serial] r[rats_component_ir.evidence] Publish separate source/manifest, compile, semantic adapter, renderer runtime, visual, physical-focus, and accessibility evidence statuses for each target.
- [x] [parallel] r[rats_component_ir.evidence.scenario] Prove canonical/generated hashes do not satisfy semantic or visual roles, compile does not satisfy runtime behavior, and experimental Iced evidence does not complete maintained renderer scopes.

## Phase 5: Closeout and verification

- [x] [serial] r[rats_component_ir.promotion_gate] Measure handwritten duplication removed, retained local code, IR/tool/generated cost, target exceptions, dependencies, check duration, diagnostics, and review quality and record promote, retain-experimental, localize, or reject.
- [x] [parallel] r[rats_component_ir.promotion_gate.scenario] Require a separate named second-family Cairn before stabilizing the IR/DSL or migrating command palette/chrome, and reject tabs success as authorization for overlays, editors, collections, or paint generation.
- [x] [serial] r[rats_component_ir.verification] Publish `docs/rats-component-ir.md`, source/manifest receipts, baseline/closeout metrics, dependency evidence, and exact focused formatting, generation-check, package, workspace, quality, and Cairn command results.
- [x] [parallel] r[rats_component_ir.verification.scenario] Verify no stale artifacts, unapproved APIs/dependencies, build-time mutation, renderer-scope promotion, downstream authority leak, hidden unsupported behavior, or universal rendering claim remains at closeout.
