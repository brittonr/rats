## Context

Subwayrat stores hours, minutes, field focus, and one pending digit. Meteorite stores a valid `ClockTime` signal and uses separate native number inputs.

The calendar date-picker change excluded time input. Its decision record names partial digits, native numeric input, commit policy, and field focus as later work.

## Decisions

### 1. Keep accepted time separate from draft text

**Choice:** The model stores caller-controlled accepted `ClockTime` and bounded hour and minute drafts.

Each draft contains at most two ASCII digits. A partial or out-of-range draft does not change the accepted time.

**Rationale:** Native text entry and terminal digit entry both need temporary values that are not valid times.

### 2. Use stable field roles

**Choice:** The model uses explicit `Hour` and `Minute` roles. It does not use a numeric field index as durable identity.

The projection identifies each field by role and reports active, valid, complete, and available-action facts.

**Rationale:** Field identity must remain stable across renderer layout differences.

### 3. Normalize text and terminal input into messages

**Choice:** Browser adapters send bounded draft-replacement messages. Terminal adapters send digit, increment, decrement, and field-movement messages.

Physical key events, DOM values, selection ranges, and focus objects remain adapter facts.

**Rationale:** Shared behavior needs semantic input, not one renderer's event representation.

### 4. Keep accepted value caller-controlled

**Choice:** A complete valid candidate returns `TimeChangeProposed`. Only a commit message changes the accepted value in shared state.

Compatibility adapters can commit an accepted proposal immediately. Meteorite still waits for a changed controlled property when its public contract requires that behavior.

**Rationale:** Candidate editing and application acceptance are different operations.

### 5. Define commit, cancel, and replacement policy

**Choice:** Commit validates both drafts atomically. Cancel restores drafts from accepted time. A newer external value replaces accepted time and both drafts.

Stale generations preserve all accepted state. Invalid commits return diagnostics and preserve the drafts for correction.

**Rationale:** Atomic transitions prevent one field from committing while the other field is invalid.

### 6. Define field movement and arithmetic

**Choice:** Next and previous movement use the explicit field order. Increment and decrement wrap hours within 0–23 and minutes within 0–59.

A movement message clears renderer-local composition state but does not execute focus.

**Rationale:** The terminal behavior is useful, deterministic, and independent of terminal geometry.

### 7. Keep renderer mechanics local

**Choice:** Ratcore projects focus requests and semantic facts. Renderers own native controls, DOM focus, terminal highlighting, input-method-editor events, layout, and callbacks.

**Rationale:** Cross-renderer behavior does not require shared widgets or lifecycle code.

## Validation Strategy

- Test partial, empty, complete, invalid, and oversized drafts.
- Test field movement, increment, decrement, wrapping, commit, cancel, and external replacement.
- Compare accepted transitions, intents, diagnostics, and projections across both adapters.
- Prove that shared logic has no renderer, clock, locale, callback, executor, or I/O dependency.
- Run focused formatting, tests, lint, dependency checks, and Cairn gates.

## Risks

- Native number inputs can normalize text before Dioxus reports it. Adapter tests must record this boundary.
- Immediate terminal commit and controlled browser commit use different caller policies. Evidence must show both orders.
- Partial drafts can increase API state. Bounds and compatibility constructors must remain explicit.
