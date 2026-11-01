# Headless Component Contracts Specification

## Purpose

Defines the `headless-component-contracts` capability.

## Requirements

### Requirement: Headless component contract
r[headless_component_contracts.contract] A shared headless component family MUST document accepted model invariants, configuration and state ownership, stable identities, typed intents/messages, deterministic transitions, immutable named-part projections, caller-owned slots, focus/semantic output, renderer capability metadata, diagnostics, and positive/negative evidence without requiring a common framework trait.

#### Scenario: Contract keeps behavior separate from rendering
r[headless_component_contracts.contract.scenario]
- GIVEN a component behavior is proposed for sharing
- WHEN it is evaluated against the contract
- THEN shared state, policy, intents, transitions, projections, semantics, and diagnostics MUST be explicit, while markup, buffers, styles, geometry measurement, event objects, lifecycle, and arbitrary child content MUST remain renderer-owned.

### Requirement: Component contract inventory
r[headless_component_contracts.inventory] The system MUST maintain a validated inventory classifying component families as conforming, candidate, renderer-owned, intentionally divergent, or blocked with renderer evidence, reasons for ownership/divergence, and next actions for incomplete work.

#### Scenario: Inventory cannot hide a parity gap
r[headless_component_contracts.inventory.scenario]
- GIVEN an inventory row is duplicated, uses an unknown classification, claims conformance without evidence, declares renderer ownership without a reason, or remains incomplete without a next action
- WHEN inventory validation runs
- THEN deterministic diagnostics MUST reject the row before it authorizes shared extraction or parity completion.

### Requirement: Stable tabs model
r[headless_component_contracts.tabs_model] The tabs pilot MUST define stable tab and panel identities, selected and focused tab distinction, orientation, manual or automatic activation policy, disabled and hidden state, deterministic order, caller-owned panel slots, and atomic catalog validation.

#### Scenario: Dynamic tab catalog repairs by identity
r[headless_component_contracts.tabs_model.scenario]
- GIVEN tabs are inserted, removed, reordered, hidden, or disabled
- WHEN a replacement catalog is validated
- THEN still-valid selected and focused identities MUST be preserved, invalid identities MUST follow the documented eligible-tab repair policy, and duplicate, missing-panel, contradictory, or no-eligible states MUST produce deterministic diagnostics.

### Requirement: Pure tabs reducer
r[headless_component_contracts.tabs_reducer] The tabs pilot MUST process renderer-neutral navigation, focus, activation, selection, policy, and catalog-replacement messages through deterministic transitions that distinguish accepted state, preserved state, typed caller intents, diagnostics, and invalidation where applicable.

#### Scenario: Activation policy is explicit
r[headless_component_contracts.tabs_reducer.scenario]
- GIVEN horizontal or vertical tabs use manual or automatic activation and include disabled or hidden entries
- WHEN previous, next, first, last, focus, or activate messages are applied
- THEN traversal and selection intent MUST follow the configured policy, skip ineligible entries, preserve state on rejected activation, and return deterministic diagnostics.

### Requirement: Named tabs projection
r[headless_component_contracts.tabs_projection] The tabs pilot SHALL project ordered tab-list, tab-trigger, and tab-panel association parts with stable identity, label, selected/focused/disabled/hidden state, orientation, position/set-size, eligible actions, diagnostics, and caller slot identity without renderer markup or geometry.

#### Scenario: Projection feeds renderer and semantics consistently
r[headless_component_contracts.tabs_projection.scenario]
- GIVEN an accepted tabs model
- WHEN visual and accessibility projections are built
- THEN both MUST describe the same identities, ordering, selection, focus, enablement, associations, and actions without independently recomputing behavior in renderer adapters.

### Requirement: Tabs renderer adapters
r[headless_component_contracts.tabs_adapters] The system SHALL provide Meteorite and Subwayrat tabs adapters that normalize physical input into shared messages and translate shared projections/intents into renderer-owned focus, callbacks, markup or cells, and caller content.

