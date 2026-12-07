# Folio Narration Simulation Specification Delta

## Purpose

Proves `rats-sim` on Folio's narration state machine by making the Folio-owned Rust narration model the single decision authority and encoding historical ordering bugs as shrunk regression fixtures.

## ADDED Requirements

### Requirement: Folio narration model is the decision authority

r[folio_narration_sim.model_authority] Folio narration decisions for playback state, pending and retried seeks, voice preparation and switching, playback speed, sleep timers, buffering, chapter rollover, media-button play and pause, audio focus loss and gain, and speaker fallback MUST be made by a pure Rust module under `mobile/folio/app/src/narration/`, and `AudioService.java` MUST only forward facts and execute returned commands for those decisions.

#### Scenario: Java holds no duplicate focus rule

r[folio_narration_sim.model_authority.scenario]
- GIVEN the cutover for the audio-focus decision group
- WHEN `onAudioFocusChange` receives a transient loss while the user has paused
- THEN the service MUST forward the fact to the Rust model and execute only its returned commands, and no Java branch MUST decide whether to resume.

### Requirement: Narration inputs are injected

r[folio_narration_sim.injected_inputs] Folio's narration and `Listening` models MUST receive request identities, platform playback capability, and time as inputs, and MUST NOT read a process-global counter, `cfg!(target_os)`, or an ambient clock inside their transitions.

#### Scenario: Host and device produce the same transitions

r[folio_narration_sim.injected_inputs.scenario]
- GIVEN the same injected request IDs, capability flag, and fact sequence
- WHEN the model runs in a host test and in an Android instrumentation test
- THEN both MUST produce the same command sequence.

### Requirement: Narration invariants under simulation

r[folio_narration_sim.properties] Folio MUST declare `rats-sim` invariants that a user Pause is never overridden by focus regain or buffering completion, Resume stays available while paused with a pending seek, a voice switch preserves position, speed, and unfinished seeks, reselecting the current voice cancels a pending switch, Read here cancels pending seeks, and stale `position_request` events never move the visible cursor; the simulation MUST explore these with lifecycle facts and late effect completions.

#### Scenario: Focus regain after a user pause

r[folio_narration_sim.properties.scenario]
- GIVEN playback, a transient focus loss, a user Pause, and then focus regain
- WHEN `rats-sim` explores all interleavings of these with a pending buffer completion within budget
- THEN no explored trace MUST reach a playing state without a later user Resume.

### Requirement: Historical bugs are shrunk regression fixtures

r[folio_narration_sim.regression_corpus] For each of `af783d1`, `7e04371`, `63607e1`, `f82f753`, `a1c295a`, `554cf20`, `fc4994d`, and `3909763`, Folio MUST check in a `rats-sim` fixture that fails against a model mutant reintroducing that bug and passes against the fixed model, and each fixture MUST be the shrinker's output, not a hand-written script.

#### Scenario: A reintroduced focus bug is caught and shrunk

r[folio_narration_sim.regression_corpus.scenario]
- GIVEN a mutant that resumes on focus gain regardless of a user Pause (`af783d1`)
- WHEN the simulation runs within budget
- THEN it MUST report the user-pause invariant and emit a fixture of at most the steps needed to show the bug, which MUST pass on the fixed model.

### Requirement: Device evidence is still required

r[folio_narration_sim.device_evidence] Each decision-group cutover MUST be verified on an Android device or isolated emulator with the matching `mobile/folio/app/android-test/LISTENING.md` steps, and simulation results MUST NOT be reported as device evidence.

#### Scenario: A host-only cutover is not complete

r[folio_narration_sim.device_evidence.scenario]
- GIVEN a decision group whose host simulation passes but whose `LISTENING.md` steps were not run
- WHEN the change's tasks are reviewed
- THEN that group's cutover task MUST remain unchecked.
