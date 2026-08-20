## Why

A pure animation player is useful only when renderer shells can supply time, request frames, apply semantic samples, and stop completed work. The current parity showcase samples a fixed midpoint. It does not prove a mounted lifecycle.

Rats needs one production-shaped transition in Subwayrat and Meteorite. The transition must preserve shared player state while each renderer owns its clock and visual mechanism.

## What Changes

- Move renderer implementation mapping from Ratcore into renderer-owned adapters.
- Add thin Subwayrat and Meteorite runtime adapters for the shared player contract.
- Map scheduling intents into terminal and browser lifecycle operations without moving scheduling authority into Ratcore.
- Animate one mounted-tabs selection transition through both renderer paths.
- Define replacement behavior for rapid accepted tab-selection commits.
- Prove reduced-motion, cancellation, cleanup, missing capability, and stale-time behavior.
- Correct parity evidence so shared-state hashes exclude renderer implementation details.

## Out of Scope

- Pixel-identical terminal and browser output.
- Animation of downstream-authoritative application state.
- General keyframe, spring, composition, or layout-animation systems.
- A requirement that every component uses animation.
- TachyonFX, Dioxus, DOM, terminal, or clock types inside Ratcore.

## Impact

- **Files**: Ratcore compatibility and evidence code, Subwayrat tab adapters and fixtures, Meteorite mounted-tabs code, browser and terminal evidence, animation parity documentation, and renderer matrix rows.
- **Dependencies**: TachyonFX stays in a Subwayrat-owned package. Browser animation dependencies stay in Meteorite packages.
- **Testing**: mounted start, tick, replacement, completion, cancellation, cleanup, reduced-motion, capability, stale-time, and cross-renderer hash evidence.
- **Authority**: tab selection remains caller-committed shared state. Animation remains a presentation projection and cannot authorize selection.
