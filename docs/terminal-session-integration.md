# Terminal session integration decision

This document is the closeout evidence for `r[terminal_session_integration.*]`. The decision is **defer**: Rats has no concrete native or Tauri application consumer that requires a subprocess-backed terminal, so this exploration adds no terminal engine, PTY, executor, clipboard, URI-opening, or public session API.

## Source adoption record

`iced_term` was reviewed as behavior reference material, not as a dependency or backend.

| Field | Reviewed evidence |
| --- | --- |
| Repository and revision | `Harzu/iced_term` at immutable Git revision `53e15281363d7db7add19115def5d8cdaab67bad` (`master`/`HEAD` when reviewed). |
| Package/API | `iced_term` 0.8.0. `Terminal::new` accepts a caller-supplied `u64` instance ID, `Terminal::subscription` exposes one Iced subscription per terminal, commands proxy writes/scroll/resize/selection/link/mouse/backend events, and backend events route by instance ID. The public crate also re-exports Alacritty event, point, selection, and mode types. |
| Framework and engine | Iced 0.14.0 with `canvas`, `lazy`, and `advanced`; `iced_core` and `iced_graphics` 0.14.0; `alacritty_terminal` 0.25.1. The package also uses Tokio 1.50.0 with `full`, `open` 5.3.3, and `anyhow` 1.0.102. |
| License | MIT, `Copyright (c) 2024 Ilia Shvyrialkin`. No source was copied into Rats. If a later change copies a substantial source region, it must identify that region and preserve the applicable MIT notice. |
| Ideas retained for a later gate | Stable session routing, one PTY event source per live session, explicit commands/events, terminal-mode key and mouse behavior, focus, measured resize, scrollback, selection, cursor/theme projection, hyperlinks as metadata, and split-instance behavior. |
| Direct integration rejected | Iced canvas/widget/subscription ownership; Iced `Size` and `Modifiers` in the backend; Alacritty types re-exported through the public API; unvalidated caller IDs; and a dependency on an unrelated renderer/runtime stack. |
| Behaviors not copied | `src/backend.rs` opens detected links with `open::that` and panics on failure, clones the terminal grid during synchronization, and ignores `try_send` failure in its event listener. `src/terminal.rs` panics when the subscription output or terminal event channel closes. `src/theme.rs` panics on invalid colors. These violate Rats policy-controlled effects, bounded/reliable delivery, diagnostics, and no-panic expectations. |

This record satisfies `r[terminal_session_integration.source_adoption]` and its negative scenario: the implementation is independently specified, and `iced_term` and Alacritty types remain absent from Rats APIs; Iced framework types are confined to the separately approved experimental `iced-showcase` package and remain absent from terminal-session and Ratcore APIs.

## Mandatory consumer gate

The repository was audited across root manifests, the `rat-showcase` and `met-showcase` packages, Meteorite features, terminal IDE docs, and process/PTY source references.

| Approval field | Evidence | Gate result |
| --- | --- | --- |
| Concrete consumer | `rat-showcase` is an interactive component showcase. `met-showcase` is a Dioxus web demo. The `meteorite` package is an umbrella component library. No application package or Tauri configuration owns an embedded shell workflow. | missing |
| Required terminal capabilities | Current workspace-shell consumers require task status/output, panes, focus, actions, and diagnostics, all already represented without a VT parser or PTY. | missing justification |
| First renderer and flow | No product flow names either a Ratatui terminal emulator surface or a Dioxus native/Tauri terminal surface. Showcase evidence alone is not product demand. | missing |
| Supported OS targets | No app owner commits to Linux, macOS, or Windows PTY behavior, smoke infrastructure, or unsupported-platform policy. | missing |
| Process/security owner | No application owns shell selection, arguments, environment, working directory, process shutdown, URI confirmation, or clipboard permission for a terminal session. | missing |
| Dependency/update budget | No owner accepts Alacritty/PTY API churn, executor/runtime weight, MSRV review, security response, platform CI, or release updates. | missing |
| Why task-output text is insufficient | No maintained workflow requires interactive subprocess input, terminal modes, full-screen VT behavior, or selection/scrollback beyond existing task-output adapters. | missing |

