## Context

The accepted Rats sharing seam is already layered:

1. Ratcore owns validated state, renderer-neutral messages, deterministic transitions, named-part projections, semantics, diagnostics, and evidence.
2. Renderer adapters normalize physical input and translate shared outputs inside framework lifecycles.
3. Renderer views own markup or cells, layout, measurement, styling, focus APIs, effects, and caller content.

The tabs pilot demonstrates both the opportunity and the boundary. `MeteoriteTabsAdapter` and `SubwayTabsAdapter` are structurally almost identical, while Meteorite's `SimpleTabs` RSX and Subwayrat's `ProjectedTabBar` are necessarily different. Iced has a bounded shared-semantic consumer but remains experimental. The code generator should remove the first kind of repetition without trying to erase the second.

## Decisions

### 1. Pilot semantic adapter generation, not universal UI generation

**Choice:** The pilot generates target binding modules around an existing Ratcore headless contract. It does not generate authoritative component behavior or complete renderer views.

For tabs, generated code may own:

- the target-named adapter wrapper around `TabsState`;
- projection and reducer delegation;
- mappings from a closed target-normalized key vocabulary to `TabsMessage`;
- stable pointer, commit-selection, and catalog-replacement entrypoints;
- component/target capability metadata and evidence hooks.

Handwritten target code continues to own actual Dioxus, Ratatui, and Iced event objects, rendering, framework callbacks, focus, geometry, styles, lifetimes, and panel content.

**Rationale:** This is the measured duplicate seam. Generating more would contradict the headless contract and the scene-intent deferral.

### 2. Compare codegen to simpler reuse before replacing code

**Choice:** Record the tabs baseline by semantic responsibility and maintained lines, then prototype or analyze ordinary helper functions, generic wrappers, and declarative macros. Generated artifacts replace handwritten adapters only if they remove meaningful target repetition, preserve target-local naming and diagnostics, remain reviewable, and do not cost more custom configuration than the code they replace.

If a generic helper is clearer and produces the same dependency direction, closeout may localize or reject codegen instead of forcing a passing pilot.

**Rationale:** Code generation is not automatically better than a small shared function.

### 3. Use a checked, versioned JSON source and a distinct validated IR

**Choice:** Author the pilot under a repository-owned path such as `rats-ir/components/tabs.rats.json` with schema identity `rats.component-ir/v1`. JSON is an interchange/source format, not the trusted IR. `rats-codegen` parses raw values, reports source-path diagnostics, validates them atomically, and only then constructs immutable typed IR values.

The v1 IR is bounded to:

- component and contract identities;
- allowlisted model, message, transition, projection, and diagnostic symbols;
- named parts, collections, states, actions, relations, and caller slots;
- semantic theme-role references, not literal backend paint values;
- normalized input bindings over closed logical input names;
- explicit renderer family/target and lifecycle;
- capability status, fallback/unsupported reason, and next action;
- declared generated artifacts and generator/schema compatibility.

**Rationale:** A typed validation boundary prevents malformed source from becoming partially generated Rust and keeps future source syntax independent from emitter internals.

### 4. Do not permit code injection or untyped escape hatches

**Choice:** The source cannot contain arbitrary Rust paths, token streams, RSX, CSS, shell commands, callbacks, expressions, imports, generic bounds, or free-form backend properties. Contract and target symbols are selected from a generator-owned allowlist. Human-readable labels/reasons are data and are escaped as data by emitters.

Backend-specific behavior is composed in neighboring handwritten modules through generated public functions and typed target-owned inputs. Generated files have no preserved manual-edit blocks.

**Rationale:** Raw snippets would turn validation into a compiler/security boundary and make the IR a disguised collection of per-target source files.

### 5. Keep codegen tooling out of runtime and framework crates

**Choice:** Put parser, validator, canonical encoder, manifest logic, and emitters in a non-published tooling package such as `tools/rats-codegen`. The tool may depend on repository-approved serialization and hashing crates, but Ratcore does not depend on it. Target emitters may know framework package/module conventions; the shared IR model itself does not store framework event, widget, element, buffer, DOM, executor, or window types.