#### Scenario: Renderers share tab behavior
r[headless_component_contracts.tabs_adapters.scenario]
- GIVEN equivalent tabs state and semantic keyboard or pointer input
- WHEN Meteorite and Subwayrat adapters process the interaction
- THEN accepted identities, focus movement, selection intents, semantic output, and diagnostics MUST agree while layout, styling, event lifetime, and content rendering remain local.

### Requirement: Tabs fixture evidence
r[headless_component_contracts.tabs_evidence] The tabs pilot SHOULD publish deterministic normal, disabled, hidden, empty, dynamic-replacement, manual, automatic, narrow, and invalid-state fixture/replay evidence with explicit renderer capabilities and unsupported reasons.

#### Scenario: Visual similarity is not behavioral parity
r[headless_component_contracts.tabs_evidence.scenario]
- GIVEN two renderers display visually similar tabs but one lacks evidenced navigation, semantics, replacement, or diagnostics behavior
- WHEN fixture parity is validated
- THEN the missing capability MUST remain partial, missing, or unsupported and MUST NOT be marked complete from a screenshot alone.

### Requirement: Headless source adoption record
r[headless_component_contracts.source_adoption] The system MUST record reviewed Radix UI, React Aria/Stately, and WAI-ARIA APG revisions or dated snapshots, licenses, adapted concepts, rejected framework coupling, copied regions if any, and attribution obligations.

#### Scenario: Framework internals are not copied implicitly
r[headless_component_contracts.source_adoption.scenario]
- GIVEN source-specific behavior or implementation is used
- WHEN provenance is reviewed
- THEN immutable source identity and licensing MUST be recorded and copied code MUST retain required notices; otherwise the Rats implementation MUST be independently expressed from documented behavior.

### Requirement: Headless framework boundary
r[headless_component_contracts.boundary] Shared contract and tabs logic MUST remain pure in-memory data, validation, reduction, projection, and diagnostics without React, Radix, Dioxus, DOM, Ratatui, terminal, CSS, renderer geometry, text measurement, component lifecycle, or executor dependencies.

#### Scenario: Tabs behavior executes without UI setup
r[headless_component_contracts.boundary.scenario]
- GIVEN a tabs model, configuration, and semantic message
- WHEN transition and projection execute
- THEN all accepted state, intents, semantics, and diagnostics MUST be deterministic without mounting a component, opening a terminal, or constructing renderer widgets.

### Requirement: Bounded promotion gate
r[headless_component_contracts.promotion_gate] Closeout MUST record whether the tabs pilot reduced duplicated behavior, preserved renderer strengths, and improved semantic parity before another component family is migrated.

#### Scenario: One pilot does not create a universal framework
r[headless_component_contracts.promotion_gate.scenario]
- GIVEN the tabs pilot passes its checks
- WHEN broader adoption is considered
- THEN each additional family MUST receive a focused inventory decision or Cairn, and tabs success MUST NOT authorize a universal widget trait or wholesale primitive rewrite.

### Requirement: Headless contract verification
r[headless_component_contracts.verification] The tabs pilot MUST have paired model, reducer, projection, semantics, adapter, dynamic-catalog, fixture, boundary, source-adoption, focused package, and dependency-direction evidence before the contract is promoted.

#### Scenario: Verification distinguishes behavior from visuals
r[headless_component_contracts.verification.scenario]
- GIVEN tabs have visual snapshots but lack a pure transition, semantic, negative-state, or adapter-convergence check
- WHEN closeout is evaluated
- THEN the pilot MUST remain incomplete and visual output MUST NOT substitute for the missing behavioral evidence.

### Requirement: Listbox behavior inventory

r[listbox_model.inventory] The system MUST inventory listbox identity, catalog, query, open state, active state, selected-state authority, focus, blur, activation, overlay, replacement, semantics, and adapter ownership before migration.

#### Scenario: Pilot scope remains exact

r[listbox_model.inventory.scenario]
- GIVEN list, menu, palette, select, and completion surfaces have similar behavior
- WHEN the inventory selects pilot consumers
- THEN it MUST name the exact Meteorite and Subwayrat paths and MUST NOT classify unrelated families as migrated.

### Requirement: Stable listbox model

r[listbox_model.model] The shared listbox model MUST use stable option identities, validated catalog generation, active identity, open state, bounded query, disabled and hidden facts, explicit policy, and caller-controlled selected identity.

