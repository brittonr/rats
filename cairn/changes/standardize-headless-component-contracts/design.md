## Context

The desired reusable seam in Rats is behavioral, not visual. Ratcore can own accepted state, validation, reducers, projections, and diagnostics. A renderer must still own event objects, component lifetime, text measurement, layout, drawing, focus APIs, and arbitrary child content. Existing cores prove the approach but do not yet provide a repeatable review checklist for a new component family.

Tabs are a bounded pilot because both UI stacks expose tab surfaces, the behavior has accessibility significance, and the state machine is representative without requiring overlay geometry or text editing. The pilot can distinguish selected content from focus, exercise stable identity under replacement, and preserve caller-owned panel content.

## Source adoption decision

Before implementation, pin source or documentation snapshots and record license/attribution status.

| Source | Adapt | Reject |
| --- | --- | --- |
| Radix UI | Compound parts, controlled-state clarity, explicit state markers, orientation/activation policy, composition without owning content | React context/hooks, JSX/DOM props, CSS data attributes as shared state, or exact internal state machines without source attribution |
| React Aria / React Stately | Separate state and interaction behavior, stable collection keys, keyboard/focus policy, accessibility projection | Browser event/ref ownership, hook lifecycle, platform strings, or mandatory collection interfaces in Ratcore |
| WAI-ARIA APG | Tabs keyboard and role/state relationships, manual versus automatic activation | Treating an example pattern as proof of implementation quality or forcing ARIA attributes onto terminal output |

Ideas should be independently expressed as Rats data and reducers unless copied code is explicitly identified and licensed.

## Decisions

### 1. Define a contract checklist, not a framework trait

**Choice:** A headless component family documents and tests these facets:

1. accepted model and construction invariants;
2. configuration and explicit policy choices;
3. stable semantic identities;
4. typed renderer-neutral intents/messages;
5. pure transition with accepted/preserved state, outputs, diagnostics, and invalidation where relevant;
6. immutable render projection with named semantic parts and caller-owned slots;
7. focus and semantic projection;
8. input normalization owned by renderer adapters;
9. renderer capabilities, fallbacks, and unsupported reasons;
10. positive, negative, and replay/fixture evidence.

No common Rust trait is required. Domain-specific types remain preferable.

**Rationale:** Conformance should improve consistency without erasing meaningful component differences or forcing framework bounds.

### 2. Keep controlled ownership explicit per component

**Choice:** Every contract states whether accepted state is reducer-owned, caller-controlled, or split. For caller-controlled changes, the transition returns a typed proposed intent and projected pending state only when explicitly supported; renderers do not silently commit application state.

The tabs pilot treats the selected tab as caller-controlled at the reusable component boundary while allowing a local Ratcore test model to apply accepted selection intents. Roving focus is interaction state and may be adapter-owned or reducer-owned according to one documented pilot policy, but it cannot become a second selected-tab source of truth.

**Rationale:** “Controlled/uncontrolled” is useful vocabulary only if authority and callback ordering are precise across Dioxus and Ratatui.

### 3. Project named semantic parts, not markup

**Choice:** A headless projection identifies parts such as tab list, tab trigger, and tab panel association, along with stable IDs, labels, selected/focused/disabled/hidden state, order, orientation, and eligible actions. Arbitrary panel content and visual wrappers remain caller-owned.

**Rationale:** Named parts allow adapters and fixtures to agree on semantics without sharing DOM tags or Ratatui rectangles.

### 4. Use stable IDs and repair dynamic state deterministically

**Choice:** Tab state stores active/focused identity rather than only vector position. Replacing the catalog validates duplicates and missing panels, preserves still-valid identities, and applies a documented nearest/first eligible repair policy or reports that no eligible tab exists. Disabled and hidden behavior is explicit for traversal and activation.

**Rationale:** Index-only state becomes stale after filtering, insertion, deletion, or reorder.

### 5. Normalize input before the reducer

**Choice:** The tabs reducer receives semantic messages such as move previous/next, first/last, focus tab, activate focused, select tab, replace catalog, and set orientation/activation policy. Dioxus and Ratatui adapters own physical key names, pointer events, prevent-default, focus calls, and coordinate routing.

**Rationale:** Equivalent user intent should be replayable without a browser or terminal.

### 6. Integrate the semantic tree rather than duplicating accessibility fields

**Choice:** Tabs project role, association, selected state, orientation, disabled state, position/set-size, focus eligibility, and activation actions through the accepted accessibility semantic-tree vocabulary. Adapters may add platform-only fields but do not independently recompute tab semantics.

**Rationale:** Headless behavior and accessibility output must describe the same accepted state.

### 7. Keep capability and divergence evidence explicit

**Choice:** The inventory records whether each renderer supports keyboard, pointer, focus, semantics, dynamic replacement, and fixture evidence for a component family. Missing behavior includes a reason and next action; semantic parity cannot be inferred from similar labels or screenshots.

**Rationale:** A template is useful only if it exposes incomplete adapters rather than creating nominal conformance.

### 8. Gate broader adoption after the tabs pilot

**Choice:** Closeout records whether the contract checklist reduced duplication and clarified boundaries. Migration of menus, listboxes/selects, dialogs, trees, tables, or date pickers requires focused follow-up Cairns or explicit extension of an already active change.

**Rationale:** One pilot cannot justify a new universal component architecture.

## Validation strategy

- Validate the inventory and reject duplicate component IDs, unknown classifications, complete claims without evidence, renderer-owned claims without reasons, and incomplete rows without next actions.
- Test tabs construction, duplicate/missing IDs, no eligible tabs, orientation, manual/automatic activation, traversal, disabled/hidden behavior, pointer focus/selection intent, and dynamic catalog replacement.
- Verify rejected messages preserve selected state and expose diagnostics.
- Compare stable tab identity, selected/focused distinction, actions, semantic nodes, and diagnostics across Meteorite and Subwayrat adapters.
- Prove arbitrary panel content, physical focus calls, geometry, markup, and drawing remain renderer/caller-owned.
- Search Ratcore for framework dependencies and generic widget/runtime traits introduced by the pilot.

## Risks / Trade-offs

- A checklist can become bureaucracy. Keep it executable through inventory validation and one concrete pilot.
- Some renderer-native primitives may provide stronger platform behavior than a shared reducer. Mark those facets renderer-owned instead of replacing them for superficial parity.
- Caller-controlled selection and reducer-owned focus can produce ordering bugs. Tests must specify dispatch, callback, model update, and focus repair order.
- Tabs may be too simple to prove overlay behavior. Do not generalize overlay placement or dismissal from this pilot.
