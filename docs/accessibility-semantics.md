# Accessibility semantic tree evidence

This document records implementation and closeout evidence for `r[accessibility_semantics.*]`. Rats now has a bounded renderer-neutral semantic projection that complements, rather than replaces, the focus graph. It is semantic evidence only: browser attributes, terminal summaries, and native accessibility runtime behavior remain renderer-owned and are not treated as equivalent.

## Source adoption record

The implementation is independently authored. No source or test region was copied, so licenses are provenance records rather than vendored notices. A future copy must identify its exact region and preserve the applicable notice.

| Source | Immutable identity and license | Concepts adapted | Coupling rejected |
| --- | --- | --- | --- |
| WAI-ARIA Authoring Practices | `w3c/aria-practices` revision `7e4034b262bc0d25332e330d8a582aaf34113829`; W3C Software and Document License | Dialog/menu/tree naming, selected/expanded/disabled state, collection position, relationships, action eligibility, and restrained live announcements | ARIA attribute strings as Ratcore types, browser focus APIs, and the claim that valid attributes prove usable screen-reader behavior |
| React Aria and React Stately | `adobe/react-spectrum` revision `d038f46152341b0afb15b191f34a4b60a074d7a8`; Apache-2.0 | Separate accepted state/behavior from markup, stable collection keys, explicit accessibility projections, and controlled interaction state | React hooks, synthetic events, DOM references, component lifecycle, and framework state as shared contracts |
| AccessKit | `AccessKit/accesskit` revision `9986e655acdde84755d6f54b64dad150c9e9f5f4`; Apache-2.0 OR MIT, with Chromium-derived regions separately covered by `LICENSE.chromium` | Stable node IDs, complete trees, incremental updates, semantic actions, and renderer/platform adapter ownership | AccessKit node/action types, integer node IDs, platform adapters, geometry, and assumptions of uniform platform support in Ratcore |
| Xilem and Masonry | `linebender/xilem` revision `78d4f4b6878a1c2e2884edd72d7ecd83f1f6f704`; Apache-2.0 | A semantics pass separate from layout/paint and explicit invalidation/update phases | Xilem/Masonry widget trees, mutation contexts, lifecycle, paint/layout contexts, and a universal Rats widget trait |

This satisfies `r[accessibility_semantics.source_adoption]`: ideas are attributed and pinned, copied regions are explicitly none, and framework behavior is not represented as Rats source adoption.

## Pre-change capability baseline

Before this change:

| Surface | Existing behavior | Missing behavior or unsupported claim |
| --- | --- | --- |
| Ratcore focus | `FocusGraph` represented scopes, focusable nodes, role labels, traversal, modal traps, active focus, and one active-node announcement. | Non-focusable descriptions/headings, relationships, collection metadata, values, available semantic actions, multiple surfaces, full snapshots, and deltas were absent. |
| Meteorite | Command palette emitted `listbox`/`option`, selected, and disabled attributes; tree emitted `tree`/`treeitem` and expanded state; selected widgets emitted alert/status roles. | No shared semantic identity, relation/value/collection adapter, common validation, or generation/action gate. Existing DOM output was not browser/screen-reader runtime proof. |
| Subwayrat | Shared focus projection emitted active role/label, focus style token, status text, and shortcuts. Widgets had renderer-local state and announcements. | No non-focusable semantic tree, relationships, collection/value summary, semantic action channel, or native accessibility API. Terminal text was not equivalent to browser/native accessibility. |
| Fixtures/evidence | Shared showcase and replay fixtures described visual/application states. | Accessibility roles/states had no dedicated deterministic semantic fixture hash or evidence classification. |
| Native renderer | No maintained native accessibility adapter exists. | AccessKit/native platform behavior, measured bounds, screen-reader smoke, and platform support remain unverified. |

## Bounded vocabulary and model

`r[accessibility_semantics.vocabulary]` is implemented by typed enums rather than arbitrary strings:

- roles: application, dialog, menu/menu item, tree/tree item, tab list/tab/tab panel, heading, description, button, progress, status, and group;
- states: disabled, hidden, selected, checked/mixed, expanded, current item/page/step, required, and invalid;
- properties: name, description, integer range or text value, collection level/position/set size, and live announcement;
- relations: owns, controls, labelled-by, and described-by;
- actions: activate, increment, decrement, expand, collapse, dismiss, select, focus, and set value.