#### Scenario: Dynamic options repair by identity

r[listbox_model.model.scenario]
- GIVEN options are filtered, inserted, removed, reordered, disabled, hidden, or replaced
- WHEN the model accepts a valid update
- THEN it MUST preserve valid identities or apply documented eligible-option repair without using vector position as durable identity.

### Requirement: Pure listbox reducer

r[listbox_model.reducer] The listbox reducer MUST process open, close, query, traversal, focus, activation, cancellation, selection commit, and catalog replacement through deterministic accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Activation proposes controlled selection

r[listbox_model.reducer.scenario]
- GIVEN an active eligible option and caller-controlled selection
- WHEN activation occurs
- THEN the reducer MUST return a stable selection proposal, preserve selected state until commit, and reject disabled, hidden, stale, or missing options.

### Requirement: Explicit listbox policy

r[listbox_model.policy] The system MUST document traversal, wrapping, matching, disabled-option, exact-match, query-reset, blur, activation, selection-commit, and replacement policy before adapters migrate.

#### Scenario: Existing differences are resolved before migration

r[listbox_model.policy.scenario]
- GIVEN pilot consumers differ in movement, visibility, selection, or close behavior
- WHEN policy selects shared or configured behavior
- THEN tests and evidence MUST name each compatibility, callback-order, accessibility, or user-visible change.

### Requirement: Listbox projection and semantics

r[listbox_model.projection] The shared projection MUST expose control, popup, option, empty-result, and caller-slot parts with stable identity, active and selected facts, position, set size, disabled state, eligible actions, relationships, and semantic output.

#### Scenario: Visual and semantic output use one source

r[listbox_model.projection.scenario]
- GIVEN an accepted listbox model
- WHEN adapters build visual and accessibility output
- THEN both MUST consume the same option order, active identity, selected identity, disabled facts, actions, and relationships.

### Requirement: Listbox renderer adapters

r[listbox_model.adapters] Meteorite searchable select and one Subwayrat select-list adapter MUST normalize physical input into shared messages and translate shared projections and intents into local focus, scrolling, overlay, drawing, markup, and callbacks.

#### Scenario: Pilot adapters share listbox behavior

r[listbox_model.adapters.scenario]
- GIVEN equivalent model state, policy, and semantic input
- WHEN both adapters process the sequence
- THEN state, intents, projections, semantics, and diagnostics MUST agree while text controls, geometry, event objects, and presentation remain local.

### Requirement: Browser listbox event ordering

r[listbox_model.browser_ordering] The Meteorite adapter MUST define focus, blur, pointer, composition, dispatch, callback, selection-commit, and close order without moving browser event timing into the reducer.

#### Scenario: Blur does not lose pointer selection

r[listbox_model.browser_ordering.scenario]
- GIVEN pointer activation and blur occur in the same browser interaction
- WHEN the adapter normalizes the events
- THEN one eligible selection proposal MUST remain observable and blur MUST NOT commit an unaccepted or stale option.

### Requirement: Listbox framework and authority boundary

r[listbox_model.boundary] Shared listbox logic MUST remain pure and MUST NOT own text-control mechanics, focus APIs, overlay geometry, callbacks, providers, executors, clocks, I/O, payload lookup, or application authorization.

#### Scenario: Option payload stays caller-owned

r[listbox_model.boundary.scenario]
- GIVEN activation returns an option identity
- WHEN a caller receives the proposal
- THEN the caller MUST resolve current payload and authority before any effect, and the reducer MUST NOT store or execute a callback.

### Requirement: Listbox model verification

r[listbox_model.verification] The pilot MUST publish inventory, policy, model, reducer, projection, semantics, adapter, browser-ordering, boundary, mounted, focused package, lint, and dependency evidence.

#### Scenario: One adapter cannot establish shared status

r[listbox_model.verification.scenario]
- GIVEN pure tests or one mounted adapter passes
- WHEN shared status is evaluated
- THEN the family MUST remain incomplete until both named adapters and their negative behavior have direct evidence.

### Requirement: Tree interaction inventory

