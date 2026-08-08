# Cross-renderer scene-intent evaluation

This is evaluation evidence, not a production graphics API or renderer claim. The private fixtures live only in `ratcore/tests/scene_intent_evaluation.rs` and its test modules. Ratcore exports no scene type, and no renderer adapter or graphics dependency was added.

## Source adoption record

The review pinned immutable release objects or annotated-tag targets. Concepts were independently adapted; no source or fixture bytes were copied.

| Source snapshot | License reviewed | Concepts evaluated | Coupling rejected | Attribution disposition |
| --- | --- | --- | --- | --- |
| Vello `v0.5.0`, commit `862bbc47754065a050bf90e0cbce15274dc6fb48` | Apache-2.0 OR MIT | Immutable scene encoding, transform/clip/layer stacks, resource separation, batched renderer boundary | Vello, Peniko, wgpu, GPU resources, and renderer lifecycle in Ratcore | No copied code, so no bundled notice is added. A future copy must identify regions and retain the applicable notice. |
| Skia CanvasKit `0.39.1`, annotated tag object `c50893a41fe9ea1c4f68fbd28591d0523894d13b`, target `a004a27085d7dcc4efc3766c9abe92df03654c7c` | BSD-3-Clause | `SkCanvas`-style save/restore, transform and clip discipline, display-list separation | Skia objects, native handles, raster surfaces, codecs, fonts, and backend assumptions | No copied code. Any later source adoption must preserve Skia's copyright and BSD notice. |
| Piet `v0.8.0`, commit `7f1d054f40e3d2a261bee72c785a112d54c56337` | Apache-2.0 OR MIT | Backend capability boundaries and path/paint separation | Piet traits/types, unrestricted paint, text/image assumptions, and backend objects | No copied code; provenance only. |
| egui `0.32.0`, annotated tag object `73c2db4130038f2c4583aae62643f637e784f50c`, target `fabd4aa7a532c9302564ad774a24afb2af978527` | Apache-2.0 OR MIT | Stable interaction IDs, explicit interaction sense, ordered shape lists, frame response summaries | Immediate-mode domain mutation, global UI memory, egui input/output, and frame lifecycle in Ratcore | No copied code; provenance only. |

This independently authored status satisfies `r[scene_intent_evaluation.source_adoption]`. A promoted pilot would need a fresh source/notice review.

## Current-surface inventory

Classification vocabulary is `domain`, `candidate scene projection`, `renderer layout/measurement`, `renderer paint/resource`, and `intentionally divergent`.

| Surface / datum | Current owner and evidence | Classification | Duplication / renderer status | Next action |
| --- | --- | --- | --- | --- |
| Canvas pan, zoom, and coordinate mapping | `rat-canvas::Viewport`; terminal-cell dimensions and `i32` canvas positions | domain plus renderer measurement | Pure today, but its cell rounding is not a general physical-pixel transform | Keep in `rat-canvas`; a pilot must choose explicit logical units rather than silently reuse terminal cells. |
| Node topology, node positions, ports, selection, and actions | `rat-nodegraph::model`; `NodeGraphState` | domain | One maintained Subwayrat typed-port editor consumer; mutable scene ownership would duplicate graph/application state | Project immutable geometry only if a second maintained renderer implements the same nodegraph operations. |
| Read-only knowledge topology, navigation, and intents | `ratcore::knowledge_kit`; `met-widgets::KnowledgeGraph` | domain plus renderer layout | Meteorite consumes application-owned document identities and links, not typed ports, editable positions, Manhattan paths, or shared hit geometry. Its finite DOM/SVG layout is renderer-owned and therefore is not a second consumer of the evaluated scene candidate. | Keep shared topology and typed intents separate from paint; reconsider scene extraction only if another renderer needs the same bounded geometry operations. |
| Node bounds, port positions, Manhattan edges, z order, and hits | `rat-nodegraph::view::{node_bounds, port_canvas_position, hit_test, render_manhattan_edge}` | candidate scene projection plus terminal layout | Node bounds are reused, but Manhattan segment geometry is separately encoded by paint and coarse hit testing inside one renderer. This is a concrete local drift risk, not cross-renderer duplication. | First share accepted geometry locally in `rat-nodegraph`; use that measurement as promotion evidence only if another maintained renderer needs the same operations. |
| Terminal node paint, glyph selection, label/port measurement, styles | `rat-nodegraph::view` Ratatui `Buffer`, `Style`, and Unicode glyph paths | renderer layout/measurement and paint | Terminal quantization and text width are intentionally renderer-specific | Keep renderer-owned. |
| Images and codecs | `rat-image`; Kitty/iTerm2/Sixel protocols, terminal I/O, image `0.25.10` | renderer paint/resource | Protocol bytes, decoding, environment detection, placement, and lifetime are not portable shape intent | Exclude images/resources from a scene pilot. |
| Charts | No chart/plot package or maintained cross-renderer drawing path was found | intentionally divergent / absent | No concrete consumer or duplication claim | Do not create an API for a hypothetical chart. |
| Animation | `ratcore::animation_parity` owns logical progress/reduced-motion; terminal effects and CSS/Dioxus visuals are adapter-owned | domain plus renderer paint | Timelines are already shared without a scene; paint differs | Keep animation out of candidate scenes. |
| Chrome and spreadsheet paint | `rat-chrome`, `rat-spreadsheet`, and other Ratatui buffer painters; Meteorite DOM components | renderer layout/measurement and paint | Both render rectangles/text, but no duplicated semantic geometry vocabulary was identified; text and DOM structure dominate | Continue sharing semantic models/tokens, not paint lists. |
| Meteorite SVG icons, spinner, and knowledge graph edges | `met-widgets::{icon,spinner,knowledge_graph}` DOM/SVG elements and path strings | renderer layout and paint/resource | The knowledge graph needs document topology and activation semantics but not typed-port Manhattan geometry or generic scene resources; arbitrary paths remain outside the bounded candidate | Keep SVG/path resources and knowledge layout renderer-owned. |
| Pointer hit maps | `ratcore::pointer_input_routing` owns event/capture/route policy; renderer adapters provide accepted hit regions | candidate projection at the final-geometry seam | Candidate fixtures can derive immutable rectangles while preserving existing route policy | A pilot must feed existing hit-region inputs and must not define events, capture, bubbling, or routing. |
| Ratzilla | `rat-ratzilla` renders Ratatui buffers in a browser canvas | renderer paint/resource | It is another backend for the same terminal-cell projection, not an independent scene consumer | Do not count it as a second scene adapter unless it stops consuming the Ratatui buffer and demonstrates separate geometry reuse. |
| Iced pilot | `iced-showcase` is mounted experimentally, but it renders theme/chrome/workspace data and has no scene adapter or maintained application consumer | intentionally experimental | Native smoke and semantic reuse do not provide scene-operation evidence and cannot satisfy the maintained consumer gate | May provide future feasibility evidence only after a focused scene adapter Cairn. |