Therefore `r[terminal_session_integration.consumer_gate]` fails closed. No placeholder Ratcore contract is created. Revisit only when one maintained native/Tauri application supplies every missing field and demonstrates an interaction that task-output text cannot support.

## Platform capability matrix

The cells deliberately separate process, transport, rendering, and input. “Can draw terminal-like cells” never implies local process support.

| Target | Process | Transport | Rendering | Input | Unsupported capabilities and next action |
| --- | --- | --- | --- | --- | --- |
| Subwayrat native | **unsupported**: `rat-showcase` does not spawn a PTY and is not an application consumer. | none; no app-owned PTY service or terminal-engine event path | Ratatui can draw cells, but no terminal grid/snapshot adapter exists. | Crossterm app input exists, but there is no focused-terminal mode or shortcut arbitration. | Spawn, VT parsing, terminal mouse modes, clipboard, links, lifecycle, and cleanup are unsupported. Name a native application and open a bounded implementation Cairn before adding them. |
| Subwayrat Ratzilla/browser | **unsupported**: standalone browser WASM cannot spawn a local PTY. | none; no authenticated remote terminal or native bridge | Ratzilla renders Ratatui widgets in a browser, not a subprocess terminal engine. | Browser/Ratzilla events reach widget adapters only; no terminal-mode input exists. | Local PTY is unsupported. Remote transport requires a separate security/transport Cairn; Ratzilla rendering evidence cannot satisfy it. |
| Meteorite native/Tauri | **unsupported**: no native/Tauri application or process service is present. | none; no Tauri command/event bridge | Meteorite has Dioxus components but no terminal-grid DOM/canvas adapter. | Dioxus component input exists, but no focused-terminal mapping or terminal mouse reporting exists. | Native process, bridge, render performance, clipboard, URI, and cleanup are unsupported. A named Tauri/native consumer must pass the gate first. |
| Meteorite standalone browser | **unsupported**: browser JavaScript/WASM cannot spawn a local PTY. | none; no authenticated remote terminal | DOM components could display data, but no terminal emulator projection exists and DOM-per-cell performance is unmeasured. | Normal Dioxus DOM input only; no terminal-mode arbitration. | Local PTY remains unsupported. Remote terminal support requires a separate transport Cairn with authentication, authorization, origin, secrecy, reconnect, and abuse evidence. |

This matrix satisfies `r[terminal_session_integration.platform_matrix]`. Browser renderer evidence is not process or transport evidence.

## Candidate boundary for a future approved change

The following is an acceptance boundary, not a public API or authorization to prototype. A follow-up must validate raw inputs atomically and choose measured limits before exposing types.

- **Identities and lifecycle:** Rats-owned opaque session identity, generation, and lifecycle (`requested`, `starting`, `running`, `exited`, `failed`, `closing`, `closed`). Duplicate IDs, stale generations, and impossible transitions preserve prior accepted metadata.
- **Requested capabilities:** input, measured resize, scrollback, local selection, terminal mouse reporting, title, bell, hyperlink metadata, and policy-mediated clipboard. Unsupported capabilities remain explicit; they do not silently degrade.
- **Intents:** spawn from an approved launch descriptor, write bounded bytes, resize to positive checked cell dimensions, scroll, begin/update/end selection, change focus, and close. Process handles and raw framework events are excluded.
- **Events:** spawned, dirty revision, title changed, bell, exited, failed, capability changed, and closed. Every event carries the validated session identity and generation.
- **Optional snapshot/projection:** visible cells, cursor, selection, hyperlink metadata, dimensions, and monotonic revision. It contains semantic/theme roles rather than renderer colors or handles, uses a configured cell/byte bound, and is introduced only if two adapters need it or the first adapter cannot safely read an app-owned engine projection.
- **Effects:** request URI confirmation/opening, request clipboard read/write, request process confirmation, and report application-level outcomes. Effects never execute from parser, engine, or renderer code.
- **Diagnostics:** stable codes for duplicate/stale identity, invalid dimensions, unsupported capability/mode, invalid lifecycle, delivery overflow, channel/source closure, spawn/process/decode/engine failure, malformed projection, and policy denial.

