# Renderer target policy

Ratcore exposes the pure policy API as `ratcore::renderer_target_policy`. It distinguishes a component **family**, a concrete runtime **target**, and an **evidence adapter** even when two identities contain the same text. The registry is a closed built-in vocabulary plus explicit in-memory policy values; it is not a runtime renderer plugin API or an availability detector.

## Identity and hardcoded-label inventory

r[renderer_target_policy.taxonomy]

| Existing use | Classification | Policy identity or scope | Migration / compatibility decision |
| --- | --- | --- | --- |
| Generic feature parity `subwayrat` / `meteorite` cells | family | `renderer-parity.default` | `Row::renderer_cells` is the ordered source of truth. `Row::renderers` remains a bounded compatibility projection populated by `with_renderer`. |
| Fixture support, gaps, parity rows, and generic showcase summaries | family | `showcase-fixtures.default` | `ShowcaseFixture::renderer_cells`, `FixtureParityRow::renderer_cells`, and coverage cells drive validation. `ShowcaseRenderer`, `RendererSupport`, `Shared`/`TuiOnly`/`MeteoriteOnly`, and fixed summary strings remain default-scope compatibility views. |
| Edge-case showcase projection fields named `subwayrat` / `meteorite` | family presentation | default fixture families | Intentionally fixed UI projection over the maintained two-family view; it is not the extensibility seam. |
| Shared-core candidate fields named `subwayrat_status` / `meteorite_status` | intentionally specialized family columns | shared-contract decision inventory | Kept fixed because this inventory compares the two maintained UI stacks rather than claiming all-family parity. |
| Full-mouse columns | target | `full-mouse.targets` | Fixed to `subwayrat-terminal`, `subwayrat-ratzilla`, and `meteorite-dom`; target IDs are registry- and scope-validated. |
| Browser showcase entries | target | `browser-showcase.targets` | Fixed to `subwayrat-ratzilla` and `meteorite-dom`. Legacy display label `subwayrat-ratzilla-web` maps explicitly to target `subwayrat-ratzilla`; `meteorite-dom` already equals its target text and is still constructed nominally. |
| Embedded-Ratzilla columns | intentionally specialized target columns | `embedded-ratzilla.targets` | Fixed to `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-embedded-ratzilla`, and `meteorite-native-dom`. Embedded evidence cannot satisfy the native-DOM column. |
| Snapshot manifest renderer labels | evidence adapter | `snapshot-docs.visual` | `subwayrat-typst` maps to target `subwayrat-terminal`; `meteorite-dom` maps to target `meteorite-dom`; both have role `VisualSnapshot`. |
| Generated artifact `data-renderer`, Typst renderer, paths, and page rows | evidence adapter presentation | `snapshot-docs.visual` | Kept byte-for-byte. The labels describe generated visual evidence, not family or runtime availability. |
| Experimental Iced package, native runtime, and receipts | family, target, and evidence adapters | `iced-pilot.target`; `iced-pilot.evidence` | `iced` / `iced-native` remain experimental and opt-in. Compile, pure replay, semantic projection, and native smoke are distinct adapters; no visual adapter is registered. |

`meteorite-dom` is deliberately present in two nominal domains. `RendererTargetId("meteorite-dom")` identifies a runtime target, while `EvidenceAdapterId("meteorite-dom")` identifies a visual evidence adapter attached to that target. Equal spelling does not permit one value to satisfy the other domain. Raw legacy strings are converted only by explicit compatibility constructors or mappings and are then validated.

## Built-in catalog and lifecycle

r[renderer_target_policy.catalog]

| Domain | ID | Parent / role | Lifecycle |
| --- | --- | --- | --- |
| family | `subwayrat` | — | maintained |
| family | `meteorite` | — | maintained |
| family | `iced` | — | experimental |
| target | `subwayrat-terminal` | family `subwayrat` | maintained |
| target | `subwayrat-ratzilla` | family `subwayrat` | maintained |
| target | `meteorite-dom` | family `meteorite` | maintained |
| target | `meteorite-embedded-ratzilla` | family `meteorite` | maintained |
| target | `meteorite-native-dom` | family `meteorite` | maintained |
| target | `iced-native` | family `iced` | experimental |
| evidence adapter | `subwayrat-typst` | target `subwayrat-terminal`; visual snapshot | maintained |
| evidence adapter | `meteorite-dom` | target `meteorite-dom`; visual snapshot | maintained |
| evidence adapter | `iced-compile` | target `iced-native`; compile | experimental |
| evidence adapter | `iced-replay` | target `iced-native`; pure replay | experimental |
| evidence adapter | `iced-semantic` | target `iced-native`; semantic projection | experimental |
| evidence adapter | `iced-native-smoke` | target `iced-native`; native render smoke | experimental |
| evidence adapter | `iced-visual` | target `iced-native`; visual snapshot | experimental |