The inventory rejects missing owners and unsupported claims without reasons. It also shows that the only measured paint/hit duplication is currently local to Subwayrat nodegraph. Meteorite's knowledge graph adds a maintained graph-domain consumer, but not a matching consumer of the evaluated paint/hit operation set, so it does not silently promote the deferred scene API.

## Dependency baseline

Before and after the fixture addition, inverse tree queries report no workspace package named `vello`, `skia-safe`, `piet`, `egui`, or `wgpu`. The existing `image 0.25.10` dependency is reachable only from `rat-image`; this evaluation did not change it. `Cargo.lock` and workspace manifests received no change from the scene evaluation itself. The later isolated Iced pilot adds Tiny Skia/Winit dependencies but still adds no `wgpu`, scene API, or scene consumer.

```text
cargo tree --workspace --invert vello/skia-safe/piet/egui/wgpu
=> package ID did not match any packages

cargo tree --workspace --invert image
=> image v0.25.10 -> rat-image v0.1.0
```

## Bounded candidate fixture

The test-only candidate deliberately contains only:

- validated scene/item string identities, one nonzero generation, and stable semantic/hit references;
- at most 64 ordered items and 32 points per polyline;
- parent-before-child groups, global item order, signed layer order, visibility, and immutable records;
- six-component `f64` affine transforms and rectangles/points bounded to finite `±1,000,000` logical units;
- positive rectangular clips; groups, rectangles, lines, polylines, and circles;
- closed semantic fill/stroke roles; and
- optional hit target plus `activate`, `disabled`, `pass-through`, or `decorative` sense.

Validation rejects malformed/duplicate IDs, zero or stale generations, duplicate order, invalid parents, non-finite/overflow geometry, invalid clips, degenerate shapes, excessive limits, unknown theme roles, dangling references, and stale hashes before hit inputs are derived. Canonical records sort by layer/order/ID and encode floating-point bits; BLAKE3 evidence for the accepted fixture is:

```text
297aea6258bb3ddfb048e47b567347c0868f7ae5a386695a7600f11f87848b4e
```

That hash is semantic evaluation evidence only. It proves neither pixels nor terminal, browser, native, GPU, accessibility, or runtime behavior.

## Explicit exclusions

| Family | Evaluation classification | Reason / next action |
| --- | --- | --- |
| Text shaping and fonts | renderer-owned; rejected from candidate | Glyph runs, fallback, bidi, measurement, and accessibility naming vary. A pilot must keep text layout local or open a dedicated text contract. |
| Images/codecs and resource handles | renderer-owned; rejected | Lifetime, decode, protocol, upload, and cache policy differ. |
| Arbitrary paths and gradients | deferred | Meteorite icons use SVG paths, but no second maintained consumer needs the same bounded path semantics. |
| Opacity, blend modes, filters, and shadows | deferred and explicitly unsupported | Terminal fallback cannot preserve compositing semantics truthfully. |
| Animation | domain timeline plus renderer-owned scheduling | Existing animation parity already shares logical progress; scenes must be immutable snapshots. |
| Coordinate units and precision | bounded candidate logical `f64`; adapter-owned mapping | Terminal cells approximate; browser/native device scale, rounding, and physical pixels remain local. |
| Accessibility | separate semantic tree | Scene items may correlate by semantic ID but never own role/name/state/action hierarchy. |
| Damage, invalidation, and resource lifetime | renderer-owned | Generations/hashes identify semantic change; repaint scheduling and cache regions remain local. |
| Callbacks, properties, handles, clocks, and executors | rejected | The closed fixture has no arbitrary property bag or opaque escape hatch; every excluded request returns `UnsupportedOperation`. |

