# Virtualized collection projections

This document records the source adoption, responsibility inventory, compatibility receipts, pure projection contract, renderer pilots, semantic evidence, and remaining capability limits for `r[virtualized_collections.*]`.

## Source adoption

Reviewed on 2026-08-01. The implementation is independently authored Rats behavior; no Flutter or Qt implementation region, test, comment, or API type was copied, so no source notice is added beyond this provenance record.

| Source | Immutable identity and license | Concepts adapted | Coupling rejected |
| --- | --- | --- | --- |
| Flutter framework sliver/viewport sources (`packages/flutter/lib/src/rendering/sliver.dart`, `viewport.dart`) | `flutter/flutter` tag/commit `3.35.0` / `b8962555571d8c170cff8e76023ea7bf60e5ec4b`; Flutter BSD-3-Clause license | Lazy bounded materialization, explicit viewport/cache extent, measured and estimated child extents, and visible anchor correction | Render objects, constraints/build/layout/paint contexts, element lifecycle, scheduler, gesture arena, and pixels as a universal unit |
| Qt model/view sources (`src/corelib/itemmodels/qabstractitemmodel.*`, `qitemselectionmodel.*`, `qsortfilterproxymodel.*`) | `qt/qtbase` annotated tag `v6.9.2`, peeled commit `6f0d27d2e4ba5fa6562f738aaaf8eaf98ebf51e7`; Qt open-source LGPL-3.0-only/GPL-2.0-only/GPL-3.0-only terms by file | Stable model identity, order/view separation, independent selection, complete and insert/remove/move/reset outcomes | `QObject`, signals, persistent pointer indexes, variants, delegates, GUI-thread rules, callbacks, and Qt runtime types |

The algorithms in `ratcore/src/window/virtualization/` derive from the requirements and invariant tests, not translated external control flow. The source identities and license classifications are attribution-only; Rats has no Flutter/Qt dependency or runtime linkage.

## Responsibility inventory

| Existing area | Before this change | Classification and accepted boundary |
| --- | --- | --- |
| `ratcore::viewport::ViewportState` | Uniform logical item count, cursor, range selection, scroll offset, page movement, and visible range | Reusable simple path; retained byte-for-byte and API-compatible |
| Subwayrat `rat-table` | Index-selected in-memory rows, terminal cell width calculation, Ratatui `TableState` offset | Domain content and terminal measurement/rendering remain local; stable `TableRowId` order can now request a shared plan |
| Meteorite `met-table` | Controlled index selection, DOM table rows, sorting callbacks, editing | Sorting/content/DOM remain local; stable `TableRowKey` and checked CSS-unit measurements feed the shared plan |
| Ratcore/Subwayrat tree | Domain-owned depth-first flattening, `NodeId`, expansion, index cursor/scroll | Flattening stays in `tree`; the flattened stable order, sibling metadata, and terminal logical-row measurements feed virtualization |
| Meteorite tree | String domain IDs adapted to Ratcore flattening and all visible DOM rows mounted | String identity remains domain-local; CSS measurements and full semantic projection are explicit adapter inputs/outputs |
| Spreadsheet | Typed addresses, domain selection/navigation, renderer-local cells | Not piloted: coordinates are not collection item IDs and no universal proxy/data-source language was introduced |
| Query/fuzzy/command palette | Domain filtering/ranking and index-local windows | Ordering remains domain-owned; future adapters may supply stable result identities |
| Inline commits/mobile viewport | Renderer/layout-specific geometry and scroll offsets | Unsupported by this pilot; no migration implied |
| Accessibility semantic tree | Stable semantic IDs, collection level/position/set-size, state and renderer support policy | Virtualization projects domain facts separately from mounted visual items; semantic-node construction remains in accessibility owners |
| Renderer adapters | Ratatui rows/cells, DOM nodes/observers, CSS/native measurements and physical scrolling | Renderer-owned. Ratcore accepts only checked plain values and returns logical scroll metadata |

## Pure contract

`CollectionSnapshot<Id>` is generic over each domain's ordered identity type, bounded to 1,000,000 identities, unique, immutable, and generation checked. `SnapshotChange` accepts complete reset, insert, remove, and move candidates only at the exact next generation; malformed candidates leave the previous value untouched. There is deliberately no global `CollectionItemId`.