r[tree_interaction.inventory] The system MUST inventory every production and replay owner of tree identity, expansion, active state, selection, cancellation, navigation, repair, scroll state, focus, projection, and semantics before migration.

#### Scenario: Duplicate behavior remains visible

r[tree_interaction.inventory.scenario]
- GIVEN Subwayrat, Meteorite, and replay implement tree behavior
- WHEN the inventory classifies each state and transition
- THEN it MUST identify the authoritative owner, adapter state, duplicated decisions, compatibility surface, and migration action for each item.

### Requirement: Stable tree interaction model

r[tree_interaction.model] The shared tree model MUST use validated stable node identities, an atomic catalog generation, parent and order facts, expanded identities, active identity, disabled state, and explicit navigation policy without position-based durable identity.

#### Scenario: Invalid catalog preserves accepted state

r[tree_interaction.model.scenario]
- GIVEN a replacement has duplicate identities, missing parents, a cycle, invalid order, excessive structure, or a stale generation
- WHEN the model validates the replacement
- THEN it MUST reject the replacement, preserve the last accepted model, and return deterministic diagnostics without partial repair.

### Requirement: Pure tree reducer

r[tree_interaction.reducer] The tree reducer MUST process renderer-neutral navigation, expand, collapse, toggle, focus, activation, cancellation, and replacement messages through deterministic accepted or preserved transitions with typed intents, diagnostics, and invalidation.

#### Scenario: Collapse and replacement repair by identity

r[tree_interaction.reducer.scenario]
- GIVEN the active node becomes hidden, disabled, removed, or stale
- WHEN collapse or catalog replacement occurs
- THEN policy MUST preserve a valid identity or select the documented ancestor or eligible fallback without selecting an unrelated positional row.

### Requirement: Tree interaction policy

r[tree_interaction.policy] The system MUST document shared policy for traversal, disabled nodes, expansion, collapse, activation, cancellation, catalog replacement, active repair, and empty trees before adapters migrate.

#### Scenario: Compatibility changes are explicit

r[tree_interaction.policy.scenario]
- GIVEN current renderer and replay behavior differs
- WHEN shared policy selects one behavior
- THEN tests and evidence MUST name the selected policy and each intentional API, user-visible, semantic, or fixture change.

### Requirement: Tree projection and semantics

r[tree_interaction.projection] The shared tree projection MUST derive ordered visible rows, stable identity, level, position, set size, expanded state, active state, disabled state, eligible actions, focus facts, and semantic-tree records from accepted model state.

#### Scenario: Adapters do not recompute tree meaning

r[tree_interaction.projection.scenario]
- GIVEN an accepted tree model
- WHEN visual and accessibility adapters build output
- THEN both MUST consume the same visible order, active identity, expanded state, actions, and collection metadata without another traversal or repair policy.

### Requirement: Tree renderer adapters

r[tree_interaction.adapters] Subwayrat and Meteorite tree adapters MUST normalize physical input into shared messages and translate projections and intents into renderer-owned scrolling, focus, drawing, markup, and callbacks.

#### Scenario: Renderers share semantic transitions

r[tree_interaction.adapters.scenario]
- GIVEN equivalent accepted state and semantic input
- WHEN both adapters process the input
- THEN accepted state, typed intents, semantic projection, and diagnostics MUST agree while geometry, focus APIs, event objects, and presentation remain local.

### Requirement: Tree replay convergence

r[tree_interaction.replay] `TreeReplayTarget` MUST delegate navigation, expansion, collapse, activation, cancellation, and repair to the production tree reducer.

#### Scenario: Replay proves production behavior

r[tree_interaction.replay.scenario]
- GIVEN equivalent initial catalog, policy, and logical messages
- WHEN replay and production adapters complete the sequence
- THEN model state, intents, projections, and diagnostics MUST agree while replay bounds and assertion formatting remain replay-owned.

### Requirement: Tree authority and framework boundary

r[tree_interaction.boundary] Shared tree logic MUST remain pure in-memory behavior without renderer types, physical geometry, callbacks, executors, clocks, I/O, or authority to execute application or downstream commands.

#### Scenario: Selection remains a proposal