The tool reads only explicitly supplied repository-relative source/manifest paths and writes only allowlisted repository-relative outputs under the workspace root.

**Rationale:** Generation is a development operation. Runtime crates should consume ordinary checked Rust source and remain buildable without the generator.

### 6. Use explicit emitters and truthful capabilities

**Choice:** V1 has three explicit emitters:

- `subwayrat` / maintained terminal family;
- `meteorite` / maintained Dioxus DOM family;
- `iced` / experimental native pilot family.

Each emitter validates its target declaration and closed capability set before producing any output. Unknown targets, missing required bindings, unsupported operations marked supported, experimental output declared maintained, or unreasoned gaps fail closed. Adding another registered renderer does not automatically opt it into code generation.

The Iced artifact remains under experimental package/profile boundaries and cannot satisfy maintained scopes or visual/native-accessibility evidence.

**Rationale:** A nominally extensible plugin API would hide emitter maintenance and support obligations.

### 7. Check in generated artifacts and prohibit build-time mutation

**Choice:** Generation runs explicitly through commands such as:

```text
cargo run -p rats-codegen -- generate --root .
cargo run -p rats-codegen -- check --root .
```

The exact command may be wrapped by `tools/check-workspace.sh`, but no target `build.rs`, proc macro, application startup, or library import generates files. Runtime package builds use checked-in Rust even when the generator tool is unavailable.

Every generated file starts with a machine-readable generated header naming source identity/hash, schema version, generator version, target, and “do not edit” status. A checked manifest records output hashes and rejects missing, extra, stale, duplicated, edited, or undeclared artifacts.

**Rationale:** Checked source keeps reviews, downstream package builds, and failure modes visible.

### 8. Make generation reproducible and path-safe

**Choice:** Canonical source identity is independent of JSON object ordering and platform line endings. Emission order is explicit and byte deterministic. Generation cannot consult the network, wall clock, randomness, locale, host target, display, user configuration, absolute checkout path, or unordered filesystem iteration.

A staged generation computes and validates every output before replacing any checked artifact. Invalid source, capability, destination, or manifest input writes nothing. Destination normalization rejects absolute paths, `..`, symlink escape, collisions, writes outside approved generated roots, and attempts to overwrite handwritten files.

`check` regenerates in memory or in an isolated temporary location and compares exact bytes without mutating the checkout.

**Rationale:** Codegen must fail atomically and produce reviewable bytes on every supported development host.

### 9. Preserve the tabs contract and target-owned leaves

**Choice:** Before replacement, capture the current public names and semantic adapter receipt. Generated Subwayrat and Meteorite modules must preserve constructor, projection, key normalization, pointer activation, controlled selection commit, catalog replacement, transition output, and diagnostics behavior. Existing renderer-owned view tests continue to consume the same `TabsProjection`.

The Iced target adds only an isolated generated binding and compile/semantic fixture required to prove emitter feasibility. It does not imply a maintained Iced tabs component, native accessibility, or visual parity.

Any unavoidable public source break requires an explicit compatibility layer and closeout record; code generation itself is not justification for API churn.

**Rationale:** The pilot evaluates maintenance mechanics, not a tabs redesign.

### 10. Preserve downstream application authority

**Choice:** Generated bindings accept only component-local state plus caller-supplied values admitted by the existing headless contract. They may preserve an opaque or explicitly adapted caller identity and observed generation in a typed intent, but they cannot allocate durable application identities, define wire/storage DTOs, persist caller state, resolve external authorization, select application handlers, or execute effects.

For downstream applications such as Tile, Rats remains a frontend-edge dependency. Tile `ResourceId`, `BufferId`, `ViewId`, action/catalog identity, revisions, focus/input/capture policy, persistence, and daemon commands stay in Tile-owned crates. Any compatibility check is evidence that current public Rats APIs remain consumable; it does not move generated or Ratcore types into Tile core/protocol contracts or make Tile a generated target.