`MaterializationRequest` contains collection and measurement generations, finite non-negative viewport start, positive viewport/estimated/uniform extents, at most 100,000 unique known-item measurements, bounded overscan, optional prior anchor evidence, and optional scroll-to-item alignment. Zero, negative, non-finite, unknown, duplicate, stale, excessive, ambiguous uniform/variable, and overflowing inputs fail before a plan exists.

The sparse extent index combines an estimate with measured deltas and binary-searches the first intersecting item. It allocates only identity/measurement indexes and the requested window, rather than one position record per collection item. `MaterializationPlan` contains ordered visible IDs, bounded overscan items, logical offsets/extents, before/after/total estimates, measurement facts, anchor correction, and scroll request. It contains no content, text measurement, widget, DOM/native object, draw command, fetch, cache, or scroll handle.

`reconcile_collection_state` preserves surviving active, selected, and anchor IDs across reorder/reset. Removed or disabled active IDs use explicit nearest-survivor or clear policy; selected removed IDs disappear; every repair emits `IdentityRepaired`. `project_collection_semantics` emits level, position, set size, selected, expanded, disabled, and visual-materialization facts under either full-collection or reasoned materialized-only support. Direct semantic and materialized slices are each capped at 1,000,000 entries; oversized inputs return `LimitExceeded` with the offending slice named before allocating a projection, in both debug and release builds.

## Compatibility and evidence

| Receipt | BLAKE3 | Meaning |
| --- | --- | --- |
| Legacy uniform viewport canonical receipt | `10af8f9a08e0a4edbb0e02594f60fd1974ff488091cace4a6b06439ff854a28f` | Empty/single/normal/page-down ranges and cursor remain accepted by `ViewportState`; asserted in `uniform_viewport_compatibility_receipt_is_stable` |
| Legacy flat-table fixture receipt | `dfce57ccd95ab6e0c4be4a0266a774e07c380791f2f6ab954d8c2288efe8cea3` | Two rows, two columns, and selected index zero remain unchanged; asserted in `legacy_table_fixture_receipt_is_stable` |
| Existing tree navigation replay | `5fb8dd632fe14377ee6da2377edff2d8a40f7a2d455c33753fe65ce872bc790d` | Existing tree state replay remains unchanged; this change adds semantic projection evidence rather than replacing it |

`collection_projection_evidence` hashes only normalized collection/measurement generations, ordered requested/visible identities, active/selected IDs, and presence of correction/scroll metadata. Coordinate family is explicit. Logical rows, CSS pixels, and native logical units cannot claim exact-window parity unless the coordinate family and normalized measurements match. Semantic hashes are not pixel, terminal-cell, DOM, accessibility-runtime, or physical-scroll proof.

## Pilots and capability limits

- Subwayrat table uses domain-specific numeric `TableRowId`; Meteorite table uses a distinct validated string `TableRowKey`. Their tests cover variable measurements, reorder, scroll-to-row, and identity outcomes without sharing row content.
- Subwayrat tree consumes existing `VisibleRow<NodeId>` order and uniform logical rows. Terminal offscreen semantics are `MaterializedOnly` with a reason because terminal output has no native offscreen semantic tree.
- Meteorite tree consumes existing string-ID flattened order and explicit CSS-unit measurements. The current all-row DOM path can project `FullCollection` semantics independently of the smaller visual request, but this pure record is not browser/screen-reader runtime proof.
- The core supports selected and disabled facts. Existing table components do not yet expose a complete disabled-row UI API, so runtime disabled-row rendering remains partial even though identity repair and pilot projections are tested.
- Physical scrolling, browser observers, native variable layout, async loading, item cache eviction, and offscreen platform accessibility runtime remain renderer/application work.

## Verification boundary

The focused suite covers empty, exact-edge, uniform, variable, sparse measured, large 100,000-item, overscan, scroll alignment, correction, generation, duplicate/unknown measurement, non-finite/overflow, insert/remove/move/reset, reorder, removed/disabled active repair, selection, semantic exposure, adapter, and evidence cases. Framework searches apply specifically to `ratcore/src/window/virtualization*`; adapter names and renderer dependencies remain outside that core. Workspace quality stays fail-closed under the existing Octet policy, and no baseline or lint is weakened for this change.