`SemanticRendererTarget` publishes direct, summary, unsupported, or unverified support with a mandatory reason for every non-direct mapping. Meteorite role/state/property/relation records are direct semantic projections, while DOM event normalization and browser assistive-action runtime remain unverified. Subwayrat role/state/property/relation output is a structured summary and has no native semantic action channel. Native accessibility mappings are unverified until a renderer-owned adapter and runtime receipt exist. Invalid role/state/action combinations, malformed values, and missing support reasons return stable diagnostics.

For `r[accessibility_semantics.tree]`, `SemanticSnapshot` contains generation, declared surfaces/root nodes, ordered parent links, stable `SemanticNodeId`, role/name/description, accepted state, value, collection metadata, relationships, typed action-registry targets, announcement metadata, and explicit `FocusNodeId` links. Non-focusable headings and descriptions are first-class nodes. Domain selection, expansion, values, and enablement remain feature-owned accepted state.

Virtualized table/tree adapters preserve level, position, set size, selection, expansion, and disabled facts separately from visual materialization as documented in `docs/virtualized-collections.md`. Meteorite's current all-row tree pilot can expose full semantic metadata while requesting a smaller visual window. Subwayrat records reasoned materialized-only semantics because terminal output has no native offscreen semantic collection. Neither projection promotes browser/screen-reader or terminal-native runtime status.

The bounded tabs contract in `docs/headless-component-contracts.md` adds tablist, tab, and tabpanel semantic nodes from the same accepted projection used by both thin adapters. It exposes selected state, disabled/hidden state, visible collection position/set size, focus links, focus/select/activate actions, and stable tab-to-panel `Controls` associations. Meteorite maps the new roles to `tablist`, `tab`, and `tabpanel`; Subwayrat can render labels/focus from the same projection. Checked hashes prove semantic identity only—physical browser focus, screen-reader behavior, and terminal-native accessibility remain partial or unsupported as recorded in the headless capability inventory.

## Validation, updates, and actions

`r[accessibility_semantics.validation]` rejects empty/duplicate identities, missing or invalid roots/surfaces/parents/relations, parent and relation cycles, duplicate sibling order, missing names, malformed values/collections/announcements, incompatible states/actions, empty action targets, duplicate focus links, missing focus nodes, and incompatible focus roles. Diagnostics sort by stable code and subject. `SemanticTree::replace` preserves the previous complete snapshot on every rejection.

`r[accessibility_semantics.incremental_updates]` supports atomic add, replace, reorder, and remove batches with an observed base generation and advancing publication generation. Stale generations, duplicate operations, unknown nodes, dangling relationships/parents, root removal, and cyclic replacements preserve the accepted snapshot. Tests prove an accepted add converges byte-for-byte with equivalent full reconstruction.

`r[accessibility_semantics.action_routing]` checks observed semantic generation, node existence, visibility, enablement, exposed action, typed action-registry target, and optional value bounds before producing `SemanticActionIntent`. Disabled, hidden, stale, unknown, unsupported, missing-value, and out-of-range requests return diagnostics and no intent. In the contextual workspace pilot, that accepted `ActionId` is subsequently normalized as `ActionActivationSurface::Semantic` and independently revalidated against the current action-routing generation before any typed runtime message is emitted. Keyboard activation may reach the same boundary only after the separate generation-bound key-sequence resolver returns an `ActionId`; semantic action eligibility and key binding resolution remain independent inputs to contextual routing (see `docs/layered-key-sequence-resolution.md`). Semantic eligibility and contextual ownership are distinct fail-closed gates. The semantic projection never mutates application state.

## Renderer adapters and native join boundary

For `r[accessibility_semantics.adapters]`:

- `met_widgets::project_dom_semantics` maps checked roles, names/descriptions, selected/checked/expanded/disabled/hidden/current/required/invalid states, relationships, collection positions, ranges, actions, and live-region metadata into Meteorite-owned DOM role/attribute records. Invalid snapshots emit no partial DOM records.
- `rat_widgets::project_terminal_semantics` emits stable role/name/state/relation/action summaries and structured status announcements. Every output states that terminal summaries are not a native accessibility tree or screen-reader runtime receipt.
- `iced_widgets::semantics::project_iced_semantics` delegates to `project_semantic_summary` for the `IcedNative` target and carries each node by stable identity with the shared role, name, state, relations, and actions. Invalid snapshots emit no nodes and the shared issues. Every output states that the pinned Iced release exposes no accessibility API, so it is not a native accessibility tree or screen-reader runtime receipt. Iced maintainers own it and the Iced keyboard path.
- `NativeSemanticJoinKey` contains only accepted generation and semantic node identity. A future native renderer joins measured bounds, platform focus, and platform node/action objects locally. Ratcore contains none of those values or types.

Shared identities, names, roles, states, relations, actions, diagnostics, and generations agree across adapters. DOM attribute spelling and terminal presentation remain local. Native behavior remains unverified.

