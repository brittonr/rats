# Table Edit Session Specification Delta

## Purpose

Defines a pure, Dioxus-free edit session for Meteorite table cells without transferring table data or application authority to the component.

## ADDED Requirements

### Requirement: Table edit ownership inventory

r[table_edit_session.inventory] The system MUST inventory cell target identity, accepted row data, draft data, callback timing, Enter, Escape, blur, focus, composition, replacement, validation, and effect ownership before migration.

#### Scenario: Immediate callback changes remain visible

r[table_edit_session.inventory.scenario]
- GIVEN the current component reports edits for each input event
- WHEN commit-only behavior is proposed
- THEN the inventory MUST record compatibility impact, migration options, callback order, examples, tests, and each intended user-visible change.

### Requirement: Stable table edit target

r[table_edit_session.identity] An edit target MUST bind a table generation, stable row identity, and stable column identity, and snapshot validation MUST reject duplicate, missing, stale, or ambiguous targets atomically.

#### Scenario: Positional compatibility cannot survive reorder

r[table_edit_session.identity.scenario]
- GIVEN a compatibility adapter derives a target from row position
- WHEN rows can reorder or a replacement generation arrives
- THEN the adapter MUST cancel or reject the edit and MUST NOT treat the same position as proof of the same row.

### Requirement: Explicit table edit model

r[table_edit_session.model] The pure edit model MUST distinguish idle and editing state and MUST store target, original value, draft value, source generation, and explicit close policy without owning accepted table rows.

#### Scenario: Draft remains separate from accepted data

r[table_edit_session.model.scenario]
- GIVEN an editing session receives valid draft input
- WHEN the draft changes
- THEN the model MUST preserve the original value and caller data until a later accepted commit proposal is applied by the caller.

### Requirement: Pure table edit reducer

r[table_edit_session.reducer] The reducer MUST process begin, draft replacement, commit, cancel, blur, and snapshot replacement through deterministic accepted or preserved session transitions with typed commit proposals and diagnostics.

#### Scenario: Enter and Escape have different outcomes

r[table_edit_session.reducer.scenario]
- GIVEN a valid editing session with a changed draft
- WHEN Enter or Escape is processed
- THEN Enter MUST follow commit policy, Escape MUST cancel without a commit proposal, and caller-owned row data MUST remain unchanged inside the reducer.

### Requirement: Meteorite table edit adapter

r[table_edit_session.adapter] Meteorite `DataTable` MUST dispatch typed edit messages and translate commit proposals into documented callbacks after reducer dispatch without exposing arbitrary writes to session state.

#### Scenario: Callback follows accepted proposal

r[table_edit_session.adapter.scenario]
- GIVEN commit produces an eligible proposal
- WHEN the component reports the proposal
- THEN dispatch MUST complete before callback execution, and rejected, cancelled, stale, or unchanged paths MUST follow documented callback policy.

### Requirement: Browser text-control boundary

r[table_edit_session.text_boundary] The Dioxus adapter MUST own composition, caret, selection, autofocus, focus movement, DOM event order, and input lifetime, while the reducer receives only bounded committed draft text and semantic edit messages.

#### Scenario: Composition does not commit early

r[table_edit_session.text_boundary.scenario]
- GIVEN browser composition is active or an input event belongs to a stale target generation
- WHEN the adapter processes the event
- THEN it MUST NOT emit a commit proposal or replace the accepted edit target with guessed input.

### Requirement: Mounted edit ordering

r[table_edit_session.ordering] The component MUST define and test dispatch, proposal, callback, caller commit, rerender, blur, cancel, and close order for its supported mounted browser scope.

#### Scenario: Blur cannot duplicate a commit

r[table_edit_session.ordering.scenario]
- GIVEN Enter commits and a related blur follows
- WHEN the mounted adapter processes both events
- THEN it MUST emit at most one commit proposal and MUST NOT apply blur policy to a closed or replaced session.

### Requirement: Table edit authority boundary

r[table_edit_session.authority] A cell commit MUST remain a typed proposal. The caller MUST own current target lookup, validation, authorization, accepted row mutation, persistence, and effects.

#### Scenario: Rejected target causes no application mutation

r[table_edit_session.authority.scenario]
- GIVEN a target is stale, missing, disabled, malformed, or unauthorized
- WHEN commit is requested
- THEN the component core MUST emit no authorized command and MUST preserve caller data with a deterministic diagnostic or rejected proposal.

### Requirement: Bounded table edit promotion

r[table_edit_session.promotion] The first reducer MUST remain a Dioxus-free `met-table` core until a second real consumer and a follow-up Cairn justify Ratcore promotion.

#### Scenario: One component does not create a shared family

r[table_edit_session.promotion.scenario]
- GIVEN the Meteorite pilot passes
- WHEN shared Ratcore status is considered
- THEN the system MUST require another consumer, cross-adapter evidence, and a headless contract review before promotion.

### Requirement: Table edit session verification

r[table_edit_session.verification] The pilot MUST publish identity, model, reducer, adapter, text-boundary, ordering, authority, compatibility, mounted, focused package, lint, and dependency evidence.

#### Scenario: Pure tests alone do not prove browser order

r[table_edit_session.verification.scenario]
- GIVEN edit reducer tests pass
- WHEN component completion is evaluated
- THEN the pilot MUST remain incomplete without mounted callback, blur, composition, close, and stale-event evidence for the supported browser scope.
