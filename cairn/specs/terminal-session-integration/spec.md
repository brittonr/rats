# Terminal Session Integration Specification

## Purpose

Defines the `terminal-session-integration` capability.

## Requirements

### Requirement: Terminal integration consumer gate

r[terminal_session_integration.consumer_gate] The system MUST NOT add a terminal-emulation engine or public session API until a decision names a concrete native or Tauri application consumer, required capabilities, first renderer, supported platforms, process/security owner, dependency/update budget, and reason subprocess-backed terminal behavior is required.

#### Scenario: Missing consumer defers integration

r[terminal_session_integration.consumer_gate.scenario]
- GIVEN no application consumer or bounded capability set justifies a PTY and terminal engine
- WHEN the integration gate is evaluated
- THEN the result MUST be deferred or rejected with revisit triggers, and no terminal dependency, placeholder Ratcore API, or renderer parity claim may be added.

### Requirement: Explicit terminal integration decision

r[terminal_session_integration.decision] The exploration MUST record an approve, defer, or reject decision with source, capability, platform, security, dependency, and maintenance evidence before implementation phases begin.

#### Scenario: Decision constrains subsequent work

r[terminal_session_integration.decision.scenario]
- GIVEN the mandatory gate evidence is complete
- WHEN maintainers choose an outcome
- THEN approved work MUST remain within the named consumer and capability slice, while deferred or rejected work MUST stop before adding implementation dependencies and MUST publish the reason and revisit condition.

### Requirement: Terminal platform capability matrix

r[terminal_session_integration.platform_matrix] Terminal process, transport, renderer, and input support MUST be reported separately for Subwayrat native, Subwayrat browser/Ratzilla, Meteorite native/Tauri, and Meteorite standalone browser targets.

#### Scenario: Browser rendering does not imply local PTY support

r[terminal_session_integration.platform_matrix.scenario]
- GIVEN a browser renderer can display terminal-like cells
- WHEN platform capability is reported
- THEN standalone browser local-process support MUST remain unsupported unless a separately approved native/Tauri or remote transport exists, and renderer evidence alone MUST NOT satisfy the process capability.

### Requirement: Renderer-neutral terminal session boundary

r[terminal_session_integration.boundary] If integration is approved, shared session contracts MUST use Rats-owned IDs, requested capabilities, intents, events, effects, snapshots or projections, and deterministic diagnostics without exposing Iced, Alacritty, Crossterm, Dioxus, DOM, PTY, process, executor, or OS handle types.

#### Scenario: Invalid session operation fails closed

r[terminal_session_integration.boundary.scenario]
- GIVEN a session operation has a duplicate or stale ID, zero or overflowing dimensions, unsupported capability, impossible lifecycle transition, or malformed policy input
- WHEN the pure boundary validates it
- THEN it MUST return a stable diagnostic and preserve prior accepted session metadata without spawning, writing, resizing, opening, or closing an external resource.

### Requirement: App-owned terminal service

r[terminal_session_integration.service] PTY spawn, terminal parser/engine state, input bytes, resize calls, process exit, and resource cleanup MUST remain in a private application service, while renderer adapters own physical input, cell measurement, focus handoff, drawing, and confirmation UI.

#### Scenario: Service lifecycle is explicit

r[terminal_session_integration.service.scenario]
- GIVEN an approved application requests one terminal session
- WHEN the service spawns, receives output, resizes, writes input, exits, fails, or closes
- THEN each lifecycle fact MUST be associated with the correct validated session ID and cleanup owner and MUST reach application update logic as a typed event or diagnostic.

### Requirement: Bounded terminal state delivery

r[terminal_session_integration.delivery] Terminal output ingestion MUST preserve terminal-engine state while allowing redraw notifications to coalesce, and lifecycle, exit, failure, title, bell, and capability changes MUST use reliable ordered delivery or explicit overflow diagnostics.

#### Scenario: Output burst does not lose lifecycle facts

r[terminal_session_integration.delivery.scenario]
- GIVEN terminal output arrives faster than a renderer draws
- WHEN bounded delivery reaches capacity
- THEN dirty redraw requests MAY coalesce by monotonic revision, but final engine state and exit/failure/title facts MUST remain observable, and the service MUST NOT panic or silently discard non-coalescible lifecycle events.

