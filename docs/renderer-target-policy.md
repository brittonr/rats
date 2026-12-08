# Renderer target policy

The pure policy API stays in `ratcore::showcase_renderers`: Ratcore distinguishes a component **family**, a concrete runtime **target**, and an **evidence adapter** even when two identities contain the same text, because the public showcase-fixture schema and `rat-ratzilla`'s browser index expose that vocabulary at runtime. The internal `rats-verify` crate consumes it without publishing a public alias. The registry is a closed built-in vocabulary plus explicit in-memory policy values; it is not a runtime renderer plugin API or an availability detector.

## Identity and hardcoded-label inventory

r[renderer_target_policy.taxonomy]

| Existing use | Classification | Policy identity or scope | Migration / compatibility decision |
| --- | --- | --- | --- |
| Generic feature parity `subwayrat` / `meteorite` / `iced` cells | family | `renderer-parity.default` | `Row::renderer_cells` is the ordered source of truth. `Row::renderers` remains a bounded compatibility projection populated by `with_renderer`; Iced cells are typed `FamilySupport` cells added with `with_renderer_cell`. |
| Fixture support, gaps, parity rows, and generic showcase summaries | family | `showcase-fixtures.default` | `ShowcaseFixture::renderer_cells`, `FixtureParityRow::renderer_cells`, and coverage cells drive validation. `ShowcaseRenderer`, `RendererSupport`, `Shared`/`TuiOnly`/`MeteoriteOnly`, and fixed summary strings remain the two-family default-scope compatibility views; Iced cells are typed cells outside them. |
| Edge-case showcase projection fields named `subwayrat` / `meteorite` | family presentation | default fixture families | Intentionally fixed UI projection over the maintained two-family view; it is not the extensibility seam. |
| Shared-core candidate fields named `subwayrat_status` / `meteorite_status` | intentionally specialized family columns | shared-contract decision inventory | Kept fixed because this inventory compares the two maintained UI stacks rather than claiming all-family parity. |
| Full-mouse columns | target | `full-mouse.targets` | Fixed to `subwayrat-terminal`, `subwayrat-ratzilla`, and `meteorite-dom`; target IDs are registry- and scope-validated. |
| Browser showcase entries | target | `browser-showcase.targets` | Fixed to `subwayrat-ratzilla` and `meteorite-dom`. Legacy display label `subwayrat-ratzilla-web` maps explicitly to target `subwayrat-ratzilla`; `meteorite-dom` already equals its target text and is still constructed nominally. |
| Embedded-Ratzilla columns | intentionally specialized target columns | `embedded-ratzilla.targets` | Fixed to `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-embedded-ratzilla`, and `meteorite-native-dom`. Embedded evidence cannot satisfy the native-DOM column. |
| Snapshot manifest renderer labels | evidence adapter | `snapshot-docs.visual` | `subwayrat-typst` maps to target `subwayrat-terminal`; `meteorite-dom` maps to target `meteorite-dom`; `iced-visual` maps to target `iced-native`; all three have role `VisualSnapshot`. |
| Generated artifact `data-renderer`, Typst renderer, paths, and page rows | evidence adapter presentation | `snapshot-docs.visual` | Kept byte-for-byte. The labels describe generated visual evidence, not family or runtime availability. |
| Iced packages, native runtime, and receipts | family, target, and evidence adapters | `iced.target`; `iced.evidence`; the third family of both default scopes; `iced-visual` in `snapshot-docs.visual` | `iced` / `iced-native` are maintained. Compile, pure replay, semantic projection, native smoke, and visual snapshot are five distinct adapters, and only the visual adapter is a member of the visual snapshot scope. |

`meteorite-dom` is deliberately present in two nominal domains. `RendererTargetId("meteorite-dom")` identifies a runtime target, while `EvidenceAdapterId("meteorite-dom")` identifies a visual evidence adapter attached to that target. Equal spelling does not permit one value to satisfy the other domain. Raw legacy strings are converted only by explicit compatibility constructors or mappings and are then validated.

## Built-in catalog and lifecycle

r[renderer_target_policy.catalog]

| Domain | ID | Parent / role | Lifecycle |
| --- | --- | --- | --- |
| family | `subwayrat` | — | maintained |
| family | `meteorite` | — | maintained |
| family | `iced` | — | maintained |
| target | `subwayrat-terminal` | family `subwayrat` | maintained |
| target | `subwayrat-ratzilla` | family `subwayrat` | maintained |
| target | `meteorite-dom` | family `meteorite` | maintained |
| target | `meteorite-embedded-ratzilla` | family `meteorite` | maintained |
| target | `meteorite-native-dom` | family `meteorite` | maintained |
| target | `iced-native` | family `iced` | maintained |
| evidence adapter | `subwayrat-typst` | target `subwayrat-terminal`; visual snapshot | maintained |
| evidence adapter | `meteorite-dom` | target `meteorite-dom`; visual snapshot | maintained |
| evidence adapter | `iced-compile` | target `iced-native`; compile | maintained |
| evidence adapter | `iced-replay` | target `iced-native`; pure replay | maintained |
| evidence adapter | `iced-semantic` | target `iced-native`; semantic projection | maintained |
| evidence adapter | `iced-native-smoke` | target `iced-native`; native render smoke | maintained |
| evidence adapter | `iced-visual` | target `iced-native`; visual snapshot | maintained |

