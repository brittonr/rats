# Rats component IR codegen pilot

## Decision

**Reject a tabs-only code generator and retain the existing handwritten adapters.** The mandatory alternatives gate stopped the pilot before schema, validated IR, emitter, manifest, or generated module creation. This is the fail-closed outcome required when simpler ordinary Rust or no new abstraction has lower authority and maintenance cost than checked code generation.

The maximum measured equivalent seam is 52 lines per maintained target. It consists mostly of one-line delegation to the already shared `TabsState`, `project_tabs`, `reduce_tabs`, and fixture APIs. A production generator would require a versioned parser boundary, closed validation, three emitters, path-safe atomic filesystem logic, canonical hashing, manifest lifecycle, malformed corpus, generated modules, target configuration, and ongoing framework maintenance—well over 1,000 lines before removing 104 equivalent maintained lines. Iced has no tabs binding or named maintained consumer, so generating an experimental third artifact would manufacture maintenance rather than remove it.

No `rats.component-ir/v1` source, `rats-codegen` package, runtime API, generated header, manifest, build script, proc macro, parser dependency, or generated target module is introduced.

## Baseline and ownership inventory

`docs/generated/component-ir-pilot/inventory.tsv` classifies every relevant layer:

- Ratcore remains the sole source for accepted tabs model construction, reduction, projection, semantics and diagnostics.
- Subwayrat and Meteorite state wrappers are possible generation candidates, but their bodies are already thin delegations.
- Physical key vocabularies/normalization, pointer hit testing, lifecycle, focus, layout, cells/RSX, style and caller content are renderer-owned leaves.
- Adapter receipts combine a Ratcore fixture with one target normalization and remain evidence adapters.
- When this evaluation ran, Iced was experimental and had no tabs adapter evidence. The later promotion added a hand-written tabs adapter in `iced-widgets`; it is not generated, and the checked inventory keeps its evaluation-time classification.
- Application identities, revisions, capabilities, authorization, persistence and effects remain downstream-owned.

Every row names one authority, path, evidence role, divergence and disposition. The checked inventory classifies Iced as experimental, its state when this evaluation ran, and renderer leaves are not counted as generic removable boilerplate.

`docs/generated/component-ir-pilot/duplication-baseline.tsv` records the pre-pilot line measurement by responsibility. The full adapter files are 123 Subwayrat lines and 128 Meteorite lines. Only 52 lines in each are structurally equivalent after excluding target documentation, physical vocabulary and renderer ownership; normalization and receipt wiring are included in that maximum even though they intentionally preserve target identity.

## Alternatives gate

The checked comparison is `docs/generated/component-ir-pilot/alternatives.tsv`.

- **Ordinary helper:** If repetition grows, a small typed Ratcore helper could remove the common transition calls while retaining direct compiler diagnostics and target-local names. Current `TabsState` and reducer functions already provide most of this value.
- **Generic wrapper:** It can remove some state-wrapper lines but would add a public generic seam and obscure renderer vocabulary for little net reduction.
- **Declarative macro:** Configuration and expansion diagnostics cost nearly as much as these adapters and still requires ownership decisions in each crate.
- **Checked codegen:** It can emit all 52 equivalent lines but creates the largest schema/tool/artifact authority and three target maintenance obligations.
- **Handwritten adapters:** Adds no authority or dependency, preserves idiomatic target names and is selected.

This is not a claim that code generation can never be useful. Revisit only in a separate Cairn when there is a named product consumer, a second named component family with the same bounded adapter vocabulary, and at least 150 measured equivalent maintained lines across the candidate seam. The follow-up must repeat the helper/generic/macro comparison before defining a source format.

## Conditional requirements not activated

The schema, validation, boundary, emitter, determinism, artifact and generated-tabs requirements describe obligations **if code generation passes the alternatives gate**. Because it did not, creating placeholder JSON, an unused typed IR, dummy emitters, an Iced binding, or generated files merely to make those sections appear implemented would violate `rats_component_ir.alternatives.scenario`.

The boundary profile instead proves absence of:

- a workspace package or dependency named `rats-codegen`;
- `rats.component-ir/v1` source or generated manifest;
- generated tabs modules or generated-file headers;
- target `build.rs`, proc-macro or runtime generator imports;
- Ratcore parser/serialization/filesystem/process/framework additions;
- Tile imports, generated protocol/storage DTOs, external authorization or effect code.

Normal Ratcore and renderer packages continue to compile and test from ordinary checked source without a generator.

## Compatibility and semantic evidence

No tabs source changed during this evaluation. The decision receipt pins the exact two adapter hashes. Existing headless-component validation continues to exercise horizontal/vertical navigation, activation policies, pointer activation, controlled commit, catalog replacement, disabled/hidden items, invalid identities, semantics, diagnostics and byte-identical maintained adapter receipts. Renderer-owned views continue consuming `TabsProjection` unchanged.

`docs/generated/component-ir-pilot/evidence-matrix.tsv` keeps evidence roles separate. Source/manifest freshness is “not created by reject gate,” package compilation remains compile evidence, adapter receipts remain semantic evidence, and runtime/visual/physical-focus/platform-accessibility statuses are not promoted. Existing Iced compile/native evidence does not become tabs or maintained-renderer evidence.

Canonical hashes in the decision receipt prove only the evaluation artifacts and unchanged adapter sources; they do not prove generated behavior because no generated behavior exists.

## Downstream authority

The selected outcome adds no downstream target. A Tile-shaped caller may continue adapting its own IDs and current state to the public tabs APIs at its frontend edge. Ratcore and the adapters do not allocate Tile objects, persist revisions, select handlers, poll private state, authorize commands or execute effects. Tile remains responsible for canonical resource/view/action IDs, revisions, focus/input/capture policy, persistence and daemon commands.

Optional downstream compilation remains separate compatibility evidence and is not required to justify a generator rejection. No Tile checkout or dependency is used here.

## Closeout evidence

The focused profile passes 15 Ratcore shared-behavior tests, three Subwayrat adapter tests, three Meteorite adapter tests, semantic receipt/boundary checks, exact source hashes/line counts, metadata and absence rails. Root metadata, hygiene and the updated maintained `all` aggregate pass. Strict Cairn validation reports all 28 evaluated tasks complete with no issues or findings.

The fail-closed workspace quality run retains the existing stable IDs absent from `tools/octet-baseline-stable-ids.txt`; it names no component-IR evaluation path. No baseline, lint, dependency, runtime source or public API changed.

The accepted evaluation requirements are `.cairn/specs/rats-component-ir/spec.md`; completed planning and gate evidence is archived under `.cairn/archive/2026-08-02-pilot-rats-component-ir-codegen/`.

## Validation

```bash
./tools/check-workspace.sh component-ir-pilot
```

The profile validates TSV shape/owners/counts, exact adapter line counts and hashes, decision freshness, absent generator/schema/generated/build-time surfaces, runtime dependency boundaries, existing tabs profiles, metadata and non-mutation. It is evaluation-only and included in maintained `all` because it requires no external infrastructure.

Passing this profile proves the bounded alternatives decision and unchanged checked tabs behavior. It does not prove a component IR, generation determinism, emitted code, new renderer runtime, visual output, physical focus, native accessibility, downstream compatibility or universal component reuse.