No Iced, Alacritty, Crossterm, Dioxus, DOM, PTY, process, executor, channel, clipboard, URI-opener, or OS handle type may cross this seam. Invalid input produces a diagnostic and no spawn, write, resize, open, clipboard, or close side effect. This is the candidate for `r[terminal_session_integration.boundary]`, not an implemented `TerminalSession` type.

## Ownership model

For `r[terminal_session_integration.service]`, a future implementation must preserve three layers:

| Layer | Owns | Must not own |
| --- | --- | --- |
| Pure shared policy, only if multiple maintained renderers need it | checked identities/generations, requested capabilities, lifecycle projections, renderer-neutral binding policy inputs, effect requests/outcomes, and deterministic diagnostics | PTYs, parser state, process handles, channels, renderer events, cell measurement, clipboard, URI opening, clocks, or cleanup |
| Private application service | approved launch descriptors, PTY spawn, terminal parser/engine state, input bytes, resize calls, dirty/lifecycle delivery, process exit, failure, cancellation, and resource cleanup | physical renderer events, drawing, focus UI, direct unconfirmed external actions, or authoritative state mutation outside typed application updates |
| Renderer adapter | physical key/mouse normalization, cell measurement and checked rounding, focus handoff, drawing, local selection affordances, and confirmation UI | spawning, parser state, application security policy, direct URI opening, or a second session authority |

Each resource has one cleanup owner. Spawn, output, resize, write, exit, failure, close, dropped renderer, and application shutdown return typed events/outcomes to application update logic.

## Delivery and overflow policy

For `r[terminal_session_integration.delivery]`, PTY bytes update app-owned engine state directly rather than becoming one UI message per byte.

- A monotonic dirty revision is coalescible: at most the latest pending revision needs rendering, and drawing revision `N` makes earlier dirty notifications obsolete.
- Spawn, exit, failure, title, bell, capability, and close facts are ordered and non-coalescible unless a future capability explicitly defines safe title/bell aggregation.
- Every queue/journal and snapshot has a reviewed item/byte bound. A full reliable path must apply backpressure or transition the session to a visible delivery-failed state through an out-of-band service status read; it must not panic or silently discard a lifecycle fact.
- Closing stops new input, observes or terminates the child according to policy, drains/finalizes lifecycle facts, and releases parser, PTY, task, and renderer registrations exactly once.

A follow-up must test output bursts, a slow and dropped renderer, dirty coalescing, latest-state convergence, reliable title/exit/failure ordering, full reliable delivery, channel/source closure, close during output, and bounded shutdown time.

## External-action security policy

Terminal output is untrusted. `r[terminal_session_integration.security]` requires application-owned policy with deny-safe defaults.

| Surface | Application policy | Denied/invalid behavior |
| --- | --- | --- |
| Shell and arguments | Select from an application-owned executable/profile policy; validate argument count/size and do not invoke a shell merely to concatenate strings. | No spawn; typed denial without echoing secrets. |
| Working directory | Resolve against allowed roots and reject missing, non-directory, disallowed, or ambiguous paths. | No fallback to an ambient or attacker-controlled directory. |
| Environment | Start from an explicit allowlist/constructed map; bound names/values; keep secret values out of diagnostics, snapshots, and replay. | Reject the launch or omit only fields whose policy explicitly allows omission. |
| URI/hyperlink | Parser emits bounded text/metadata only. Application validates scheme/length/origin and requires confirmation where policy says so. Renderer displays confirmation; only the application executes an approved effect. | No open, process launch, panic, or terminal-state loss. `file:`, `ssh:`, and custom schemes are denied unless explicitly approved. |
| Clipboard read/write | Require focused-session capability plus application/user approval; bound payloads and redact evidence. | No clipboard read disclosure or write. Return a denied outcome. |
| Title/bell/control text | Bound and sanitize control characters before projection; preserve original bytes only inside the audited engine when needed. | Use a safe label/diagnostic; never interpret title text as markup or a command. |
| Other external action | Use a typed effect and explicit policy owner. | Unknown actions are denied, not passed through. |

## Binding arbitration

