## Phase 1: Source audit and contract inventory

- [ ] [serial] r[headless_component_contracts.source_adoption] Record pinned Radix UI, React Aria/Stately, and WAI-ARIA APG revisions or dated snapshots, licenses, adapted ideas, rejected coupling, and attribution obligations.
- [ ] [parallel] r[headless_component_contracts.source_adoption.scenario] Verify immutable provenance and notices for copied regions, or record the tabs contract as an independently expressed implementation of documented behavior.
- [ ] [serial] r[headless_component_contracts.contract] Define the executable headless contract checklist without adding a mandatory widget, component, view, or reducer trait.
- [ ] [parallel] r[headless_component_contracts.contract.scenario] Add positive contract examples and negative examples that leak framework types, omit ownership, hide diagnostics, or recompute semantics in adapters.
- [ ] [serial] r[headless_component_contracts.inventory] Inventory shared component families and classify each as conforming, candidate, renderer-owned, intentionally divergent, or blocked with evidence and next action.
- [ ] [parallel] r[headless_component_contracts.inventory.scenario] Reject duplicate IDs, unknown classifications, unsupported rows without reasons, complete rows without evidence, and incomplete rows without next actions.

## Phase 2: Tabs pure contract

- [ ] [serial] r[headless_component_contracts.tabs_model] Define stable tab/panel identities, catalog validation, selected/focused distinction, orientation, activation policy, disabled/hidden state, and caller-owned content slots.
- [ ] [parallel] r[headless_component_contracts.tabs_model.scenario] Test valid catalogs and duplicate, empty, missing-panel, invalid-selection, no-eligible-tab, and contradictory state cases.
- [ ] [serial] r[headless_component_contracts.tabs_reducer] Add semantic tab messages and deterministic transitions for navigation, focus, activation, selection intent, policy changes, and catalog replacement.
- [ ] [parallel] r[headless_component_contracts.tabs_reducer.scenario] Test manual/automatic activation, horizontal/vertical traversal, Home/End, disabled/hidden skipping, identity preservation, repair, rejected activation, and callback ordering.
- [ ] [serial] r[headless_component_contracts.tabs_projection] Project named tab-list/tab/tab-panel parts plus shared focus and semantic-tree output without markup, layout, styles, or child content.
- [ ] [parallel] r[headless_component_contracts.tabs_projection.scenario] Verify roles, associations, selection, focus, orientation, position/set-size, eligible actions, diagnostics, and deterministic ordering.

## Phase 3: Renderer adapters and evidence

- [ ] [serial] r[headless_component_contracts.tabs_adapters] Adapt Meteorite tabs and a focused Subwayrat tabs surface to the same pure contract while preserving local lifecycle, event, focus, layout, drawing, and content ownership.
- [ ] [parallel] r[headless_component_contracts.tabs_adapters.scenario] Normalize equivalent keyboard and pointer intents and compare accepted identities, selection proposals, focus, semantics, and diagnostics across renderers.
- [ ] [serial] r[headless_component_contracts.tabs_evidence] Add shared normal, disabled, hidden, empty, replacement, narrow, manual, automatic, and negative fixtures/replay evidence.
- [ ] [parallel] r[headless_component_contracts.tabs_evidence.scenario] Reject stale fixture IDs, missing renderer capabilities, unsupported claims without reasons, and visual-only evidence presented as behavioral parity.

## Phase 4: Boundary and promotion gate

- [ ] [parallel] r[headless_component_contracts.boundary] Prove Ratcore tabs and contract inventory contain no React, Radix, Dioxus, DOM, Ratatui, terminal, CSS, component lifecycle, text-measurement, or renderer-owned geometry types.
- [ ] [parallel] r[headless_component_contracts.boundary.scenario] Exercise all model, transition, projection, semantics, and diagnostics paths from plain in-memory tests.
- [ ] [serial] r[headless_component_contracts.promotion_gate] Record whether the tabs pilot reduced duplicated behavior and improved semantic parity, and identify focused follow-up families without automatically migrating all widgets.
- [ ] [parallel] r[headless_component_contracts.promotion_gate.scenario] Verify tabs success does not authorize a universal widget trait or unreviewed migration of another component family.
- [ ] [serial] r[headless_component_contracts.verification] Update invariant, accessibility, fixture, parity, and showcase evidence; run focused formatting, Ratcore, Meteorite tabs/widgets, Subwayrat tabs/showcase, metadata, hygiene/quality, dependency searches, and Cairn validation/gates.