`RendererFamilyId`, `RendererTargetId`, `EvidenceAdapterId`, and `RendererScopeId` are distinct types. Descriptors carry labels, lifecycle, optional reason, and optional replacement identity. Registry validation reports stable domain/subject diagnostics for empty or duplicate identities, unknown parents/replacements, lifecycle mismatch, retirement without a reason, and duplicate target/evidence-role mappings. Test-only malformed registries cover these failures. The Iced family/native target and its five adapters, including the `iced-visual` software-rendered snapshot adapter, are experimental built-ins and never enter a maintained scope.

## Ordered requirement scopes

r[renderer_target_policy.scopes]

| Built-in scope | Subject kind | Completion | Ordered members |
| --- | --- | --- | --- |
| `renderer-parity.default` | family | maintained | `subwayrat`, `meteorite` |
| `showcase-fixtures.default` | family | maintained | `subwayrat`, `meteorite` |
| `snapshot-docs.visual` | evidence adapter | maintained | `subwayrat-typst`, `meteorite-dom` |
| `full-mouse.targets` | target | maintained | `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-dom` |
| `browser-showcase.targets` | target | maintained | `subwayrat-ratzilla`, `meteorite-dom` |
| `embedded-ratzilla.targets` | target | maintained | `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-embedded-ratzilla`, `meteorite-native-dom` |
| `iced-pilot.target` | target | experimental | `iced-native` |
| `iced-pilot.evidence` | evidence adapter | experimental | `iced-compile`, `iced-replay`, `iced-semantic`, `iced-native-smoke`, `iced-visual` |

Scopes reject empty IDs/member lists, duplicate members, wrong nominal kinds, unknown members, retired requirements, and experimental members in maintained completion. Experimental targets remain visible only in explicitly experimental scopes. Scope order determines projection and required-cell order. Iced semantic bytes cannot satisfy native or visual roles, and `iced-visual` is not a member of the maintained `snapshot-docs.visual` scope while the Iced family is experimental.

## Validation and consumer migration

r[renderer_target_policy.validation]

`validate_renderer_registry`, `validate_renderer_scope`, and `validate_scoped_renderer_cells` operate only on plain values. Required-cell validation rejects missing, duplicate, unregistered, out-of-scope, and out-of-order cells. Complete support needs evidence; unsupported support needs a reason; partial or missing support needs a next action. Experimental declarations cannot make a maintained scope complete.

r[renderer_parity_matrix.renderer_scope_policy]

Generic parity uses `validate_with_renderer_policy` and typed `FamilySupport` cells. The compatibility `validate` wrapper resolves `renderer-parity.default`. Full-mouse and embedded-Ratzilla wrappers resolve their explicit target scopes, while policy-aware variants accept a supplied registry/scope. Registering another target does not mutate any built-in scope. Registering the experimental Iced target likewise leaves every maintained scope byte-for-byte ordered as before.

r[showcase_fixtures.renderer_scope_policy]

Fixture validation, coverage, parity baselines, gaps, and summaries use ordered family cells through policy-aware APIs. The default wrappers preserve the current Subwayrat/Meteorite output. A three-family test scope proves supported, unsupported-with-reason, and missing cells remain visible in scope order rather than being collapsed into the two-family compatibility enum.

r[snapshot_docs.evidence_adapter_registry]

`SnapshotManifestEntry` carries a nominal `EvidenceAdapterId`. Manifest and parity gates validate the adapter registry, visual role, scope membership, compatibility label, family-to-target mapping, artifact presence, bytes, size, and BLAKE3 hash. Unknown adapters, semantic adapters, adapters attached to the wrong family target, duplicate target/role mappings, missing entries, and stale bytes fail closed. Semantic projections and route summaries cannot satisfy visual snapshots.

## Specialized matrix preservation

r[renderer_target_policy.specialized_matrices]

Full mouse, browser showcase, and embedded-Ratzilla validators validate concrete IDs against their own scopes; none iterates every registered target. Tests use the registered experimental Iced family/native values and prove:

- the default general/fixture scopes stay unchanged;
- an explicit experimental pilot scope requires the Iced cell;
- full-mouse rejects Iced as out of scope until its target scope opts in;
- browser rejects Iced until an explicit browser pilot scope opts in;
- embedded-Ratzilla remains four columns and never acquires Iced implicitly.

## Default compatibility baseline

r[renderer_target_policy.compatibility]

