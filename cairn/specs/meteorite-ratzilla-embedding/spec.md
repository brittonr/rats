# Meteorite Ratzilla Embedding Specification

## Purpose

Defines how Meteorite may host Subwayrat/Ratatui content through an embedded Ratzilla browser surface while preserving renderer boundaries, shared fixture identity, deterministic input behavior, and visible parity limitations.

## Requirements

### Requirement: Explicit renderer boundary
r[meteorite_ratzilla_embedding.boundary] The system MUST treat Subwayrat content hosted inside Meteorite through Ratzilla as an embedded terminal surface, not as native Meteorite/Dioxus component reuse, unless the same behavior is separately projected from renderer-neutral data into Meteorite-owned components.

#### Scenario: Meteorite hosts a Ratzilla surface
r[meteorite_ratzilla_embedding.boundary.scenario]
- GIVEN a Meteorite page includes an experimental Subwayrat surface
- WHEN the page mounts a Ratzilla-rendered fixture or widget inside a Meteorite-owned host element
- THEN the surrounding layout, labels, and parity evidence identify the content as Subwayrat/Ratzilla, keep the Dioxus and Ratatui render loops separate, and do not mark native Meteorite DOM parity complete.

### Requirement: Host mount contract
r[meteorite_ratzilla_embedding.host_contract] The system SHALL define a deterministic mount contract for embedded Ratzilla surfaces, including stable host element ID, selected fixture or widget ID, backend choice, initial size or resize policy, focus and input policy, lifecycle operation, and diagnostic fields.

#### Scenario: Valid host starts an embedded surface
r[meteorite_ratzilla_embedding.host_contract.scenario]
- GIVEN a valid mount descriptor references an existing browser host element, supported backend, and supported fixture or widget ID
- WHEN the Ratzilla shell evaluates the descriptor
- THEN it creates one embedded terminal surface for that host, records the selected content and backend, and returns a mounted state without requiring crossterm raw mode, alternate screen, or terminal process I/O.

### Requirement: Shared catalog selection
r[meteorite_ratzilla_embedding.shared_catalog] The system SHOULD select embedded Subwayrat content from shared fixture or browser-showcase catalog data so fixture IDs, labels, renderer support, evidence text, unsupported reasons, and launch context remain consistent with `rat-ratzilla`, `rat-showcase`, and `met-showcase` surfaces.

#### Scenario: Embedded surface displays shared fixture facts
r[meteorite_ratzilla_embedding.shared_catalog.scenario]
- GIVEN the shared catalog contains a fixture supported by the Ratzilla browser renderer
- WHEN Meteorite prepares the embedded surface for that fixture
- THEN the UI and mount descriptor use the shared fixture ID, label, renderer support state, evidence text, and unsupported reasons instead of copying renderer-specific fixture definitions.

### Requirement: Ratzilla input boundary
r[meteorite_ratzilla_embedding.input_boundary] Ratzilla keyboard and mouse events inside the embedded surface SHALL be normalized through the existing `ratcore` Ratzilla web-renderer and pointer-routing adapters, while Meteorite MAY own host focus, framing controls, and page-level actions outside the terminal surface.

#### Scenario: Terminal input remains renderer-owned
r[meteorite_ratzilla_embedding.input_boundary.scenario]
- GIVEN a user sends keyboard or mouse input to the embedded Ratzilla surface
- WHEN the shell handles the event
- THEN the event becomes a shared Ratzilla input outcome or deterministic diagnostic through `ratcore`, and Meteorite does not duplicate terminal hit-testing or mutate Subwayrat widget state through unrelated Dioxus event handlers.

### Requirement: Lifecycle failure boundary
r[meteorite_ratzilla_embedding.lifecycle_failure] The embedded Ratzilla shell MUST fail closed for missing host elements, duplicate mount keys, zero-sized hosts, unmounted Dioxus nodes, unavailable wasm backend, unsupported fixtures, unavailable browser tooling, and adapter failures.

#### Scenario: Invalid mount returns diagnostics
r[meteorite_ratzilla_embedding.lifecycle_failure.scenario]
- GIVEN a mount descriptor references a missing host, duplicate host, zero-sized host, unsupported backend, unsupported fixture, or browser prerequisite that is unavailable
- WHEN the embedded shell evaluates or starts the surface
- THEN it returns deterministic diagnostics naming the rejected field and reason, leaves prior accepted mount state unchanged where applicable, and does not panic or silently mark the surface as supported.

### Requirement: Embedding evidence
r[meteorite_ratzilla_embedding.evidence] The system SHOULD publish focused evidence for the embedding exploration, including wasm typecheck or link status, browser bundle or smoke status, host ID, backend, selected fixture or widget ID, rendered labels, input adapter coverage, diagnostics, unsupported reasons, and parity limitations.

#### Scenario: Evidence distinguishes embedding from native parity
r[meteorite_ratzilla_embedding.evidence.scenario]
- GIVEN the embedded Ratzilla surface renders inside Meteorite or fails due to a known setup limitation
- WHEN evidence is recorded for the exploration
- THEN it identifies the result as embedded Subwayrat/Ratzilla evidence, names any missing browser tooling or unsupported capabilities, and keeps native Meteorite DOM component parity as a separate status.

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