The deferred candidate in `docs/scene-intent-evaluation.md` follows the same separation. A test-only scene item may correlate to an accepted semantic ID, but paint order/groups never become the accessibility hierarchy and scene geometry never supplies roles, names, states, relationships, or actions. Invisible semantic nodes and decorative paint items remain valid independent projections; the evaluation exports no scene API.

## Deterministic fixture evidence

`r[accessibility_semantics.fixture_evidence]` uses semantic-only fixtures distinct from visual snapshots and runtime receipts:

| Fixture | Generation | Covered semantics | BLAKE3 semantic snapshot hash | Evidence class |
| --- | ---: | --- | --- | --- |
| `accessibility.menu-dialog` | 1 | Dialog labelled/described relationships, non-focusable heading/description, menu collection, selected and disabled items, focus links, progress range/actions, polite status announcement | `e169ff2fa51404a32e488b3a1f57c40c450f7d51e449800124d71d0d41aceff8` | semantic projection only |
| `accessibility.tree` | 7 | Tree/tree items, levels, positions, set size, selection, expansion/collapse, nested item, focus links, action targets | `8f910f79fffcf4203503c776078dbf4e3194059a329a31db27eb6cf94227f779` | semantic projection only |

Checked hash tests fail on fixture drift. Evidence validation rejects stale generation/hash, browser/native classification without an external runtime receipt, and non-direct renderer support without a reason. Action tests separately prove a disabled fixture action cannot bypass accepted enablement.

## Purity and dependency boundary

`r[accessibility_semantics.boundary]` keeps construction, validation, updates, action routing, support policy, and hashes in plain in-memory Ratcore values. The semantic source tree contains no Dioxus, DOM-attribute, AccessKit, Iced, Xilem/Masonry, Ratatui, Crossterm, browser, screen-reader, filesystem, process, clock, executor, or platform accessibility type. Ratcore retains only its existing BLAKE3 dependency. `ratcore/check-accessibility-semantics.sh` verifies these source and metadata boundaries and rejects renderer geometry/native-node types in the semantic core.

## Platform evidence status

| Target | Semantic projection | Runtime/platform evidence | Truthful limitation |
| --- | --- | --- | --- |
| Meteorite DOM | complete for bounded fixtures | complete for the exact pinned Chromium 149 bounded AX-tree runtime receipt; screen reader remains untested | See `docs/browser-accessibility-runtime.md`; one headless Chromium tree does not prove screen-reader, native, cross-browser/platform, or certification behavior. |
| Subwayrat terminal | complete structured summary | unsupported as a native accessibility tree | Role/status text is useful but not platform accessibility equivalence. |
| Iced native | complete shared-data projection for tabs, date picker, tree, and listbox | unsupported: the pinned Iced release exposes no accessibility API | Evidence built from Iced rows is semantic-projection evidence only. The revisit trigger is an Iced release that exposes an accessibility API, adopted by a separate Cairn. |
| Native accessibility | join key and support boundary only | unverified; no adapter or runtime | A future AccessKit dependency and measured bounds belong to a renderer package and focused Cairn. |

Subwayrat colour degradation adds a text-cue rail for the terminal renderer:
focus uses bold plus underline and `[*]`, error/warning use bold and `[!]`,
success uses `[+]`, selection uses reverse video and `[>]`, and disabled text
uses `[-]`. The starter prints those cues in its status line and keeps them
when `NO_COLOR` removes every role colour. This is non-colour meaning
preservation, not a native accessibility-tree claim.

## Verification

For `r[accessibility_semantics.verification]`, focused evidence covers complete snapshots, malformed trees, atomic replacement/update rollback, full/delta convergence, action eligibility, deterministic hashes, evidence misclassification, Meteorite DOM mapping, Subwayrat terminal summaries, and native limitations. The Cairn delta uses the required explicit `ADDED Requirements` operation; proposal/design/tasks gates, strict validation, semantic sync, and archive pass with the checked-in generated policy. Validation commands and remaining quality/platform blockers are recorded in `docs/workspace-validation.md`. Pure projection completion does not promote browser, screen-reader, terminal-native, or native platform runtime status. The separate rail in `docs/browser-accessibility-runtime.md` now advances only the exact pinned Chromium bounded accessibility-tree scope. Screen-reader, assistive-action, native, physical-focus, cross-browser/platform, and certification statuses remain unsupported or untested. In daemon/service-backed applications, semantic navigation and action outputs also remain controlled requests under the downstream reading-context and authorization owner described in `docs/downstream-application-authority.md`.
