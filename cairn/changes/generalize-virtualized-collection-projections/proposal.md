## Why

Ratcore has a useful uniform-row viewport core, while tables, trees, spreadsheets, command results, and renderer adapters still own additional visible-window, item-order, measurement, anchoring, and dynamic-update behavior. Terminal rows are usually uniform; DOM and native content may be variable height; filtering and tree expansion can reorder presentation without changing domain identity. Index-only cursor and scroll state can therefore drift or jump when collections change, and each renderer can request a different set of rows.

Flutter's sliver protocol and Qt's model/view, selection-model, and proxy-model separation provide useful concepts: lazy materialization, explicit viewport constraints, stable model identity, presentation ordering, measured extents, anchor preservation, and views that do not own domain data. Rats should adapt those concepts as pure collection projections rather than adopt Flutter/Qt runtime types or build one universal data model.

## What Changes

- Audit pinned Flutter sliver and Qt model/view source/documentation revisions, licenses, invariants, and attribution obligations.
- Extend viewport behavior with collection projection requests that consume an ordered snapshot of stable domain identities, renderer-supplied viewport/measurement data, bounded overscan policy, active/selection anchors, and collection generation.
- Support uniform and variable measured extents, explicit estimates for unmeasured items, deterministic visible/materialization windows, scroll-to-item intents, and anchor correction when accepted measurements arrive.
- Represent insert/remove/move/reset and reorder outcomes through generation-checked immutable collection snapshots; preserve valid active/selected/anchor identities and diagnose stale or ambiguous updates.
- Keep sorting, filtering, tree flattening, and spreadsheet domain rules in their existing pure owners; the virtualization layer consumes their ordered identity projection rather than introducing a universal proxy language.
- Keep item content, text measurement, DOM observers, Ratatui rows, native layout objects, async loading, cache eviction, and actual scroll commands renderer-owned.
- Pilot the model with a flat table and a flattened tree in Subwayrat and Meteorite, including large collections, variable measurements, reorder/removal, disabled rows, and accessibility collection metadata.
- Publish semantic parity evidence for requested identities, anchor/selection preservation, diagnostics, and generation hashes rather than requiring equal pixel/cell windows.

## Out of Scope

- A universal collection, table, tree, spreadsheet, or data-source trait that erases domain-specific identity and behavior.
- Fetching pages, database queries, async streams, filesystem access, or application cache policy.
- Sharing CSS/native/terminal text measurement, physical scrolling, scrollbar rendering, row markup, cell painting, or layout engine objects.
- Replacing existing query, tree-flattening, selection, or spreadsheet reducers.
- Claiming that renderers with different viewport units and item measurements must materialize pixel-identical ranges.

## Impact

- **Files**: Ratcore viewport/virtual collection modules, table/tree adapters in both renderer stacks, semantic collection projections, fixtures/replay evidence, viewport/invariant/parity documentation, and a new virtualized-collections specification.
- **Dependencies**: no Flutter, Qt, DOM observer, layout engine, async runtime, Dioxus, or Ratatui dependency enters Ratcore.
- **Coordination**: this change depends on semantic identity/value types and the semantic-tree contract. It consumes existing query/tree ordered projections and must coordinate with spreadsheet address typing without conflating item and coordinate identities.
- **Testing**: uniform/variable extent properties, overscan and anchor behavior, large/empty collections, dynamic updates, stale measurements/generations, selection preservation, adapter parity, accessibility metadata, dependency boundaries, focused packages, and Cairn gates.
