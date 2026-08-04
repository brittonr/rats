# Mounted Meteorite Ratzilla Embedding Specification Delta

## Purpose

Corrects the descriptor-only embedding evidence boundary by requiring a real generation-bound Ratzilla terminal mount inside a Meteorite-owned Dioxus host before runtime embedding support is claimed.

## ADDED Requirements

### Requirement: Preflight and runtime outcomes remain distinct

r[meteorite_ratzilla_embedding.runtime_outcome] The system MUST distinguish pure descriptor/plan acceptance from mounting, mounted, rejected, failed, unmounting, and unmounted runtime outcomes, each bound to the current host/mount generation.

#### Scenario: Accepted descriptor is not mounted evidence

r[meteorite_ratzilla_embedding.runtime_outcome.scenario]
- GIVEN a descriptor passes pure catalog and policy validation but its DOM host is missing, detached, stale, duplicate, zero-sized, or fails backend initialization
- WHEN runtime mount is attempted
- THEN the plan MAY remain preflight-valid but runtime status MUST be non-mounted with a deterministic diagnostic and MUST NOT publish embedded browser success.

### Requirement: Real target-gated Ratzilla mount

r[meteorite_ratzilla_embedding.runtime_mount] `rat-ratzilla` SHALL expose a browser-target mount boundary that consumes an accepted current plan, locates the caller-owned host, constructs one selected backend/terminal/functional fixture surface, and returns one lifecycle owner or a typed failure.

#### Scenario: Accepted host receives one terminal surface

r[meteorite_ratzilla_embedding.runtime_mount.scenario]
- GIVEN an attached nonzero Meteorite host, current mount generation, supported DOM backend, and functionally supported fixture
- WHEN the Ratzilla mount boundary runs
- THEN exactly one nested terminal grid MUST render implementation-specific fixture content and terminal-cell input MUST remain owned by Ratzilla without Crossterm or process I/O.

### Requirement: Dioxus host lifecycle bridge

r[meteorite_ratzilla_embedding.dioxus_host] Meteorite MUST own creation, naming, layout, focus framing, and removal of the host element and MUST invoke Ratzilla mount only after DOM commit through a target-gated lifecycle bridge that cannot duplicate terminal mounts on ordinary rerender.

#### Scenario: Rerender preserves one mount

r[meteorite_ratzilla_embedding.dioxus_host.scenario]
- GIVEN a mounted embedding component rerenders or changes surrounding Meteorite state
- WHEN the Dioxus lifecycle runs again
- THEN the current host generation MUST retain one mount or perform one explicit validated replacement, and unrelated Dioxus handlers MUST NOT reinterpret terminal-cell input or mutate Subwayrat widget state.

### Requirement: Idempotent embedded cleanup

r[meteorite_ratzilla_embedding.runtime_cleanup] The embedding lifecycle owner MUST release terminal/backend state, observers, listeners, redraw work, pointer capture, callbacks, and active mount registration exactly once when mount fails partially, the host detaches, the component remounts, or unmount is requested.

#### Scenario: Removed host cannot receive later input

r[meteorite_ratzilla_embedding.runtime_cleanup.scenario]
- GIVEN a surface is mounted, partially mounted, captured, detached, or already unmounted
- WHEN Dioxus cleanup and any late callbacks run
- THEN resources MUST be released idempotently, late input MUST not mutate state, duplicate cleanup MUST not panic, and bounded cleanup failure MUST remain non-passing evidence.

### Requirement: Mounted embedding evidence

r[meteorite_ratzilla_embedding.runtime_evidence] Embedded runtime support MUST include a current combined Meteorite/Ratzilla browser bundle and direct evidence for the Dioxus-owned host, nested Ratzilla grid, functional fixture render, terminal input ownership, resize, remount or fixture replacement, cleanup, and parity labeling.

#### Scenario: Descriptor display cannot satisfy embedding runtime

r[meteorite_ratzilla_embedding.runtime_evidence.scenario]
- GIVEN `met-showcase` displays accepted mount facts, catalog rows, status cards, semantic records, or screenshots without a nested live terminal surface
- WHEN embedding evidence is evaluated
- THEN runtime support MUST remain partial or missing and native Meteorite DOM parity MUST remain a separate status.

### Requirement: Mounted embedding verification

r[meteorite_ratzilla_embedding.runtime_verification] Validation MUST cover pure preflight, target-gated dependency direction, combined WASM link/bundle, mounted browser lifecycle/input/resize, failure cleanup, parity relationship checks, exact receipts, and native regressions.

#### Scenario: Embedded support remains bounded

r[meteorite_ratzilla_embedding.runtime_verification.scenario]
- GIVEN the combined surface passes in the named browser/backend
- WHEN closeout is published
- THEN support MUST remain limited to the tested embedded Ratzilla surface and MUST NOT imply native Dioxus component reuse, accessibility parity, Canvas/WebGL support, every browser, downstream integration, or whole-product readiness.
