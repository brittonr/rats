## Why

Rats already shares substantial widget behavior through Ratcore, but each feature exposes a different combination of model, command, reducer, projection, focus metadata, hit geometry, callbacks, and diagnostics. Meteorite also wraps Dioxus primitives while Subwayrat widgets often combine state, layout, and rendering locally. Without a documented headless component contract, new cross-renderer components can either duplicate behavior or over-generalize renderer details into Ratcore.

Radix UI, React Aria/React Stately, and WAI-ARIA Authoring Practices demonstrate useful patterns: behavior separated from markup, explicit controlled state, stable collection identity, compound parts, typed interaction state, focus policies, and renderer-owned composition. Rats should adapt the patterns, not React hooks, DOM props, or a universal widget framework.

## What Changes

- Audit pinned Radix UI, React Aria/React Stately, and WAI-ARIA APG source/documentation revisions, licenses, component behavior, and attribution obligations.
- Define a Rats headless component contract template covering accepted model/configuration, stable identities, typed intents/messages, deterministic transition output, render projection, named parts and caller-owned slots, focus/semantic projection, diagnostics, and renderer capability metadata.
- Inventory existing shared component families and classify each as conforming, candidate, renderer-owned, intentionally divergent, or blocked, with evidence and next actions.
- Require every candidate to state ownership policy, keyboard and pointer policy, disabled/hidden behavior, focus behavior, dynamic collection repair, unsupported renderer behavior, and negative diagnostics instead of inheriting implicit framework defaults.
- Pilot the contract on tabs: stable tab/panel identities, selected and focused tab distinction, manual or automatic activation, orientation, disabled/hidden tabs, Home/End/arrow navigation, catalog replacement, typed selection intents, and caller-owned panel content.
- Adapt Meteorite tabs and a Subwayrat tabs showcase/widget path to the same Ratcore tab behavior while retaining Dioxus/Ratatui markup, layout, styling, event lifetimes, and content ownership locally.
- Publish fixture/replay evidence showing semantic parity rather than markup or pixel identity.

## Out of Scope

- Introducing one universal `Widget`, `Component`, `View`, reducer-output, property-bag, or renderer trait.
- Moving RSX, DOM attributes, Dioxus signals/hooks, Ratatui widgets/buffers, CSS, terminal layout, component lifecycle, or arbitrary child content into Ratcore.
- Reimplementing Dioxus primitives wholesale or replacing renderer-native primitives when their behavior is intentionally platform-owned.
- Migrating every existing component in this change; only tabs are an implementation pilot and the inventory provides later decisions.
- Defining a universal overlay positioning, text measurement, form validation, or async data-loading system.

## Impact

- **Files**: Ratcore headless-contract inventory and tabs core, Meteorite tabs adapter, a focused Subwayrat tabs path/showcase, shared fixtures/replay evidence, invariant documentation, and a new headless-component specification.
- **Dependencies**: no Radix, React, React Aria, browser, Dioxus, or Ratatui dependency enters Ratcore; no direct external framework dependency is required by the pilot.
- **Coordination**: this change depends on semantic identifiers, the accepted semantic-tree contract, and the typed application-runtime transition shape. It must consume, not duplicate, those contracts and should reuse the renderer-specific Dioxus binding where useful.
- **Testing**: inventory validation, pure tabs transitions, keyboard/pointer normalization, dynamic catalog repair, semantic output, adapter parity, unsupported-capability diagnostics, dependency-direction checks, focused package tests, and Cairn gates.