`RendererFamilyId`, `RendererTargetId`, `EvidenceAdapterId`, and `RendererScopeId` are distinct types. Descriptors carry labels, lifecycle, optional reason, and optional replacement identity. Registry validation reports stable domain/subject diagnostics for empty or duplicate identities, unknown parents/replacements, lifecycle mismatch, retirement without a reason, and duplicate target/evidence-role mappings. Test-only malformed registries cover these failures. The Iced family/native target and its five adapters, including the `iced-visual` software-rendered snapshot adapter, are maintained built-ins. Descriptors carry no owner field for any family; ownership of the Iced packages (`iced-maintainers`) is recorded in the host-portability inventory and the promotion record in `docs/iced-native-renderer.md`.

## Ordered requirement scopes

r[renderer_target_policy.scopes]

| Built-in scope | Subject kind | Completion | Ordered members |
| --- | --- | --- | --- |
| `renderer-parity.default` | family | maintained | `subwayrat`, `meteorite`, `iced` |
| `showcase-fixtures.default` | family | maintained | `subwayrat`, `meteorite`, `iced` |
| `snapshot-docs.visual` | evidence adapter | maintained | `subwayrat-typst`, `meteorite-dom`, `iced-visual` |
| `full-mouse.targets` | target | maintained | `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-dom` |
| `browser-showcase.targets` | target | maintained | `subwayrat-ratzilla`, `meteorite-dom` |
| `embedded-ratzilla.targets` | target | maintained | `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-embedded-ratzilla`, `meteorite-native-dom` |
| `iced.target` | target | maintained | `iced-native` |
| `iced.evidence` | evidence adapter | maintained | `iced-compile`, `iced-replay`, `iced-semantic`, `iced-native-smoke`, `iced-visual` |

Scopes reject empty IDs/member lists, duplicate members, wrong nominal kinds, unknown members, retired requirements, and experimental members in maintained completion. Experimental targets remain visible only in explicitly experimental scopes. Scope order determines projection and required-cell order, so a row's Iced cell must follow its Subwayrat and Meteorite cells. Only `iced-visual` of the five Iced adapters is a member of `snapshot-docs.visual`: Iced compile, replay, semantic, and native-smoke bytes cannot satisfy the visual role, and visual bytes cannot satisfy those roles.

## Validation and consumer migration

r[renderer_target_policy.validation]

`validate_renderer_registry`, `validate_renderer_scope`, and `validate_scoped_renderer_cells` operate only on plain values. Required-cell validation rejects missing, duplicate, unregistered, out-of-scope, and out-of-order cells. Complete support needs evidence; unsupported support needs a reason; partial or missing support needs a next action. Experimental declarations cannot make a maintained scope complete.

r[renderer_parity_matrix.renderer_scope_policy]

Generic parity uses `validate_with_renderer_policy` and typed `FamilySupport` cells. The compatibility `validate` wrapper resolves `renderer-parity.default`. Full-mouse and embedded-Ratzilla wrappers resolve their explicit target scopes, while policy-aware variants accept a supplied registry/scope. Registering another target does not mutate any built-in scope, and registering a further experimental target likewise leaves every built-in scope unchanged. Iced's place in the default scopes is explicit data in the built-in scope definitions, not an effect of registration. A generic row whose Iced cell is missing, is complete without evidence, is unsupported without a reason, or is partial or missing while the row names no next action fails with a stable diagnostic whose subject is `iced`.

r[showcase_fixtures.renderer_scope_policy]

Fixture validation, coverage, parity baselines, gaps, and summaries use ordered family cells through policy-aware APIs. The default wrappers resolve the three ordered families, and a row that omits its Iced cell, lists it out of order, or marks it unsupported without a reason fails with a stable fixture or parity diagnostic that names the row and starts its message with `iced:`. The Subwayrat and Meteorite cells, their compatibility views, the fixed summary strings, and their generated output are unchanged: a differential test shows the Subwayrat, Meteorite, status, and documentation-target fields are identical with and without the Iced cell, and a snapshot test pins the pre-promotion digests of the manifest and the four component pages. A custom three-family test scope using a registered `probe` family proves supported, unsupported-with-reason, and missing cells remain visible in scope order rather than being collapsed into the two-family compatibility enum.

