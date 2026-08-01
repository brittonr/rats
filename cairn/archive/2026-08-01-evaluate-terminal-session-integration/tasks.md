## Phase 1: Source and mandatory gate

- [x] [serial] r[terminal_session_integration.source_adoption] Record `iced_term` revision/API/license, Iced and Alacritty versions, adapted capability ideas, rejected implementation behaviors, and attribution obligations.
- [x] [serial] r[terminal_session_integration.consumer_gate] Determine whether a concrete native/Tauri application consumer exists and, if so, name required capabilities, first renderer, OS targets, process/security owner, dependency/update budget, and why task-output rendering is insufficient.
- [x] [parallel] r[terminal_session_integration.platform_matrix] Publish separate cells for Subwayrat native, Subwayrat Ratzilla/browser, Meteorite native/Tauri, and Meteorite standalone browser process, transport, rendering, input, and unsupported capabilities.

## Phase 2: Candidate boundary and acceptance criteria

- [x] [serial] r[terminal_session_integration.boundary] Specify candidate Rats-owned session IDs, requested capabilities, intents, events, optional revisioned snapshots, effects, and diagnostics without Iced, Alacritty, Crossterm, Dioxus, DOM, process, or OS handle types in the pure seam.
- [x] [parallel] r[terminal_session_integration.service] Specify app-service ownership for spawn, parser/engine state, input, resize, exit, failure, and cleanup and renderer ownership for physical input, measurement, focus, drawing, and confirmation UI.
- [x] [parallel] r[terminal_session_integration.delivery] Specify coalesced dirty revision and reliable lifecycle/title/bell/failure delivery, bounded overflow behavior, and the follow-up burst/slow-renderer tests required before implementation acceptance.
- [x] [parallel] r[terminal_session_integration.security] Specify shell, args, cwd, environment, URI, clipboard, title, and external-action policy with deny-safe behavior for untrusted terminal content.
- [x] [parallel] r[terminal_session_integration.bindings] Specify global-application versus focused-terminal shortcut precedence and terminal-mode-sensitive keyboard/mouse behavior without renderer key types in shared policy.
- [x] [parallel] r[terminal_session_integration.renderer_pilot] Define the one-consumer, one-renderer private pilot and positive/negative evidence a follow-up implementation Cairn would need before public or parity claims.
- [x] [serial] r[terminal_session_integration.platform_matrix] Keep standalone browser local PTY status unsupported and require a separate transport Cairn before remote or Tauri bridge claims.

## Phase 3: Decision and evidence

- [x] [serial] r[terminal_session_integration.decision] Record approve, defer, or reject. Approval MUST name a follow-up implementation Cairn scope; defer/reject MUST name reasons and revisit triggers; no outcome adds implementation dependencies in this exploration.
- [x] [parallel] r[terminal_session_integration.dependency_boundary] Capture metadata/dependency evidence that Iced, terminal engine, PTY, executor, clipboard, URI, and OS integration dependencies remain absent from Ratcore and reusable defaults.
- [x] [serial] r[terminal_session_integration.promotion] State that a private prototype, public API, second renderer, or browser transport cannot begin without the approved follow-up Cairn and evidence named by this decision.
- [x] [serial] r[terminal_session_integration.verification] Update terminal IDE and renderer parity evidence; run local structure/requirement checks, focused Ratcore/metadata checks, hygiene/quality, and Cairn validation/gates; record unavailable tooling and blockers without claiming implementation.

## Drain resolution

Deferred: no concrete native/Tauri application currently justifies a PTY engine, renderer pilot, platform/security owner, or dependency budget. `docs/terminal-session-integration.md` records source, capability, boundary, security, delivery, binding, decision, and promotion evidence; `tools/check-terminal-session-boundaries.sh` proves the no-implementation boundary. Metadata, Ratcore, hygiene, local traceability, and boundary checks pass. Quality fails closed on 113 pre-existing untouched Ratcore IDs; that debt neither weakens the defer decision nor authorizes a prototype. After the current generated default policy was added at `cairn-policy/generated/cairn-policy.json`, Cairn proposal/design/tasks gates, strict validation, semantic sync, and archive passed.
