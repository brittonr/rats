# Backend-Neutral Reusable Input Specification

## Purpose

Makes reusable keymaps and widget input consume validated logical keys while keeping physical backend events, platform conventions, and action execution in their owning adapters and applications.

## ADDED Requirements

### Requirement: Reusable input coupling is completely inventoried

r[backend_neutral_input.inventory] The change MUST inventory every Crossterm, Ratzilla, DOM/Dioxus, Iced, raw-string, logical-key, keymap, default-binding, help-label, tree, leader-menu, replay, and application-dispatch input path and classify its current and final owner.

#### Scenario: Re-exported backend types remain visible

r[backend_neutral_input.inventory.scenario]
- GIVEN a reusable crate reaches Crossterm through a Ratatui re-export or a transitive keymap dependency
- WHEN coupling is inventoried
- THEN it MUST be recorded as backend coupling and MUST NOT be classified as neutral merely because the dependency is indirect or cross-platform.

### Requirement: Ratcore logical key identities are canonical

r[backend_neutral_input.logical_model] Reusable key storage, equality, hashing, sequence construction, and resolution MUST use the validated Ratcore logical key/modifier/stroke/sequence identities and MUST NOT introduce a second incompatible neutral key vocabulary.

#### Scenario: Equal display text does not merge key identities

r[backend_neutral_input.logical_model.scenario]
- GIVEN a backend code, logical key, physical location, and help label contain equal text
- WHEN a binding is constructed
- THEN only explicit adapter conversion MAY produce a logical stroke, while display text or physical location MUST NOT become logical equality by backing-value coincidence.

### Requirement: Reusable keymaps resolve logical strokes

r[backend_neutral_input.keymap] `rat-keymap` canonical maps and one-stroke compatibility resolution MUST store and accept logical strokes, preserve deterministic override/help ordering, and delegate multi-stroke application action resolution to the accepted layered binding catalog rather than retaining a competing backend-event authority.

#### Scenario: Widget compatibility map remains non-authoritative

r[backend_neutral_input.keymap.scenario]
- GIVEN a one-stroke widget map resolves a local navigation action
- WHEN an application command is requested
- THEN the local result MAY update component-local behavior but MUST NOT bypass generation-bound layered resolution, contextual routing, capability, or downstream authorization for application effects.

### Requirement: Reusable widgets contain no Crossterm input types

r[backend_neutral_input.widgets] Reusable tree and leader-key APIs, default bindings, examples, and tests MUST consume logical strokes or feature-specific logical inputs and MUST NOT import, expose, construct, or require Crossterm event/code/modifier types in their portable profiles.

#### Scenario: Tree and leader behavior is backend invariant

r[backend_neutral_input.widgets.scenario]
- GIVEN equivalent accepted logical inputs arrive from terminal and browser adapters
- WHEN tree navigation or leader-menu reduction runs
- THEN state, action, and diagnostics MUST match without inspecting the source backend event.

### Requirement: Physical event normalization remains adapter-owned

r[backend_neutral_input.adapters] Crossterm, Ratzilla, DOM/Dioxus, and experimental Iced events MUST be normalized only in their declared adapters, which MUST report unsupported event kind, composition, repeat, modifier, location, or backend capability instead of fabricating logical facts.

#### Scenario: Unsupported composition does not become a shortcut

r[backend_neutral_input.adapters.scenario]
- GIVEN a browser or graphical event is composing text, repeating under a rejected policy, or carries an unsupported key/modifier
- WHEN normalization runs
- THEN the adapter MUST return a typed unsupported diagnostic, preserve pending reusable state according to the accepted reducer contract, and MUST NOT emit a guessed logical shortcut.

### Requirement: Platform key conventions are supplied policy

r[backend_neutral_input.conventions] Default application bindings and modifier labels MUST be supplied through explicit binding catalogs, renderer capabilities, or application profiles; reusable reducers MUST NOT branch on OS names, environment variables, keyboard layout, or assumed Ctrl/Meta equivalence.

#### Scenario: macOS command convention does not rewrite shared state

r[backend_neutral_input.conventions.scenario]
- GIVEN one application profile binds an action to Meta and another binds it to Control
- WHEN the same logical action is described or invoked
- THEN each accepted catalog MUST preserve its own sequence and provenance, while Ratcore MUST NOT rewrite one modifier into the other based on the current host.

### Requirement: Crossterm compatibility is an explicit adapter

r[backend_neutral_input.compatibility] Existing terminal callers MUST receive a documented conversion path that preserves accepted press/modifier/default-binding behavior where representable, but Crossterm aliases, events, and constructors MUST NOT remain in canonical reusable signatures or become transitively enabled by browser consumers.

#### Scenario: Release and repeat compatibility remains explicit

r[backend_neutral_input.compatibility.scenario]
- GIVEN legacy terminal input contains press, release, or repeat events
- WHEN the compatibility adapter is used
- THEN accepted press behavior MUST remain mapped consistently and rejected release/repeat behavior MUST return the documented diagnostic rather than be silently treated as a press.

### Requirement: Backend-neutral input boundaries are verified

r[backend_neutral_input.verification] Closeout MUST include transitive dependency/feature checks, logical positive and malformed tests, renderer-adapter tests, tree/leader compatibility tests, shared replay evidence, browser-target compilation, native terminal package checks, and exact remaining input capability gaps.

#### Scenario: Backend-neutral logic is not universal keyboard support

r[backend_neutral_input.verification.scenario]
- GIVEN all portable input tests and selected adapters pass
- WHEN support is reported
- THEN evidence MAY claim the tested logical and adapter contracts but MUST NOT claim universal keyboard layouts, IME correctness, global shortcuts, physical-key parity, accessibility delivery, or OS-reserved binding support.