r[snapshot_docs.evidence_adapter_registry]

`SnapshotManifestEntry` carries a nominal `EvidenceAdapterId`. Manifest and parity gates validate the adapter registry, visual role, scope membership, compatibility label, family-to-target mapping, artifact presence, bytes, size, and BLAKE3 hash. Unknown adapters, semantic adapters, adapters attached to the wrong family target, duplicate target/role mappings, missing entries, and stale bytes fail closed. Semantic projections and route summaries cannot satisfy visual snapshots. A supported Iced parity cell therefore needs an `iced-visual` manifest entry and a present PNG whose bytes match: the three supported shared fixtures have them, `knowledge.workflow` is unsupported for Iced and needs none, and a relabeled `iced-semantic` entry fails as the wrong role and as outside the visual scope.

## Specialized matrix preservation

r[renderer_target_policy.specialized_matrices]

Full mouse, browser showcase, and embedded-Ratzilla validators validate concrete IDs against their own scopes; none iterates every registered target. Tests use the maintained Iced family and `iced-native` target, plus a synthetic experimental `probe` family and target where experimental behavior is the point, and prove:

- the default general and fixture scopes require Iced after Subwayrat and Meteorite, in that order;
- an experimental family or target appears only in an explicit experimental scope and cannot join a maintained one;
- full-mouse rejects Iced as out of scope until its target scope opts in;
- the browser scope rejects Iced because it is a native target, not a browser surface;
- embedded-Ratzilla remains four columns and never acquires Iced implicitly.

## Default compatibility baseline

r[renderer_target_policy.compatibility]

Before migration, the checked-in default baseline contained four shared fixtures, four generated component pages, and eight visual artifacts. The policy migration preserved all four fixtures as shared under ordered families `subwayrat`, `meteorite`; browser entries remain Meteorite DOM and Subwayrat Ratzilla; specialized matrix columns retain the orders above; generator version remains `snapshot-docs-v1`; and no generated file changed. Those eight artifacts and their digests below are unchanged by the Iced promotion.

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

### Iced captures added by the promotion

Promoting Iced adds three PNG captures to the shared baseline, taking it from eight to eleven artifacts. Ratcore embeds the checked-in bytes with `include_bytes!` so the shared validators can check size and BLAKE3; it renders nothing and holds no Iced type, and `iced-showcase --generate-evidence` remains the only writer. The new manifest rows carry the generator label `iced-visual-v1` rather than `snapshot-docs-v1`, which only labels Ratcore's own text generator. Each of three generated component pages gains one `iced-visual` line, the manifest gains three rows, and `docs/generated/components/knowledge-workflow.md` is unchanged because Iced does not support that fixture.

| Fixture / adapter | Artifact path | Size | BLAKE3 |
| --- | --- | --- | --- |
| `dialog.basic` / `iced-visual` | `docs/generated/iced/visual/dialog-basic.iced-visual.png` | 900x240 | `02ce7f98b03e404c31671130098605888b0378c8cb1b83e1ac6bf70989348176` |
| `chrome.shell` / `iced-visual` | `docs/generated/iced/visual/chrome-shell.iced-visual.png` | 900x220 | `cb409a1b0ff110cc92d815aebe583fc8f2f6c8a19195fb6e4f9a4717a1cf3076` |
| `theme.tokens` / `iced-visual` | `docs/generated/iced/visual/theme-tokens.iced-visual.png` | 900x330 | `e877bd0422daf16677dddcf6fed2fdb1234a87d645aa6625fe93172951fbd929` |

A Ratcore test compares each embedded entry's path, BLAKE3, and size with `docs/generated/iced/visual-manifest.json`, and an `iced-showcase` test on the checked-in target compares the embedded bytes with a fresh offscreen capture, so neither side can drift alone. These captures are exact per target: they belong to `x86_64-unknown-linux-gnu`, and other targets report the visual role pending rather than comparing against them.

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

Focused Ratcore policy, parity, capability, catalog, browser, and snapshot tests pass, including malformed registry/scope/cell cases, nominal equal-text identity, experimental isolation with a synthetic probe family, custom three-family fixture coverage, missing/unreasoned/misordered/stale Iced cells, fixed specialized scopes, unknown/wrong-role/wrong-target adapters, relabeled Iced captures, stale bytes, the pre-promotion digests of the Subwayrat and Meteorite output, and checked-in generated-document freshness. A warning-mode package Octet inventory reports no findings in the touched renderer-policy files; lint configuration and the accepted baseline were not changed.

The official quality gate and Cairn lifecycle checks are recorded separately in `docs/workspace-validation.md`. With the checked-in generated policy, proposal/design/tasks gates, strict validation, all four semantic sync operations, and archive pass; the unrelated quality debt is not converted into passing evidence.