A future `r[terminal_session_integration.bindings]` implementation must normalize physical renderer input before policy evaluation and choose exactly one owner:

1. application-reserved safety actions (for example, an emergency detach/quit chord) remain reachable;
2. active confirmation/modal UI owns its declared interactions;
3. a focused terminal receives terminal-mode or mouse-reporting input when policy grants it;
4. contextual application actions receive remaining mapped chords;
5. ordinary focused-terminal text/input receives the unclaimed interaction.

A chord is never dispatched to both an application action and terminal bytes. Terminal mouse-reporting mode versus local selection/scroll behavior is explicit, including any modifier override. Ambiguous, unsupported, IME/text, or renderer-unrepresentable mappings return diagnostics. Shared policy uses logical chords/modifiers and terminal mode facts, not Crossterm, Ratzilla, DOM, Dioxus, or Iced event types.

## Private pilot admission criteria

No renderer pilot is approved by this defer decision. To satisfy `r[terminal_session_integration.renderer_pilot]`, a follow-up must name exactly one real application consumer, one native renderer, one feature-gated private package/adapter, supported OS targets, an engine/PTY dependency audit, and one bounded flow: spawn a deterministic command, observe output, focus, send input, measure/resize, scroll or select, observe exit, and prove cleanup.

Positive evidence must cover that flow, Unicode/wide cells, cursor, terminal modes, dirty coalescing, and stable session routing. Negative evidence must cover duplicate/stale sessions, invalid shell/cwd/env/dimensions, denied URI/clipboard, output bursts, delivery closure/overflow, process failure, close during output, dropped renderer, and shutdown timeout. A showcase cannot be the sole consumer, compile proof is not native smoke, and one renderer cannot establish cross-renderer parity.

## Decision, triggers, and promotion boundary

Under `r[terminal_session_integration.decision]`, the explicit outcome is **defer**.

**Decision: DEFER.** The consumer gate has no application, capability justification, renderer flow, platform owner, security owner, or dependency budget. Existing task-output and workspace-shell projections satisfy all currently named use cases. Direct `iced_term` integration is rejected, but terminal integration itself may be reconsidered.

Revisit only when all of these are available:

1. a maintained native or Tauri application names an interactive subprocess workflow that task-output text cannot satisfy;
2. one renderer, OS target set, process/security owner, and dependency/update budget are committed;
3. an audited terminal engine and PTY layer meet license, MSRV, feature, runtime, failure, and platform constraints;
4. the application supplies shell/cwd/environment, external-action, binding, cleanup, and unsupported-platform policies;
5. a new implementation Cairn names the bounded private pilot and all positive/negative evidence above.

Under `r[terminal_session_integration.promotion]`, no private prototype, public API, second renderer, browser/Tauri bridge, or remote transport may begin from this decision. A completed private pilot must still be explicitly removed, retained privately, or promoted through another Cairn; it never becomes a compatibility or parity promise implicitly.

## Verification evidence

This section records `r[terminal_session_integration.verification]` for the defer outcome.

`tools/check-terminal-session-boundaries.sh` checks `r[terminal_session_integration.dependency_boundary]` and the deferred decision:

- no `iced`, `iced_term`, `alacritty_terminal`, PTY package, URI opener, or clipboard integration is present in the resolved graph;
- no workspace package directly adds a terminal-session executor/channel dependency;
- Ratcore remains on its pure dependency set and source has no terminal-session placeholder/API;
- no Tauri package/configuration falsely supplies a consumer;
- all four platform rows remain present and mark local process support unsupported.

Focused closeout commands and outcomes are recorded in `docs/workspace-validation.md`. `cargo metadata`, Ratcore tests/formatting, workspace hygiene, the boundary check, requirement-ID checks, and the local Cairn structure check pass. The root quality gate fails closed on 113 unbaselined Octet IDs in pre-existing Ratcore source untouched by this docs/boundary-check change; no lint was weakened and no baseline ID was added. After the current generated default policy was added at `cairn-policy/generated/cairn-policy.json`, Cairn proposal/design/tasks gates, strict validation, semantic sync, and archive passed. The quality debt does not authorize implementation or weaken the defer decision.