r[tree_interaction.boundary.scenario]
- GIVEN a user activates an eligible tree node
- WHEN the reducer accepts activation
- THEN it MUST return a typed selection proposal and MUST NOT execute a callback, read application state, or authorize an external effect.

### Requirement: Tree interaction verification

r[tree_interaction.verification] The migration MUST publish inventory, policy, model, reducer, projection, semantics, adapter, replay, boundary, focused package, lint, and dependency-direction evidence.

#### Scenario: Visual evidence cannot close behavior gaps

r[tree_interaction.verification.scenario]
- GIVEN tree output looks similar across renderers
- WHEN reducer, negative-state, semantic, or replay convergence evidence is absent
- THEN the tree family MUST remain incomplete and visual output MUST NOT substitute for missing behavior evidence.

### Requirement: Date-picker behavior inventory

r[date_picker_model.inventory] The system MUST inventory selected date, active date, displayed month, today, week start, navigation, external synchronization, focus, projection, callbacks, and renderer ownership before migration.

#### Scenario: Calendar scope remains bounded

r[date_picker_model.inventory.scenario]
- GIVEN date picker, time input, date range, recurrence, locale, and timezone features are related
- WHEN the inventory defines the pilot
- THEN it MUST limit the migration to calendar date-picker interaction and keep the other features outside the shared claim.

### Requirement: Explicit date-picker model

r[date_picker_model.model] The shared model MUST use `CalDate` for active, selected, displayed, today, and bounded date facts with explicit week-start, generation, selection ownership, and repair policy.

#### Scenario: Invalid temporal facts preserve state

r[date_picker_model.model.scenario]
- GIVEN bounds are reversed, a date is invalid or out of range, or an update generation is stale
- WHEN the model processes the facts
- THEN it MUST preserve the last accepted state and return deterministic diagnostics without reading host time or locale data.

### Requirement: Pure date-picker reducer

r[date_picker_model.reducer] The reducer MUST process renderer-neutral day, week, month, focus, activation, selection-commit, confirm, cancel, external-value, and policy messages through accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Navigation does not silently select

r[date_picker_model.reducer.scenario]
- GIVEN active date and caller-controlled selected date differ
- WHEN navigation changes the active date or displayed month
- THEN selected date MUST remain unchanged until activation proposes a date and the caller commits that proposal.

### Requirement: Explicit date-picker policy

r[date_picker_model.policy] The system MUST document selection authority, day and week movement, short-month clamping, bounds, external replacement, display synchronization, confirmation, and cancellation policy before adapters migrate.

#### Scenario: Renderer differences are explicit

r[date_picker_model.policy.scenario]
- GIVEN browser and terminal components differ in selection or display behavior
- WHEN shared policy is selected
- THEN tests and evidence MUST name each compatibility, callback-order, keyboard, accessibility, or visible change.

### Requirement: Date-picker projection and semantics

r[date_picker_model.projection] The shared projection MUST derive month label facts, weekday headers, grid slots, date cells, positions, today, selected, active, disabled, actions, focus facts, and semantic-tree output.

#### Scenario: Calendar views use one grid computation

r[date_picker_model.projection.scenario]
- GIVEN an accepted date-picker model
- WHEN terminal, browser, and semantic adapters build output
- THEN they MUST consume the same date cells, order, active and selected facts, disabled state, and actions without another calendar policy.

### Requirement: Date-picker renderer adapters

r[date_picker_model.adapters] Subwayrat and Meteorite calendar adapters MUST normalize physical input into shared messages and translate projections and intents into local focus, layout, drawing, markup, and callbacks.

#### Scenario: Renderers share calendar behavior

r[date_picker_model.adapters.scenario]
- GIVEN equivalent accepted state and semantic input
- WHEN both adapters process the sequence
- THEN state, intents, calendar projection, semantics, and diagnostics MUST agree while event objects, geometry, focus APIs, and presentation remain local.

### Requirement: Controlled date-picker component boundary

r[date_picker_model.component_boundary] Meteorite MUST preserve controlled value and callback ownership, and Subwayrat MUST preserve documented local compatibility through explicit proposal and commit adaptation.

