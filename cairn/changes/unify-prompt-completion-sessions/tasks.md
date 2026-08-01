## Phase 1: Source and prompt inventory

- [ ] [serial] r[prompt_completion.source_adoption] Record a pinned GNU Emacs source/documentation identity, license, minibuffer/completion/history concepts, rejected recursive/dynamic/runtime coupling, copied regions if any, and attribution obligations.
- [ ] [parallel] r[prompt_completion.source_adoption.scenario] Prove implementation is independently authored or preserve explicitly approved notices; reject undocumented GPL implementation copying.
- [ ] [serial] r[prompt_completion.inventory] Inventory prompt, query, candidate, movement, history, validation, acceptance, callback, focus, and replay ownership across Ratcore, Subwayrat, Meteorite, and shell integrations.
- [ ] [parallel] r[prompt_completion.inventory.scenario] Classify duplicate reducers, renderer-only policy, provider I/O, controlled-state ambiguity, sensitive history, and replay/production divergence with evidence and next actions.

## Phase 2: Session and supplied snapshots

- [ ] [serial] r[prompt_completion.session_contract] Add typed prompt session identity, configuration, input revision, lifecycle, completion/movement/history/acceptance policy, active candidate identity, outputs, projections, and deterministic diagnostics.
- [ ] [parallel] r[prompt_completion.session_contract.scenario] Test malformed IDs, invalid policy combinations, impossible lifecycle, stale input revision, excessive limits, and rejected-state preservation.
- [ ] [serial] r[prompt_completion.candidate_snapshots] Add immutable generation-bound completion candidates with stable IDs, labels/detail/group/match text, enabled reasons, source order, status, limits, and validation.
- [ ] [parallel] r[prompt_completion.candidate_snapshots.scenario] Reject duplicate/empty IDs, stale generations, malformed metadata, contradictory enablement, excessive candidates, and ambiguous active references atomically.
- [ ] [serial] r[prompt_completion.history_snapshots] Add namespaced supplied history snapshots, navigation, draft restoration, replacement repair, and explicit disabled/sensitive policy without persistence.
- [ ] [parallel] r[prompt_completion.history_snapshots.scenario] Test previous/next boundaries, draft restore, stale/replaced history, empty history, disabled history, and no implicit storage or snapshot exposure.

## Phase 3: Pure prompt behavior

- [ ] [serial] r[prompt_completion.reducer] Implement initialize/reset, committed input replacement, candidate/history/validation snapshot replacement, movement, active-candidate change, history navigation, submit, cancel, and close acknowledgement as pure transitions.
- [ ] [parallel] r[prompt_completion.reducer.scenario] Test exact/prefix/fuzzy/caller-order policy, wrap/clamp policy, empty results, disabled navigation, stable-ID repair, stale updates, cancellation, and deterministic invalidation/output.
- [ ] [serial] r[prompt_completion.acceptance] Add generation-checked free-text and candidate outputs plus explicit accepted/pending/rejected validation snapshots and basic empty/trim policy.
- [ ] [parallel] r[prompt_completion.acceptance.scenario] Reject disabled, missing, stale, ambiguous, empty-disallowed, pending, and invalid values without closing or executing effects; preserve recovery state and diagnostics.

## Phase 4: Bounded production pilots

- [ ] [serial] r[prompt_completion.command_palette_adapter] Adapt the accepted production command-palette model through an action-prompt wrapper without changing action identity, controlled open/select/close behavior, contextual enablement, or fuzzy policy silently.
- [ ] [parallel] r[prompt_completion.command_palette_adapter.scenario] Compare the pre-promotion production policy and record every intentional state, callback, or fixture change with migration evidence.
- [ ] [serial] r[prompt_completion.subwayrat_adapter] Adapt one Subwayrat prompt path to shared prompt transitions while retaining Ratatui editor state, cursor/selection, physical events, layout, and drawing locally.
- [ ] [parallel] r[prompt_completion.subwayrat_adapter.scenario] Test committed text synchronization, history-driven replacement, candidate movement/activation where applicable, cancellation, focus ownership, and unsupported IME/platform behavior.
- [ ] [serial] r[prompt_completion.renderer_projections] Publish Meteorite and Subwayrat prompt parts, candidate state, active/disabled state, validation, history availability, and typed intent/output projections.
- [ ] [parallel] r[prompt_completion.renderer_projections.scenario] Verify equivalent semantic states and diagnostics while DOM/Ratatui markup, focus calls, event objects, and cursor geometry remain renderer-owned.

## Phase 5: Replay and verification

- [ ] [serial] r[prompt_completion.replay] Add production-reducer fixtures for input, filtering, movement, changing candidates, history, validation, submit, cancel, stale generations, and disabled candidates.
- [ ] [parallel] r[prompt_completion.replay.scenario] Reject replay adapters that reimplement prompt behavior and prove sensitive/history-disabled fixtures do not publish raw protected values.
- [ ] [parallel] r[prompt_completion.boundary] Prove Ratcore contains no provider callbacks, futures, channels, filesystem/network/process/browser/clock access, Dioxus/Ratatui events, focus handles, editor rendering, automatic persistence, or global prompt singleton.
- [ ] [parallel] r[prompt_completion.boundary.scenario] Deliver externally obtained candidates only as explicit generation-bound snapshots and prove prompt transitions never start or retain provider work.
- [ ] [serial] r[prompt_completion.verification] Update prompt, command-palette, replay, invariant, parity, privacy, and promotion evidence; run focused Ratcore, `rat-fuzzy`, selected Subwayrat adapter, `met-command-palette`, `met-hooks`, showcases, metadata, format, hygiene/quality, dependency, and Cairn checks.
- [ ] [parallel] r[prompt_completion.verification.scenario] Keep unrelated form, select, date, tag, spreadsheet, and editor inputs explicitly unpromoted until a focused evaluation proves their seam.
