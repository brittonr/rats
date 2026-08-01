## Why

Rats has a shared focus graph with roles, labels, traversal, traps, and announcements, but focus metadata is not a complete accessibility representation. Non-focusable headings and descriptions, ownership and labelling relationships, collection position, value/range state, checked/selected/expanded state, supported actions, and incremental tree updates are still renderer-specific or absent. Meteorite can emit ARIA, while a native Iced target would eventually need a platform accessibility tree and Subwayrat needs truthful structured announcements rather than an ARIA imitation.

WAI-ARIA Authoring Practices, React Aria, AccessKit, and Xilem/Masonry provide useful reference concepts: stable semantic node identity, explicit roles/states/actions/relations, separate accessibility and visual trees, and incremental updates. Rats should adapt those concepts into a bounded renderer-neutral semantic projection without exposing framework or platform accessibility types from Ratcore.

## What Changes

- Audit pinned WAI-ARIA APG, React Aria, AccessKit, and Xilem/Masonry source/documentation revisions, licenses, role/state vocabularies, update models, and applicable attribution before implementation.
- Extend the shared focus/accessibility capability with a renderer-neutral semantic tree containing stable node identity, parent/order, role, name, description, value, state, relations, collection metadata, available actions, and live-announcement metadata.
- Keep authoritative application state and renderer geometry outside the semantic tree; build semantic snapshots from accepted projections and join renderer-measured bounds only in renderer-owned adapters.
- Define full-snapshot and generation-checked incremental update semantics with deterministic diagnostics for duplicate nodes, cycles, missing parents or relations, stale generations, malformed values, unsupported roles/actions, and focus references to rejected nodes.
- Add action eligibility routing so a semantic action becomes a typed application intent only when the current accepted projection exposes that action.
- Expand Meteorite ARIA/live-region and Subwayrat focus/status adapters, and define an Iced/AccessKit adapter boundary without adding AccessKit or Iced to Ratcore.
- Prove the model on bounded menu/dialog and tree fixtures, including non-focusable descriptive nodes and dynamic collection state.

## Out of Scope

- Putting DOM attributes, AccessKit nodes, Iced accessibility objects, screen-reader handles, terminal handles, or platform APIs in Ratcore.
- Claiming that terminal announcements are equivalent to a native accessibility API or certifying a screen-reader/platform matrix without runtime evidence.
- Mirroring every ARIA or platform role in one universal enum; unsupported mappings remain explicit and capability-scoped.
- Inferring missing labels from rendered text, storing renderer-owned pixel/cell bounds as authoritative application state, or mutating domain state during semantic projection.
- Replacing the existing focus graph; the semantic tree complements it and validates explicit references between the two models.

## Impact

- **Files**: Ratcore focus/accessibility modules, Meteorite ARIA/live-region adapters, Subwayrat focus/status adapters, bounded chrome/tree fixtures, accessibility evidence documentation, and focus-accessibility specification deltas.
- **Dependencies**: no React, React Aria, AccessKit, Xilem, Masonry, browser, native accessibility, or renderer dependency enters Ratcore; an eventual AccessKit dependency remains confined to a native renderer package.
- **Coordination**: this change depends on semantic focus/node identities from `adopt-semantic-ratcore-identifiers`. Headless component, contextual action, and virtualized collection work may consume the accepted semantic projection but must not duplicate it.
- **Testing**: pure tree validation, incremental update and semantic-action tests, malformed graph/state cases, renderer mapping tests, replay artifacts, dependency-direction checks, focused package checks, and Cairn gates.
