## Context

- `ratcore::deterministic_simulation` already separates control history (logical time, finite choice, event arbitration, effect outcome) from an immutable observer history, and keeps ChaosControl SDK types out of Ratcore. Its checked artifacts are probe BLAKE3 `6fdf8fe05c927c7daa40469f81c2559ea1f1d5a2aa505daff977f793797c0d0e` and receipt BLAKE3 `5c34442f8d9e4b53d827a6070c03f6a17559bb973c417ac8667899dd30061750`.
- `ratcore::interaction_replay` uses per-family replay targets (`TreeReplayTarget`, `CommandPaletteReplayTarget`, `WorkspaceShellReplayTarget`, `LeaderReplayTarget`, `PointerMouseReplayTarget`) rather than one universal trait.
- `docs/elm-refactor-ledger.md` fixes the transition shape `update(&mut Model, msg) -> Transition`, effects as values, external facts as messages, and forbids a universal `App`/`Runtime` trait.
- Folio's Rust `Listening` (`mobile/folio/app/src/listening.rs`) holds `pending_position`, `mode`, and a `commands: Vec<Command>` queue; `Listening::accept(&Event)` drops events whose `position_request` does not match. `AudioService.java` owns playback state, seek retry tokens, voice preparation, sleep timers, buffering, and `onAudioFocusChange`.

## Decisions

### 1. A subject value, not a trait

**Choice:** A consumer builds a `SimSubject` value that carries its own update, effect-classification, fact-to-message, and observation functions for its own types. `rats-sim` owns scheduling, recording, invariants, and shrinking. It defines no trait that an application or renderer implements as its runtime.

**Rationale:** Matches the per-family replay-target pattern and the ledger's ban on a universal `App`/`Runtime` trait while still letting one harness drive any TEA reducer.

### 2. Everything nondeterministic is a recorded choice

**Choice:** The scheduler draws every decision (next message, which pending effect resolves, its outcome, clock advance, which lifecycle fact fires) from a seeded generator and records it as a choice sequence. Replaying the choice sequence reproduces the run without the seed. The harness uses no ambient clock, thread, filesystem, or randomness.

**Rationale:** A choice sequence is what makes shrinking and byte-identical replay possible, and it is the same principle as the existing control history.

### 3. Effects stay values with an explicit lifecycle

**Choice:** Effects returned by a transition enter a pending ledger with the subject's generation. The scheduler may complete, fail, cancel, or supersede them in any order permitted by the scenario. Completions re-enter only as messages. Stale-generation completions are delivered so the subject's rejection is observable.

**Rationale:** The Folio bugs are exactly late or reordered effect completions; a harness that resolves effects in issue order would not find them.

### 4. Invariants are checked after every accepted or rejected transition

**Choice:** Invariants are named functions of `(&Model, &Observation)` with stable IDs. The first violation stops the run with step index, invariant ID, and the full choice sequence.

**Rationale:** Stable IDs let the shrinker require "the same invariant still fails", which prevents shrinking into an unrelated failure.

### 5. Shrinking works on the choice sequence

**Choice:** Delta-debugging removal of choice chunks followed by per-choice minimization toward zero, under an explicit step and replay budget. The result is a versioned text fixture: schema version, subject identity, choice sequence, expected invariant ID, and BLAKE3 of the observation trace.

**Rationale:** Choice-sequence shrinking is generic over subjects and needs no per-type shrinker. A budget keeps CI time bounded and is reported when exhausted.

### 6. Move, do not fork, the existing modules

**Choice:** `deterministic_simulation` and the replay runner move into `rats-sim` by clean cutover. Existing pilot scenarios, replay scripts, and their checked hashes must be byte-identical afterwards.

**Rationale:** Two simulation vocabularies would violate the one-convention rule and orphan existing evidence.

### 7. Folio owns its narration model; Java becomes the effect shell

**Choice:** `mobile/folio/app/src/narration/` holds Folio's narration state, messages (user commands, player facts, focus and route facts, timer ticks), and commands. `AudioService.java` forwards facts to it through the JNI bridge in `android.rs` and executes returned commands. Request IDs and the platform capability flag are injected. The Rust model becomes the single decision authority; no Java copy of those rules remains.

**Rationale:** A Rust model that only mirrors Java would be a second copy of the same decisions, which the ledger forbids, and simulation of a mirror would not prove the shipped behavior.

## Authority Boundaries

- `rats-sim` owns scheduling, choice recording, invariant evaluation, shrinking, and fixture format. It owns no application state.
- Folio owns every narration rule, EPUB position, audio file, voice, and Android API. `rats-sim` is a dev-dependency of `folio-reader` only.
- Ratcore keeps only kernel contracts; it gains no dependency on `rats-sim`.

## Non-Claims

- Simulation shows the model obeys its invariants under explored interleavings within budget; it does not prove absence of bugs, Java player behavior, or device audio behavior.
- Simulation and replay evidence never satisfy native runtime, device, visual, or host-portability grades.
- No ChaosControl, VM, or fault-injection claim.

## Failure and Rollback

- If moved hashes differ, the move is reverted and the difference investigated before any scheduler work lands on top.
- If the JNI cutover fails a `LISTENING.md` device step, the Java path for that decision is restored and the corresponding Rust rule stays host-tested only until fixed; the cutover proceeds decision group by decision group (focus, seek, voice switch, sleep, buffering) so each can be reverted alone.
- If a shrink exceeds budget, the unshrunk fixture is still emitted and the report records `budget-exhausted`.
