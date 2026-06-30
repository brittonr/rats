# Interaction Replay Specification Delta

## Purpose

Adds deterministic mouse replay fixtures and renderer snapshot artifacts for proving full mouse support.

## Requirements

### Requirement: Pointer and mouse replay fixtures
r[interaction_replay.pointer_mouse_fixtures] The system SHALL include renderer-neutral pointer and mouse replay fixtures with valid and invalid scripts covering click, double-click, context or nonprimary action, hover, wheel or scroll, drag start, captured drag update, release, cancel, selection modifiers, stale targets, disabled regions, out-of-bounds coordinates, unsupported pointer kinds, and impossible geometry.

#### Scenario: Mouse replay drives accepted widget state
r[interaction_replay.pointer_mouse_fixtures.scenario]
- GIVEN a mouse replay fixture targets a high-interaction surface with deterministic hit maps and shared pointer reducers
- WHEN valid click, wheel, hover, drag, release, and context interactions are replayed
- THEN the fixture verifies final model state, routed target IDs, interaction classes, diagnostics absence, and BLAKE3 state or snapshot evidence where artifacts are generated.

#### Scenario: Invalid mouse replay fails closed
r[interaction_replay.pointer_mouse_fixtures.invalid]
- GIVEN a mouse replay fixture contains a stale captured target, disabled hit region, missing drag start, unsupported pointer kind, out-of-bounds coordinate, or impossible geometry
- WHEN the replay runner evaluates the script
- THEN replay fails with a stable diagnostic naming the script step and issue class, and the last accepted state and snapshot evidence remain unchanged.

### Requirement: Pointer renderer snapshot artifacts
r[interaction_replay.pointer_renderer_snapshot_artifacts] The system SHOULD generate deterministic renderer snapshot artifacts or route-summary artifacts for mouse replay fixtures, with fixture ID, renderer label, adapter identity, artifact path, artifact bytes or summary content, and BLAKE3 content hash recorded for each artifact.

#### Scenario: Renderer pointer artifact binds replay output
r[interaction_replay.pointer_renderer_snapshot_artifacts.scenario]
- GIVEN a pointer replay fixture has accepted shared route outcomes and a renderer projection for DOM or TUI
- WHEN snapshot or route-summary artifacts are generated
- THEN each artifact records the fixture, renderer, adapter identity, deterministic content, and BLAKE3 hash without requiring live browser or terminal execution.

### Requirement: Full mouse support status
r[interaction_replay.full_mouse_support_status] The system MUST publish full mouse support status from replay and parity evidence, distinguishing complete support, partial support, unsupported backend capabilities, blocked surfaces, and intentionally divergent renderer behavior.

#### Scenario: Status answer cites evidence rows
r[interaction_replay.full_mouse_support_status.scenario]
- GIVEN a maintainer asks whether full mouse support is available
- WHEN the status documentation is generated or updated
- THEN it cites replay fixtures, renderer parity rows, smoke checks, unsupported reasons, and next actions instead of relying on an informal yes/no claim.