### Requirement: Terminal external-action security policy

r[terminal_session_integration.security] Shell program, arguments, environment, working directory, URI opening, clipboard access, and other external actions MUST be validated and executed by application policy rather than directly by terminal parser, engine, or renderer code.

#### Scenario: Untrusted terminal URI is denied safely

r[terminal_session_integration.security.scenario]
- GIVEN terminal output contains a detected URI or requests clipboard/external action
- WHEN policy denies or confirmation is unavailable
- THEN the system MUST return a denied effect outcome or diagnostic, preserve terminal state, and MUST NOT launch a process, open the URI, expose clipboard data, or panic.

### Requirement: Focused terminal renderer pilot

r[terminal_session_integration.renderer_pilot] An approved initial implementation MUST remain private and feature-gated and MUST prove one named renderer flow for spawn, output, focus, input, measured resize, scroll, selection, and exit before any public API or cross-renderer parity claim.

#### Scenario: One terminal session completes a bounded flow

r[terminal_session_integration.renderer_pilot.scenario]
- GIVEN the named native consumer and a deterministic test command
- WHEN the renderer focuses the session, sends input, resizes, scrolls or selects output, and the process exits
- THEN visible state, lifecycle events, cleanup, and diagnostics MUST correspond to that session without stealing unrelated application input or leaking process resources.

### Requirement: Terminal binding arbitration

r[terminal_session_integration.bindings] The application MUST define precedence between global application actions and focused-terminal bindings, including terminal-mode-sensitive keyboard and mouse behavior, without leaking renderer-specific key types into shared policy.

#### Scenario: Focus determines shortcut ownership

r[terminal_session_integration.bindings.scenario]
- GIVEN a key or mouse chord may map to both a global action and terminal input
- WHEN focus and terminal mode are evaluated
- THEN one documented owner MUST receive the interaction, reserved global actions MUST remain reachable, and unsupported or ambiguous mappings MUST return a diagnostic instead of being delivered twice.

### Requirement: Terminal source adoption record

r[terminal_session_integration.source_adoption] The system MUST record the reviewed `iced_term` revision, API/dependency versions, license, adapted capabilities, rejected direct integration, unsafe or incompatible behaviors not copied, and attribution obligations.

#### Scenario: Iced reference does not add Iced coupling

r[terminal_session_integration.source_adoption.scenario]
- GIVEN `iced_term` informs terminal behavior
- WHEN the Rats decision or prototype is reviewed
- THEN evidence MUST distinguish ideas from copied code, preserve required notices, and show that Iced widget, canvas, size, modifier, and subscription types are absent from Rats shared and renderer APIs.

### Requirement: Terminal dependency and promotion boundary

r[terminal_session_integration.dependency_boundary] Terminal engine, PTY, executor, clipboard, URI, and OS dependencies MUST remain private and feature-gated and MUST not enter Ratcore or reusable default feature sets.

#### Scenario: Prototype promotion requires a new decision

r[terminal_session_integration.promotion]
- GIVEN a private renderer pilot passes its bounded evidence
- WHEN maintainers consider a public API, second renderer, or browser transport
- THEN they MUST explicitly remove, retain privately, or open a follow-up Cairn, and the pilot MUST NOT become a compatibility or parity promise implicitly.

### Requirement: Terminal integration verification

r[terminal_session_integration.verification] The exploration MUST publish source, consumer-gate, platform, decision, dependency, and Cairn evidence, and an approved prototype MUST additionally publish paired lifecycle, delivery, renderer, security, and native smoke evidence.

#### Scenario: Verification follows the decision outcome

r[terminal_session_integration.verification.scenario]
- GIVEN the exploration outcome is approve, defer, or reject
- WHEN closeout validation runs
- THEN defer/reject evidence MUST prove no implementation dependency or placeholder API was added, while approved evidence MUST name the bounded consumer, tested targets, failure cases, unsupported capabilities, and remaining promotion blockers.
