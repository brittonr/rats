## Why

Subwayrat has terminal canvas, nodegraph, image, and custom drawing behavior, while Meteorite and the planned Iced target use different DOM/SVG/canvas or GPU facilities. A renderer-neutral scene/display-list model could share transforms, clipping, z-order, shape intent, stable hit identity, and deterministic evidence. It could also become an expensive lowest-common-denominator graphics API that mishandles text, images, accessibility, and terminal approximation before a second real consumer exists.

Vello, Skia/Piet, and egui provide useful reference concepts: immutable scene encoding, transform/clip/layer stacks, explicit resources, stable interaction IDs, and frame-local interaction responses. Rats should first evaluate a bounded scene-intent seam and require two maintained consumers before adding a public graphics model or renderer dependency.

## What Changes

- Audit pinned Vello, Skia/Piet, and egui source/documentation revisions, licenses, scene/display-list, resource, transform, clipping, layering, hit-testing, and interaction-ID concepts plus attribution obligations.
- Inventory canvas, nodegraph, image, chart, animation, chrome, pointer-hit-map, and custom-paint paths across Subwayrat, Meteorite, Ratzilla, and the Iced pilot.
- Classify each candidate datum as shared domain intent, reusable pure scene intent, renderer-owned layout/paint/resource state, or intentionally divergent.
- Draft and test only as plain evaluation fixtures a candidate bounded scene vocabulary: stable scene/item identity, groups, affine transforms, clips, z/layer order, basic filled/stroked shapes, semantic theme roles, optional hit targets, generations, and diagnostics.
- Explicitly evaluate text shaping, fonts, images, paths, blending, filters, opacity, animation, coordinate units, precision, accessibility, resource lifetime, damage/invalidation, and terminal fallback; exclude any unsupported family from a future pilot rather than hiding it.
- Compare projection feasibility for Ratatui cells, Meteorite SVG/canvas, and Iced/native graphics without adding those adapter implementations or dependencies in this evaluation.
- Measure whether the candidate avoids duplicate nodegraph/canvas geometry and can derive hit maps from the same accepted geometry without making the scene an application-state owner.
- Record one closeout decision: promote to a separate bounded pilot Cairn, defer with named second-consumer/evidence triggers, or reject and preserve renderer-owned drawing.

## Out of Scope

- Adding Vello, Skia, Piet, egui, wgpu, GPU/windowing, SVG/canvas, image codec, font, text-shaping, or renderer dependencies.
- Publishing a public scene/display-list API, porting nodegraph/canvas renderers, or claiming graphics parity in this evaluation.
- Moving renderer measurement, tessellation, rasterization, glyph runs, image handles, GPU resources, DOM nodes, buffers, frames, device scale, or repaint scheduling into Ratcore.
- Replacing pointer routing, animation timelines, semantic trees, theme tokens, or renderer layout engines.
- Counting the experimental Iced target as the required second maintained consumer by itself.

## Impact

- **Files**: source audit and scene-candidate evidence docs, pure evaluation fixtures/validators where appropriate, renderer parity/shared-core inventory, rat-canvas/nodegraph architecture notes, and a new scene-intent-evaluation specification.
- **Dependencies**: no new graphics, renderer, windowing, font, image, or interaction framework dependency.
- **Coordination**: this evaluation depends on renderer target policy, semantic IDs, and validated value policy so candidate identity, units, and evidence scopes are truthful. A promoted implementation requires a new Cairn.
- **Testing**: inventory validation, deterministic candidate fixture encoding/hashing, malformed scene diagnostics, renderer feasibility matrix validation, dependency-tree baseline, and Cairn gates; no compile or semantic fixture is represented as actual render proof.