**Rationale:** Code generation can remove adapter repetition without becoming a second application model or reversing a downstream dependency boundary.

### 11. Separate semantic, compile, runtime, and visual evidence

**Choice:** Canonical IR hashes and generated artifact hashes prove source/generator consistency only. Adapter receipts prove bounded semantic behavior. Package checks prove compilation. Existing renderer runtime and visual evidence retain their own adapters and cannot be synthesized from generated Rust text.

The pilot records unsupported visual, physical-focus, native-accessibility, and lifecycle claims rather than promoting them from compile success.

**Rationale:** Deterministic generated bytes do not demonstrate user-visible behavior.

### 12. Require a measured closeout and a second-family gate

**Choice:** Closeout reports:

- handwritten baseline versus IR, generator, generated, and retained handwritten lines by category;
- duplicated semantic responsibilities removed;
- target-specific configuration and exceptions;
- generation/check duration and dependency cost;
- review quality and diagnostic quality;
- behavior/API/evidence preservation;
- unresolved lifecycle and rendering ownership.

The decision is **promote**, **retain experimental**, **localize/use simpler reuse**, or **reject**. Stable/public IR or migration of a second family requires another Cairn naming that family and demonstrating that v1 does not merely encode tabs. Candidate follow-ups are command palette or basic chrome; complex overlays, editors, virtualized collections, and custom paint remain excluded until separately justified.

**Rationale:** A one-component generator can easily be an expensive template. Promotion needs measured reuse, not enthusiasm.

## Validation strategy

- Validate raw schema version, bounded sizes, identities, symbol references, part/slot/action relations, capability claims, target lifecycle, artifact paths, and manifest completeness.
- Exercise unknown fields/versions/targets/symbols, duplicates, dangling parts/slots/actions, unsupported claims, missing reasons, code-like snippets, malformed strings, excessive inputs, path traversal, destination collisions, stale hashes, extra artifacts, and partial-generation rollback.
- Run generation repeatedly, from differently ordered equivalent JSON and different checkout paths, and compare exact output and manifest bytes.
- Compile and test generated Subwayrat, Meteorite, and Iced modules through focused package profiles.
- Replay equivalent tabs interactions and compare transitions, accepted identities, semantic snapshots, diagnostics, and established adapter receipt bytes.
- Confirm existing hand-authored Ratatui and Dioxus views still own styles, geometry, content, and framework events and consume unchanged projections.
- Verify generated APIs neither allocate nor persist caller objects, contain protocol/storage/application-effect types, or directly dispatch a downstream action; optionally compile a pinned clean downstream consumer when explicitly selected, while treating absence or failure as compatibility evidence rather than Rats semantic proof.
- Inspect dependency trees and source boundaries so codegen/parser/framework coupling does not enter Ratcore or unrelated package defaults.
- Run formatting, focused tests, metadata, hygiene/quality checks, generation freshness, and Cairn validation/gates.

## Risks / Trade-offs

- The v1 source may simply mirror Rust boilerplate. The alternatives baseline and measured closeout permit rejection.
- Checked generated files increase repository lines. Manifest freshness and clear generated headers trade storage for review/build reproducibility.
- Framework APIs change at different rates. Explicit emitter versions and compile checks expose that cost instead of pretending the IR removes it.
- A downstream application may already own stronger identity, focus, action, and persistence contracts. Keep generated adapters caller-controlled and require explicit conversion at the frontend edge rather than introducing dual authority.
- JSON is verbose for human authoring. A later frontend syntax may compile to the same validated IR, but v1 should not add a parser language before semantics are proven.
- Generated target naming can become less idiomatic. Emitters use target-owned naming tables and compatibility tests, while arbitrary source snippets remain forbidden.
- Tabs may be too simple to establish generality. That is why this pilot cannot stabilize the IR without a second family.
- The experimental Iced emitter adds maintenance without a maintained application. It remains isolated and may be removed at closeout if its evidence does not justify the cost.