#### Scenario: Callback order follows accepted transition order

r[date_picker_model.component_boundary.scenario]
- GIVEN activation proposes an eligible date
- WHEN an adapter reports and commits the value
- THEN reducer acceptance MUST occur before callback execution, and rejected dates MUST produce no callback or selected-state mutation.

### Requirement: Date-picker framework and authority boundary

r[date_picker_model.boundary] Shared date-picker logic MUST remain pure and MUST NOT own clocks, locale or timezone discovery, renderer types, callbacks, executors, persistence, I/O, scheduling, or application authorization.

#### Scenario: Date intent is not an application command

r[date_picker_model.boundary.scenario]
- GIVEN the reducer returns a selected or confirmed date intent
- WHEN an application receives the intent
- THEN the application MUST attach current authority before any effect, and Ratcore MUST NOT schedule or execute that effect.

### Requirement: Date-picker model verification

r[date_picker_model.verification] The pilot MUST publish inventory, policy, model, reducer, projection, semantics, adapter, component-boundary, negative-state, focused package, lint, and dependency evidence.

#### Scenario: Calendar arithmetic alone is insufficient

r[date_picker_model.verification.scenario]
- GIVEN shared `CalDate` arithmetic passes
- WHEN date-picker completion is evaluated
- THEN the pilot MUST remain incomplete without transition, selection-authority, adapter, semantic, and negative-state evidence.

### Requirement: Time-input ownership inventory

r[time_input_model.inventory] The system MUST inventory accepted time, field drafts, active field, partial input, validation, commit, cancellation, external synchronization, callback order, projection, and renderer ownership before migration.

#### Scenario: Pilot scope remains exact

r[time_input_model.inventory.scenario]
- GIVEN calendar, time input, date range, duration, locale, and time-zone features are related
- WHEN the inventory defines the pilot
- THEN it MUST select the two maintained time-input adapters and MUST NOT classify the other feature families as migrated.

### Requirement: Stable time-input model

r[time_input_model.model] The shared model MUST use `ClockTime`, explicit hour and minute roles, bounded field drafts, caller-controlled accepted value, atomic generation, and explicit commit policy.

#### Scenario: Invalid draft does not corrupt accepted time

r[time_input_model.model.scenario]
- GIVEN a draft is partial, empty, oversized, non-numeric, out of range, or stale
- WHEN the model validates the input
- THEN it MUST preserve the accepted time, bound draft state, and return deterministic status or diagnostics without partial commit.

### Requirement: Pure time-input reducer

r[time_input_model.reducer] The reducer MUST process field focus, draft replacement, digit entry, increment, decrement, field movement, commit, cancel, and external replacement through deterministic accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Complete candidate remains caller-controlled

r[time_input_model.reducer.scenario]
- GIVEN both field drafts form a valid time
- WHEN commit or compatibility auto-commit policy processes the candidate
- THEN the reducer MUST return a typed change proposal and MUST change accepted time only after an explicit commit message.

### Requirement: Explicit time-input policy

r[time_input_model.policy] The system MUST document draft bounds, partial-input handling, field order, wrap arithmetic, validation timing, proposal, commit, cancel, external replacement, and stale-generation policy before adapters migrate.

#### Scenario: Existing renderer differences are explicit

r[time_input_model.policy.scenario]
- GIVEN terminal digit entry and browser number input use different event and commit behavior
- WHEN shared policy selects or configures behavior
- THEN tests and evidence MUST name each compatibility, callback-order, focus, accessibility, or user-visible change.

### Requirement: Time-input projection and semantics

r[time_input_model.projection] The shared projection MUST expose hour, separator, and minute parts with stable roles, accepted and draft values, active state, validity, completeness, eligible actions, relationships, and semantic output.

#### Scenario: Adapters do not recompute validity

r[time_input_model.projection.scenario]
- GIVEN an accepted time-input model
- WHEN visual and accessibility adapters build output
- THEN both MUST consume the same draft validity, active role, accepted value, and available actions without another validation policy.

### Requirement: Time-input renderer adapters

