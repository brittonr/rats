# Prompt Completion Sessions Specification Delta

## Purpose

Defines renderer-neutral prompt sessions with supplied completion, history, and validation snapshots while keeping text controls, providers, persistence, and effects application- or renderer-owned.

## ADDED Requirements

### Requirement: Emacs prompt source adoption record

r[prompt_completion.source_adoption] The system MUST record a reviewed immutable GNU Emacs source or documentation identity, applicable license, adopted minibuffer, completion, and history concepts, rejected recursive/dynamic/runtime behavior, copied regions if any, and attribution obligations before behavior is represented as an Emacs adaptation.

#### Scenario: Prompt semantics do not hide GPL copying

r[prompt_completion.source_adoption.scenario]
- GIVEN GNU Emacs informs prompt-session behavior
- WHEN source-adoption evidence is reviewed
- THEN the evidence MUST distinguish independently implemented semantics from copied material, preserve explicitly approved notices, and reject undocumented GPL implementation copying or Emacs runtime coupling.

### Requirement: Prompt behavior inventory

r[prompt_completion.inventory] The system MUST inventory prompt, query, candidate, matching, movement, history, validation, acceptance, callback, focus, and replay ownership across Ratcore, Subwayrat, Meteorite, and application shells before promoting a shared session contract.

#### Scenario: Similar prompt UI is not assumed to share behavior

r[prompt_completion.inventory.scenario]
- GIVEN two prompt-like components display text and candidates but use different reducers, providers, lifecycle, or callbacks
- WHEN the inventory is validated
- THEN each behavior and owner MUST be classified with convergence value, incompatibility, sensitive-data policy, and next action rather than inferred from visual similarity.

### Requirement: Renderer-neutral prompt session contract

r[prompt_completion.session_contract] The system MUST define a renderer-neutral prompt session with stable identity, prompt metadata, committed input and revision, lifecycle, explicit completion, movement, history, and acceptance policies, active candidate identity, typed outputs, projections, and deterministic diagnostics.

#### Scenario: Invalid prompt state preserves the accepted session

r[prompt_completion.session_contract.scenario]
- GIVEN a candidate session has malformed identity, contradictory policy, impossible lifecycle, stale input revision, or excessive configured limits
- WHEN validation or transition runs
- THEN deterministic diagnostics MUST preserve the previous accepted session and MUST NOT focus a control, invoke a callback, or execute an effect.

### Requirement: Supplied completion snapshots

r[prompt_completion.candidate_snapshots] Completion data MUST enter Ratcore as immutable generation-bound snapshots with stable candidate IDs, labels, optional detail/group/match text, enabled or disabled reason, deterministic source order, completion status, and bounded size without provider callbacks or domain effect payloads.

#### Scenario: Stale candidate replacement cannot activate removed data

r[prompt_completion.candidate_snapshots.scenario]
- GIVEN a completion snapshot is stale, contains duplicate or empty IDs, malformed metadata, contradictory enablement, excessive entries, or removes the active candidate
- WHEN replacement is evaluated
- THEN invalid snapshots MUST be rejected atomically, valid replacement MUST repair active identity according to explicit policy, and removed or stale candidates MUST NOT activate.

### Requirement: Supplied prompt history snapshots

r[prompt_completion.history_snapshots] Prompt history MUST be supplied as a generation-bound namespaced snapshot with explicit enabled, disabled, or sensitive policy, and the pure session MUST support bounded navigation and draft restoration without owning persistence.

#### Scenario: History navigation restores the draft without storage

r[prompt_completion.history_snapshots.scenario]
- GIVEN a prompt has a current draft and an enabled supplied history snapshot
- WHEN the user navigates backward and then forward past the newest history item
- THEN the projected input MUST restore the draft deterministically, while disabled or stale history MUST report a diagnostic and Ratcore MUST NOT read or write durable storage.

### Requirement: Pure prompt transition reducer

r[prompt_completion.reducer] Prompt initialize/reset, committed input replacement, supplied snapshot replacement, candidate movement, active-candidate change, history navigation, submit, cancel, and close acknowledgement MUST be pure deterministic transitions with accepted or preserved state, typed output, diagnostics, and invalidation.

#### Scenario: Dynamic candidates repair by stable identity

r[prompt_completion.reducer.scenario]
- GIVEN filtering or supplied replacement reorders, disables, or removes candidates while one identity is active
- WHEN the reducer applies the transition
- THEN it MUST preserve the still-eligible identity or apply documented repair, MUST handle empty results explicitly, and MUST NOT retain a stale index or depend on renderer collection order.

### Requirement: Generation-checked prompt acceptance

