## Context

Prompt-like components currently differ for legitimate reasons, but they duplicate a common state machine. A command palette filters registered actions and emits an `ActionId`; quick capture submits free text; tag completion chooses a domain candidate; an editor input owns cursor and rendering. The reusable seam is not one universal widget or provider trait. It is a session that consumes committed text and immutable candidate/history/validation snapshots, then emits deterministic selection, submission, cancellation, and diagnostic outcomes.

The active `adapt-dioxus-command-model-binding` change is a prerequisite rather than a competing implementation. It establishes one production command-palette reducer and a Dioxus binding. This change may extract a proven prompt seam from that reducer only after its policies are explicit and its production/replay convergence is accepted.

## Source adoption decision

Before implementation, record an immutable GNU Emacs source or documentation identity and applicable licensing facts.

| Emacs concept | Adapt | Reject |
| --- | --- | --- |
| Minibuffer session | One explicit prompt model with prompt metadata, input, lifecycle, accept/cancel outputs | Global selected minibuffer, recursive command loop, dynamic variables, or hidden focus ownership |
| Completion tables | Immutable generation-bound candidate snapshots supplied by callers | Calling Lisp functions, filesystem handlers, process/network lookup, or side effects from Ratcore |
| Completion styles | Bounded explicit policy using existing Rats fuzzy/exact/prefix behavior where justified | Arbitrary user code or exact Emacs style compatibility in the pilot |
| Minibuffer history | Namespaced supplied snapshots, navigation, and draft restoration | Global mutable history variables, automatic persistence, or implicit secret retention |

Behavior should be independently expressed as Rats data and reducers. Copied code or tables require a separate license decision and notices.

## Decisions

### 1. Define a prompt-session contract, not a universal input widget

**Choice:** A prompt session contains stable typed identity, label/help metadata, committed input string and monotonic revision, lifecycle, completion and movement policy, active candidate identity, optional history position/draft, observed snapshot generations, acceptance state, and diagnostics. Domain-specific wrappers choose which fields and outputs they expose.

Physical text editing, cursor/selection, composition, focus, layout, and rendering remain adapter-owned. Adapters send committed `ReplaceInput` messages and consume projected replacement text after history/reset transitions.

**Rationale:** Shared query/selection behavior is valuable, while text-control behavior differs significantly by renderer and input method.

### 2. Use explicit controlled ownership

**Choice:** The reusable model is authoritative for prompt interaction state during an open session. Applications remain authoritative for whether the prompt is mounted/open, candidate/history/validation snapshots, domain data, and effects. Controlled component wrappers synchronize explicit open/reset/catalog messages rather than mutating the model from two sources.

**Rationale:** Authority must be testable. Hidden synchronization between props, Dioxus signals, and local widget fields recreates the divergence this change is intended to remove.

### 3. Supply completion as immutable generation-bound snapshots

**Choice:** A completion snapshot contains stable candidate IDs, labels, optional detail/group/match text, enabled/disabled state, deterministic source order, completion status, and generation. It contains no callbacks or arbitrary domain payload. Applications map an accepted candidate ID back to domain data after dispatch.

Replacement preserves the active ID when still eligible; otherwise a documented first/nearest/no-active repair policy applies. Duplicate/empty IDs, stale generation, malformed labels, excessive candidates, and contradictory enabled state fail closed.

**Rationale:** Snapshots support async callers without putting async execution into Ratcore and stable identity survives filtering and reorder.

### 4. Keep matching and ordering explicit

**Choice:** Prompt configuration selects no completion, caller order, exact/prefix filtering, or existing Ratcore fuzzy scoring from a bounded vocabulary. Tie-breaking and disabled-candidate navigation are explicit. Domain-specific matching remains outside the generic core unless represented by a supplied ordered snapshot.

**Rationale:** A generic callback or expression language would make replay nondeterministic and hide I/O or expensive work.

### 5. Treat history as supplied data with explicit policy

**Choice:** History has a stable namespace, generation, ordered entries, and policy. The pure reducer supports previous/next navigation, preserves the pre-navigation draft, repairs on replacement, and returns projected replacement text. Persistence, deduplication across sessions, maximum retained entries, redaction, and storage failure belong to the application unless one bounded pure policy is explicitly configured.

History is disabled by default for prompts classified as sensitive; secret-entry components are not introduced by this change.

**Rationale:** Navigation is reusable, but durable history and privacy require application policy.

### 6. Make acceptance generation-checked and typed

**Choice:** Candidate acceptance emits candidate ID, visible value where appropriate, and observed candidate/input generation. Free-text acceptance emits committed text and input revision. Basic policies such as allow-empty/trim may be configured. Domain validation arrives as an explicit accepted, pending, or rejected snapshot tied to input revision; Ratcore does not invoke validator closures.

Disabled, stale, missing, ambiguous, pending-validation, or rejected values do not close the prompt and preserve the accepted model with recovery diagnostics. Shells revalidate authorization and execute effects afterward.

**Rationale:** A prompt can prove which value the user accepted without pretending that string acceptance authorizes an application operation.

### 7. Keep lifecycle bounded

**Choice:** The pilot supports initialize/open-reset, input replacement, snapshot replacement, movement, explicit active candidate, history movement, submit, cancel, and close acknowledgement. It does not implement recursive prompts. Applications may sequence multiple sessions through typed runtime messages, but only one session state is owned by each prompt instance.

**Rationale:** Recursive editing adds focus restoration, reentrancy, and cancellation complexity without a demonstrated component need.

### 8. Promote through two bounded consumers

**Choice:** The first consumers are:

1. an action-prompt wrapper around the accepted production command-palette reducer/catalog; and
2. one Subwayrat prompt path that demonstrates either free-text/history or generic completion behavior.

The migration records which state remains domain-specific. Unrelated form, select, date, tag, and spreadsheet inputs remain inventoried candidates, not implied adopters.

**Rationale:** Two distinct consumers test whether the seam is real while preventing a workspace-wide input rewrite.

### 9. Replay production behavior and protect sensitive evidence

**Choice:** Replay adapters delegate query, movement, repair, history, acceptance, and cancellation to the production prompt reducer. Fixture metadata classifies whether input/history is safe to snapshot. Sensitive prompt values are omitted or deterministically redacted and cannot be used as ordinary showcase fixtures.

**Rationale:** Replay should prove mounted semantics without becoming an accidental credential log.

## Validation strategy

- Validate session, candidate, history, and validation generations and all stable identities and bounds.
- Test query revision, each matching/movement policy, disabled candidates, empty results, active repair, candidate replacement, and stale activation.
- Test history first/last, draft restoration, replacement, disabled policy, and no implicit persistence.
- Test free-text and candidate submit under accepted, pending, rejected, stale, empty, and disabled conditions.
- Compare production command-palette and Subwayrat adapter transitions, outputs, and diagnostics through the same reducer.
- Preserve controlled component callbacks and prove outputs execute only after reducer state borrows end.
- Search Ratcore for provider callbacks, futures, channels, files, browser APIs, clocks, renderer event types, and global prompt state.

## Risks / Trade-offs

- Over-generalizing command-palette behavior can make domain prompts awkward. Keep wrappers and policy vocabularies bounded.
- Whole candidate snapshots may be large. Bound the pilot and coordinate with virtualized collection projections rather than adding fetching or caches here.
- Renderer-owned cursor state must repair when history changes text. Require an explicit projected replacement contract and adapter tests.
- Async completion can race input. Generation checks will visibly discard stale snapshots; applications must issue replacement requests correctly.
- Prompt histories can contain sensitive data. No automatic persistence or replay capture is allowed.
