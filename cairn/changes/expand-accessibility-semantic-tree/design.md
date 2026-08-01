## Context

The current focus core answers which focusable node is active and how traversal behaves. Accessibility output needs a broader tree: a dialog description may never receive focus; a tree item needs level, position, and set size; a progress indicator needs value metadata; and an action exposed to assistive technology must obey the same enablement policy as keyboard or pointer activation.

The design must serve three unequal targets truthfully. Meteorite maps semantic projections to DOM/ARIA and browser focus behavior. Subwayrat can provide focus styling and structured announcements but cannot promise a browser/native accessibility tree. A future Iced shell may map the same semantics into AccessKit-owned nodes, bounds, and actions. Those mappings must not force platform vocabulary or geometry ownership into Ratcore.

## Source adoption decision

Before implementation, record immutable revisions or dated standards snapshots, license terms, and copied-versus-adapted status for each source.

| Source | Concepts to adopt or adapt | Concepts to reject |
| --- | --- | --- |
| WAI-ARIA APG | Widget role/state/keyboard expectations, naming relationships, live-region discipline | Treating ARIA attributes as the renderer-neutral model or claiming ARIA alone proves usable behavior |
| React Aria / React Stately | Separate behavior/state from markup, stable collection keys, explicit interaction and accessibility props | React hooks, synthetic events, DOM refs, or lifecycle as Ratcore contracts |
| AccessKit | Stable node IDs, semantic properties/actions, incremental tree updates, platform adapter ownership | AccessKit types in Ratcore or assuming every platform supports every property/action |
| Xilem / Masonry | Separate semantics pass, explicit invalidation/update phases, widget-owned platform projection | A universal Rats widget tree, framework lifecycle, paint/layout contexts, or mutation capabilities in Ratcore |

Any copied source must be identified and retain the applicable notice. Original value models and adapters are preferred.

### Recorded source identities and implementation outcome

The completed audit is recorded in `docs/accessibility-semantics.md`. It pins WAI-ARIA APG at `7e4034b262bc0d25332e330d8a582aaf34113829`, React Spectrum at `d038f46152341b0afb15b191f34a4b60a074d7a8`, AccessKit at `9986e655acdde84755d6f54b64dad150c9e9f5f4`, and Xilem/Masonry at `78d4f4b6878a1c2e2884edd72d7ecd83f1f6f704`, with their licenses, adopted concepts, and rejected coupling. The implementation is independently authored and copies no source or test region.

The accepted implementation keeps the complete model under `ratcore::focus`, projects checked DOM records in `met-widgets`, projects explicitly limited terminal summaries in `rat-widgets`, and leaves native node construction and measured bounds unimplemented and renderer-owned. Pure semantic hashes are classified separately from browser, screen-reader, terminal-native, and native-platform runtime evidence.

## Decisions

### 1. Keep focus and semantics distinct but linked

**Choice:** The semantic tree includes focusable and non-focusable nodes. Focus nodes may reference semantic nodes through typed identities or checked mapping records, and validation rejects missing, duplicate, or role-incompatible links.

**Rationale:** A focus graph is optimized for traversal; an accessibility tree is optimized for meaning and relationships. Conflating them either drops descriptive content or makes non-interactive content focusable.

### 2. Use a bounded Rats semantic vocabulary

**Choice:** Define stable Rats roles, states, properties, relations, and actions needed by accepted fixtures. Include at least names/descriptions, disabled/hidden, selected/checked/expanded, current item, required/invalid, value/range, level/position/set size, owns/controls/labelled-by/described-by, activation, increment/decrement, expand/collapse, dismiss, select, and focus requests where supported.

Each renderer publishes checked support or an explicit fallback/unsupported reason. New vocabulary requires tests and adapter policy rather than silently passing unknown strings.

**Rationale:** A bounded vocabulary provides cross-renderer meaning without pretending all platform taxonomies are identical.

### 3. Project accepted state; do not create another domain model

**Choice:** Feature cores project semantic nodes from their accepted models. The semantic tree validates and assembles those projections but does not become the source of truth for selection, expansion, values, or action enablement.

**Rationale:** Accessibility must describe the UI users can operate. A mutable parallel semantic model would drift from command, focus, and renderer state.

### 4. Keep bounds and platform focus adapter-owned

**Choice:** Ratcore semantic nodes may contain logical ordering and relationships but not authoritative DOM rectangles, terminal cells, transforms, window handles, or device scale. A renderer may join its measured bounds to stable semantic IDs when constructing platform output.

**Rationale:** Browser, terminal, and native layout differ. Geometry is required by some native adapters but is evidence from the renderer pass, not shared domain truth.

### 5. Support checked full snapshots and incremental updates

**Choice:** A semantic snapshot has a generation and one root per declared surface. Incremental updates identify their base generation and add, replace, reorder, or remove nodes atomically. Validation rejects stale generations, cycles, duplicate IDs, missing parents/relations, removal of referenced nodes without corresponding repair, and multiple roots where policy allows only one.

**Rationale:** AccessKit-style incremental updates are valuable for native performance, while a deterministic full snapshot remains easy to test and suitable for terminal/DOM projections.

### 6. Route semantic actions through accepted eligibility

**Choice:** A semantic action request identifies the semantic node, action kind, optional value, and observed generation. Routing validates generation, visibility, enablement, exposed action set, and associated typed application target before returning an intent. The renderer executes no domain mutation directly.

**Rationale:** Assistive technology activation must follow the same fail-closed policy as keyboard and pointer input.

### 7. Treat renderer outputs and evidence separately

**Choice:** Meteorite emits checked ARIA attributes, relationships, live regions, and DOM event mappings. Subwayrat emits structured focus/status announcements and role/state summaries. Native adapters own AccessKit construction. Semantic replay artifacts compare stable identities, roles, states, actions, relations, diagnostics, and generation hashes; they are not visual or screen-reader runtime evidence.

**Rationale:** Truthful evidence must distinguish semantic projection from platform behavior.

### 8. Pilot representative composites

**Choice:** Use one menu/dialog fixture and one tree fixture. The slice must cover modal ownership, labels/descriptions, disabled actions, selected/expanded collection items, position/set-size, live diagnostics, accepted semantic activation, and stale/unsupported negative cases.

**Rationale:** These fixtures exercise both overlay and hierarchical semantics without migrating every component.

## Validation strategy

- Validate complete trees and deterministic ordering from plain in-memory values.
- Reject duplicate IDs, cycles, missing roots/parents/relations, invalid ranges, unsupported role/action combinations, stale generations, and focus links to rejected nodes.
- Verify incremental updates are atomic and converge to the same snapshot as full reconstruction.
- Verify semantic actions accept enabled current targets and preserve state for disabled, hidden, stale, unsupported, or malformed requests.
- Compare Meteorite and Subwayrat semantic summaries while keeping platform-specific fields and claims separate.
- Search dependency direction for Dioxus, DOM, AccessKit, Iced, Xilem/Masonry, Ratatui, terminal, window, and accessibility backend types.

## Risks / Trade-offs

- A large universal semantics schema would be difficult to keep truthful. Grow the vocabulary only from evidenced component needs.
- DOM and native accessibility trees sometimes need different grouping. Allow renderer-owned transparent/grouping nodes while preserving shared semantic identity and relations.
- Incremental update complexity can exceed current needs. Keep full snapshots authoritative and treat deltas as a checked optimization format.
- Terminal output cannot satisfy all native accessibility expectations. Keep limitations visible in capability and parity evidence.