## Hit-map feasibility

`derive_hit_regions` validates first, composes parent/item affine transforms, applies the same transformed ancestor/item clips, removes hidden/decorative/fully clipped geometry, preserves disabled/pass-through sense, and orders overlap from front to back. Tests cover transformed overlap, clipping, hidden/decorative items, disabled/pass-through targets, and stale hit references.

The result is only an immutable candidate input for `ratcore::pointer_input_routing`. Event normalization, target lookup policy, capture, bubbling/pass-through decisions, modal behavior, and application routing remain in the existing pointer contract. A future renderer that changes geometry after this seam would invalidate the reuse claim.

## Renderer feasibility matrix

No adapter was implemented, so runtime status remains `untested` even where an operation appears feasible.

| Operation | Ratatui cells | Meteorite SVG/canvas | Iced/native | Evidence role, cost, and next action |
| --- | --- | --- | --- | --- |
| Stable IDs, groups, layers, generation | feasible but runtime untested | feasible but runtime untested | feasible but experimental/untested | Plain mapping; prove stable identity in two maintained runtime adapters. |
| Affine transforms | approximated by cell rounding; untested | SVG/canvas supports affine transforms; untested | native graphics supports transforms; experimental/untested | Record unit/precision mapping and accepted-geometry seam. |
| Rectangular clips | cell-quantized approximation; untested | SVG/canvas clipping feasible; untested | graphics clipping feasible; experimental/untested | Terminal approximation cannot count as exact support. |
| Filled/stroked rectangles | cell/glyph approximation; untested | feasible; untested | feasible; experimental/untested | Theme-role projection is required; no literal backend paint values. |
| Lines/polylines | Manhattan/glyph approximation only; untested | feasible; untested | feasible; experimental/untested | Exact path claims are forbidden for terminal output. |
| Circles | coarse glyph/cell approximation only; untested | feasible; untested | feasible; experimental/untested | Visual divergence must be snapshot/runtime evidence, not hash evidence. |
| Hit-region derivation | candidate rectangles feasible before buffer paint; untested | feasible only after final layout; untested | feasible only after final layout; experimental/untested | Must delegate to the existing pointer router. |
| Semantic correlation | feasible as IDs, not terminal accessibility | feasible as DOM correlation, untested | feasible with native semantic adapter, experimental/untested | Semantic tree remains separate. |
| Text, images, paths, compositing, resources | unsupported by candidate | unsupported by candidate | unsupported by candidate | Open separate bounded evidence before adding any family. |

## Consumer gate and decision

| Candidate consumer | Concrete need for the bounded scene | Gate status |
| --- | --- | --- |
| Subwayrat nodegraph | Yes: bounds, Manhattan edges, paint order, and coarse hit geometry can drift. Local sharing could remove one duplicated edge formula. | One maintained consumer only. |
| Meteorite | No maintained nodegraph/canvas/chart consumer needs this operation set. Existing SVG icons require excluded paths, while chrome is dominated by DOM/text layout. | Does not count. |
| Ratzilla | Consumes Ratatui terminal buffers rather than projecting independent scene geometry. | Does not count. |
| Iced native pilot | Mounted but explicitly experimental, with no scene adapter. | Cannot count by policy or operation evidence. |
| Hypothetical charts/custom paint | No owner or runtime evidence. | Cannot count. |

**Decision: DEFER.** The two-maintained-consumer gate is unsatisfied. The candidate would currently create more validation/adapter/accessibility/precision maintenance than cross-renderer geometry it removes. Nodegraph should first share its paint/hit Manhattan geometry locally without moving domain state or renderer types into Ratcore.

Reconsider only when all named triggers exist:

1. a maintained Meteorite or other non-experimental renderer owns a concrete nodegraph/canvas feature using the same bounded rectangles/lines/circles/transforms/clips;
2. two maintained adapters can derive final visible and hit geometry before renderer-local post-layout changes;
3. measured duplication removal exceeds local helper reuse and includes accessibility/input ownership and precision evidence; and
4. a new bounded pilot Cairn names operations, owners, dependencies, API visibility, adapter tests, runtime snapshots, and unsupported behavior.

Until then, renderer-owned drawing is preserved. The passing private fixtures do not authorize a public scene API, production adapter, or renderer support claim.