Before migration, the checked-in default baseline contained four shared fixtures, four generated component pages, and eight visual artifacts. The policy migration preserves all four fixtures as shared under ordered families `subwayrat`, `meteorite`; browser entries remain Meteorite DOM and Subwayrat Ratzilla; specialized matrix columns retain the orders above; generator version remains `snapshot-docs-v1`; and no generated file changed.

| Fixture / adapter | Artifact path | Size | BLAKE3 before and after |
| --- | --- | --- | --- |
| `dialog.basic` / `subwayrat-typst` | `docs/generated/snapshots/dialog-basic.subwayrat.typ` | 80x24 | `27cf9e75e18f7c81cca125491139ac7ae35faf3d027c8282589b82d6e167d933` |
| `dialog.basic` / `meteorite-dom` | `docs/generated/snapshots/dialog-basic.meteorite.html` | 640x480 | `90bd31e3134e37eaca03fde7b7a56d232d16fca395f7e96184fb9ea84aa7d677` |
| `chrome.shell` / `subwayrat-typst` | `docs/generated/snapshots/chrome-shell.subwayrat.typ` | 80x24 | `bd6425ca0bdec585618101b7293b23a42c4473ed7e3c08fedaaf9f8b344b129c` |
| `chrome.shell` / `meteorite-dom` | `docs/generated/snapshots/chrome-shell.meteorite.html` | 640x480 | `44afada9876c6a890bcccfbb41e39ff153097b01946dc7fbdf27c87f7173de4e` |
| `knowledge.workflow` / `subwayrat-typst` | `docs/generated/snapshots/knowledge-workflow.subwayrat.typ` | 80x24 | `2086d132748a52c3d0b5f09709f15d284e79c5de15ecc0f0865bedf0c709cde4` |
| `knowledge.workflow` / `meteorite-dom` | `docs/generated/snapshots/knowledge-workflow.meteorite.html` | 640x480 | `288cff9bef0deb2abd686bbf44de600556c1ee77cb3cc37470ae5d98f846ccd0` |
| `theme.tokens` / `subwayrat-typst` | `docs/generated/snapshots/theme-tokens.subwayrat.typ` | 80x24 | `9760650a06e8244f7dd4cf1bbee0018fca56d68e306f1f0c3652d38eb1d15b19` |
| `theme.tokens` / `meteorite-dom` | `docs/generated/snapshots/theme-tokens.meteorite.html` | 640x480 | `e3fa1121f6130dafbf84b22840f58dfeb92bfd357d37fac00d254c1bb1b55252` |

The generated pages remain `docs/generated/components/{dialog-basic,chrome-shell,knowledge-workflow,theme-tokens}.md`. Ratcore tests compare generated page bytes and artifact bytes with the checked-in files, validate all recorded hashes/sizes, and reject stale artifacts.

## Pure boundary

r[renderer_target_policy.boundary]

The registry and validators contain no Ratatui, Ratzilla, Dioxus, Iced framework, DOM, terminal, windowing, graphics, filesystem, process, clock, environment, async runtime, or executor types. Plain `iced` identity text and evidence-role values do not import the framework. Renderer launch and evidence capture remain in adapter/application crates. `ratcore/check-renderer-target-policy.sh` checks Ratcore's dependency set, searches the policy core for forbidden coupling, and checks this requirement inventory. All positive and malformed policies are constructed from in-memory data in unit tests.

## Verification evidence

r[renderer_target_policy.verification]

Focused evidence commands:

```bash
nix develop ./ratcore -c cargo fmt --check -p ratcore
nix develop ./ratcore -c cargo test -p ratcore
nix develop ./ratcore -c bash ratcore/check-renderer-target-policy.sh
./tools/check-workspace.sh all
./tools/check-workspace.sh quality
cairn change show generalize-renderer-target-policy --root .
cairn gate proposal generalize-renderer-target-policy --root .
cairn gate design generalize-renderer-target-policy --root .
cairn gate tasks generalize-renderer-target-policy --root .
cairn validate --root . --strict
```

Focused Ratcore policy, parity, capability, catalog, browser, and snapshot tests pass, including malformed registry/scope/cell cases, nominal equal-text identity, experimental pilot isolation, three-family fixture coverage, fixed specialized scopes, unknown/wrong-role/wrong-target adapters, stale bytes, and checked-in generated-document freshness. A warning-mode package Octet inventory reports no findings in the touched renderer-policy files; lint configuration and the accepted baseline were not changed.

The official quality gate and Cairn lifecycle checks are recorded separately in `docs/workspace-validation.md`. With the checked-in generated policy, proposal/design/tasks gates, strict validation, all four semantic sync operations, and archive pass; the unrelated quality debt is not converted into passing evidence.
