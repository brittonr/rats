# Prompt completion sessions

Ratcore owns a bounded, pure prompt interaction session. Applications own mounting, completion acquisition, history persistence and privacy, domain validation work, payload lookup, authorization and effects. Renderers own physical text editing, cursor/selection, IME/composition, focus, event objects, markup/cells, layout and styling.

## Source adoption

The design reviewed GNU Emacs 30.2 at revision `29f3f150af5c5b065c3a9f39969429e5bb3285da` under GPL-3.0-or-later. The independent Rats implementation adopts only concepts: one explicit minibuffer-like session, caller-supplied completion data, namespaced history navigation and draft restoration. It copies no Emacs code, tables, keybindings or text.

Recursive minibuffers, dynamic Lisp variables/hooks, the command loop, global selected minibuffer state, file-name handlers and filesystem/process/network completion are rejected. `docs/generated/prompt-completion/source-audit.tsv` is the checked provenance and attribution record.

## Contract and authority

`PromptSession` contains:

- nominal session/candidate/history identities;
- committed input plus monotonic revision;
- open, close-pending and acknowledged-closed lifecycle;
- explicit completion, movement, history and acceptance policies;
- immutable completion/history/validation snapshots with generations;
- stable active candidate identity, history position/draft and validation observation.

Completion candidates contain only bounded visible metadata, stable identity, enabled state/reason and source order. They contain no callback or domain payload. Completion can be absent, caller ordered, exact, prefix or fuzzy; fuzzy scoring reuses Ratcore's existing pure scorer. Catalog replacement preserves an eligible active identity or repairs to the first eligible projected identity.

Messages reset/open, replace committed text, replace supplied snapshots, move or activate candidates/history, submit, cancel and acknowledge close. Invalid or stale messages preserve the complete accepted session and return content-free typed diagnostics. Successful candidate output includes candidate identity, visible value, catalog generation and input revision. Free-text output includes accepted text and revision. Neither output authorizes or executes a domain effect.

## History and privacy

History is disabled, enabled or sensitive by explicit policy. Enabled history is supplied with namespace and generation; Ratcore navigates at most 64 entries and restores the pre-navigation draft. It never deduplicates durable history, chooses retention, reads storage or writes storage. Disabled/sensitive replacement rejects without retaining entries. Replay omits disabled-history input and uses `[redacted]` for a sensitive session.

Secret entry is not introduced. Applications must classify namespaces, prevent unsafe snapshots and revalidate policy at the effect edge.

## Maintained pilots

### Meteorite action prompt

`reduce_command_palette_through_prompt` is the source-compatible production adapter used by `met-command-palette`. It returns the accepted command-model transition, which stays authoritative during the staged migration. Ratcore's tests project the same action catalog into a generation-bound prompt snapshot and hold the shared reducer to the same accepted/output verdicts for query, movement, activation and cancellation over enabled, label-matched candidates. The two reducers intentionally differ for control characters in a query, movement over disabled rows and matching on the action id, so parity is checked in tests rather than asserted at run time (a run-time assertion crashed development builds on ordinary input). `ActionId`, contextual disabled reasons, controlled `on_select`/`on_close`, fuzzy matching and wrap policy remain unchanged. The generic prompt is not an action registry or contextual resolver.

### Subwayrat fuzzy prompt

`rat-fuzzy` now translates each `FuzzySource` slice into an immutable snapshot and delegates open/reset, committed query replacement, movement, stable-ID acceptance and cancellation to the shared reducer. The adapter maps an accepted ID back to the caller candidate only after the transition borrow ends. A successful reopen discards any unconsumed result from the previous session, so cancellation cannot return a previous selection. Ratatui rendering, match highlights, scroll offset, physical events and any surrounding editor cursor/focus remain local. History is explicitly disabled in this pilot.

The terminal renderer shows its filtered/total count only when the complete count fits beside the visible prompt and query with at least one separating cell. It measures query width in terminal cells rather than UTF-8 bytes. If there is not enough room, it omits the count while keeping the prompt, query and candidate rows visible. This is renderer-local layout, not a Ratcore catalog policy.

The source trait remains a Subwayrat ingestion seam; it is never stored or called by Ratcore. Async/external providers must finish outside Ratcore and deliver a new snapshot generation.

## Projection, replay and limits

`project_prompt` supplies metadata, input revision, lifecycle, catalog generation, filtered candidate order, active/disabled states, history availability and validation state. Meteorite DOM composition and Subwayrat terminal composition remain intentionally different.

`docs/generated/prompt-completion/replay.txt` is emitted by the production reducer and covers normal, filtering, disabled activation, movement, changing catalog, draft-restoring history, stale catalog, pending validation, submission, cancellation and sensitive redaction. It proves pure deterministic model behavior, not mounted focus, IME, provider operation, persistence, authorization, action execution, visual fidelity or accessibility.

Forms, generic select, date, tags, spreadsheet, editor and quick capture remain explicitly unpromoted in `unpromoted.tsv`.

## Validation

```bash
./tools/check-workspace.sh prompt-completion
```

The profile checks Ratcore and rat-fuzzy formatting/tests, Meteorite command-palette and hooks, deterministic replay, source/inventory/adapter/privacy artifacts, forbidden dependencies and artifact hashes. The capability inventory is `inventory.tsv`; cross-renderer ownership is `adapter-matrix.tsv`.

Checked receipt:

- source audit SHA-256: `eee5e29d47d34dc1b83eec0bbed4a70189c3523bb26d71de2e60bee6ba52a2d8`
- inventory SHA-256: `fa5db97884329336a707f48a69fbf4f25c588fe3206b8bb8de92de75df9dcec9`
- adapter matrix SHA-256: `e8d5aa2afb3e8e89360e1b0ff773b1ed9e0bb7f41dac07bcb0402e26faaee430`
- unpromoted families SHA-256: `cbf3d8adf0e0edaa70b2031165a88c9d912b87038b3bb5c3492c00142af52729`
- replay SHA-256: `acf66ed159ead9ba5ed458af4d6fc8a5dbe2d1ec79099ba9720a1c94f3b6afcd`
- implementation SHA-256: `d988c9dcc7a1d5818137207ea2d75e3106525de61238992203a1a31eca2c75af`

The focused profile passes eight Ratcore prompt tests, 18 command-palette/replay tests, four rat-fuzzy adapter tests, six Meteorite palette tests and 12 met-hooks tests. Root metadata, hygiene, maintained `all`, deterministic artifact regeneration and strict Cairn validation pass. The fail-closed workspace quality run names no interaction/prompt, rat-fuzzy or met-command-palette path; it remains blocked only by existing stable IDs absent from the workspace baseline.

Accepted requirements are in `.cairn/specs/prompt-completion-sessions/spec.md`; completed planning and task evidence is archived under `.cairn/archive/2026-08-02-unify-prompt-completion-sessions/`.