r[prompt_completion.acceptance] Free-text and candidate acceptance MUST identify the committed text or stable candidate and observed input/candidate generation, enforce explicit empty/trim and validation state, and return typed output without authorizing or executing domain effects.

#### Scenario: Invalid acceptance remains recoverable

r[prompt_completion.acceptance.scenario]
- GIVEN a value is disabled, missing, stale, ambiguous, empty when disallowed, pending validation, or rejected by a supplied validation snapshot
- WHEN submit is requested
- THEN the prompt MUST remain recoverable and open according to policy, preserve accepted input, expose deterministic diagnostics, and MUST NOT emit a successful domain action or execute an effect.

### Requirement: Command-palette promotion adapter

r[prompt_completion.command_palette_adapter] The accepted production command-palette reducer SHALL adapt to the prompt-session contract through an action-specific wrapper without silently changing stable action identity, controlled open/select/close callbacks, fuzzy policy, disabled behavior, or contextual enablement.

#### Scenario: Promotion records policy changes

r[prompt_completion.command_palette_adapter.scenario]
- GIVEN command-palette production behavior differs from the prompt contract default
- WHEN the action-prompt wrapper is introduced
- THEN the difference MUST remain explicit configuration or receive documented migration and replay evidence, and the generic prompt MUST NOT become an alternate action registry or contextual resolver.

### Requirement: Bounded Subwayrat prompt adapter

r[prompt_completion.subwayrat_adapter] At least one maintained Subwayrat prompt path SHALL consume shared prompt transitions while keeping Ratatui rendering, text-editor cursor and selection, physical events, layout, and focus ownership in its adapter.

#### Scenario: History replacement synchronizes renderer text

r[prompt_completion.subwayrat_adapter.scenario]
- GIVEN shared history navigation changes the committed prompt input
- WHEN the Subwayrat adapter consumes the projection
- THEN visible editor text MUST synchronize deterministically and cursor repair MUST follow documented adapter policy without moving Ratatui editor or event types into Ratcore.

### Requirement: Prompt renderer projections

r[prompt_completion.renderer_projections] Meteorite and Subwayrat prompt adapters SHOULD project equivalent prompt metadata, input revision, candidate identity/order, active and disabled state, history availability, validation state, outputs, and diagnostics while retaining local composition and styling.

#### Scenario: Semantic parity does not require identical controls

r[prompt_completion.renderer_projections.scenario]
- GIVEN equivalent prompt state is displayed by DOM and terminal adapters
- WHEN each adapter renders and emits logical intents
- THEN shared identities, eligibility, transitions, outputs, and diagnostics MUST agree while markup, cells, focus calls, cursor geometry, IME, and platform event details remain local.

### Requirement: Prompt replay convergence

r[prompt_completion.replay] Prompt replay fixtures MUST delegate input, filtering, movement, active repair, history, validation, submission, and cancellation to the production prompt reducer and MUST classify whether prompt values are safe to snapshot.

#### Scenario: Sensitive prompt evidence is not leaked

r[prompt_completion.replay.scenario]
- GIVEN a prompt or history namespace is classified as sensitive or history-disabled
- WHEN replay evidence is generated
- THEN raw protected values MUST be omitted or deterministically redacted, and replay MUST NOT enable history or logging merely to satisfy snapshot assertions.

### Requirement: Prompt ownership boundary

r[prompt_completion.boundary] Ratcore prompt behavior MUST remain pure in-memory logic without completion-provider callbacks, arbitrary validators, futures, channels, filesystem, process, network, browser, clock, persistence, Dioxus, Ratatui, DOM, terminal, focus-handle, text-control, or global prompt ownership.

#### Scenario: Async completion arrives as supplied state

r[prompt_completion.boundary.scenario]
- GIVEN an application obtains candidates asynchronously or from an external resource
- WHEN prompt state is updated
- THEN the application MUST deliver an explicit generation-bound snapshot through typed update logic, and Ratcore MUST neither start the work nor observe its external handles.

### Requirement: Prompt-session verification

r[prompt_completion.verification] The prompt pilot MUST publish source-adoption, inventory, session, candidate, history, reducer, acceptance, command-palette, Subwayrat adapter, renderer projection, replay/privacy, dependency-direction, and focused package evidence before broader prompt migration.

#### Scenario: Pilot does not imply universal input migration

r[prompt_completion.verification.scenario]
- GIVEN the command-palette and one Subwayrat prompt pilot pass
- WHEN closeout evidence is reviewed
- THEN unrelated form, select, date, tag, spreadsheet, and editor components MUST remain unpromoted unless their behavior, ownership, compatibility, and evidence are explicitly evaluated.