r[time_input_model.adapters] Subwayrat and Meteorite adapters MUST normalize physical input into shared messages and translate shared projections and intents into renderer-owned controls, focus, drawing, markup, and callbacks.

#### Scenario: Renderers share semantic transitions

r[time_input_model.adapters.scenario]
- GIVEN equivalent model state, policy, and semantic input
- WHEN both adapters process the sequence
- THEN accepted state, intents, projection, and diagnostics MUST agree while native text mechanics, focus APIs, geometry, and presentation remain local.

### Requirement: Time-input component boundary

r[time_input_model.component_boundary] The adapters MUST preserve controlled Meteorite properties and documented Subwayrat compatibility through explicit proposal and commit adaptation without exposing writable shared state.

#### Scenario: Callback order follows transition order

r[time_input_model.component_boundary.scenario]
- GIVEN a candidate is valid, invalid, canceled, replaced, or stale
- WHEN an adapter handles the transition
- THEN proposal, callback, commit, focus, and diagnostic order MUST follow the documented policy without committing rejected input.

### Requirement: Time-input framework and authority boundary

r[time_input_model.boundary] Shared time-input logic MUST remain pure and MUST NOT own renderer controls, focus APIs, callbacks, clocks, locale data, time zones, executors, I/O, persistence, or application authorization.

#### Scenario: Time proposal cannot schedule work

r[time_input_model.boundary.scenario]
- GIVEN a valid candidate produces a change proposal
- WHEN the caller receives the proposal
- THEN the caller MUST attach current authority before an effect, and the reducer MUST NOT execute a callback or command.

### Requirement: Time-input verification

r[time_input_model.verification] The migration MUST publish inventory, policy, model, reducer, projection, semantics, adapter, boundary, focused package, lint, and dependency evidence.

#### Scenario: One adapter cannot prove convergence

r[time_input_model.verification.scenario]
- GIVEN pure tests or one adapter passes
- WHEN shared status is evaluated
- THEN the family MUST remain incomplete until both adapters and negative transition behavior have direct evidence.

### Requirement: One tree focus model

r[tree_interaction.focus_model] The Meteorite tree SHALL use the roving `tabindex` as its only focus model and SHALL NOT publish `aria-activedescendant` on the tree element. `aria-selected` SHALL come from the caller-supplied `selected` identity, not from the active row. The active row SHALL be used only as the focused item.

#### Scenario: Caller selection is independent of focus

r[tree_interaction.focus_model.scenario]
- GIVEN a controlled tree with an active row and a different caller-selected row
- WHEN the tree renders
- THEN exactly the caller-selected row MUST report `aria-selected="true"`
- AND the tree element MUST NOT contain `aria-activedescendant`
- AND the active row MUST keep the roving `tabindex`

### Requirement: Tree typeahead

r[tree_interaction.typeahead] `TreeMessage::Typeahead(char)` SHALL move the active identity to the next eligible visible row whose label starts with the character, wrapping at the end and skipping disabled rows. It SHALL preserve the catalog, expansion, selection, and policy.

#### Scenario: Typeahead wraps and skips disabled rows

r[tree_interaction.typeahead.scenario]
- GIVEN an expanded tree with enabled and disabled visible rows
- WHEN a printable character is reduced
- THEN the next matching enabled row MUST become active
- AND a disabled match MUST be skipped
- AND no expansion or selection intent MUST be emitted

### Requirement: Listbox typeahead

r[listbox_model.typeahead] `ListboxMessage::Typeahead(char)` SHALL move the active identity to the next eligible, currently filtered option whose label starts with the character, wrapping at the end and skipping disabled and hidden options. It SHALL NOT replace the query. An editable combobox SHALL keep printable characters in its query, SHALL publish `aria-autocomplete="list"` and `aria-haspopup="listbox"`, and SHALL leave Home and End to the text caret.

#### Scenario: Non-editable typeahead and editable caret behavior

r[listbox_model.typeahead.scenario]
- GIVEN a listbox with an active option and a non-editable consumer
- WHEN a printable character is reduced
- THEN the next matching eligible option MUST become active and the query MUST stay unchanged
- AND in the editable Meteorite combobox Home and End MUST NOT call First or Last and MUST NOT prevent the caret default
