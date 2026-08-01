## Context

The workspace uses a functional-core/imperative-shell boundary:

- Ratcore owns renderer-neutral state, commands, reducers, effect requests, projections, diagnostics, and replay evidence.
- Meteorite owns Dioxus signals, hooks, DOM events, component lifecycle, focus mechanics, and execution of browser/native effects.
- Subwayrat owns Ratatui widget state and terminal event adaptation.

The workspace-shell reducer is the strongest current transition precedent: explicit model and command inputs produce an accepted or preserved model, typed effects, and deterministic diagnostics. The leader-key core similarly owns navigation while its Dioxus overlay adapts physical keys. The command palette does not yet follow that boundary end to end. Its production Dioxus component and replay target are separate behavioral implementations.

## Source adoption decision

Reviewed source: `mibes404/dioxus_tea` version `0.1.10`, revision `627f0b96f8a168f443c73f19bc0e92b8f8cb2bda`.

| Source element | Decision | Rats treatment |
| --- | --- | --- |
| Read-only model handle with typed `send` | Adapt | Provide read-only state access and typed `dispatch`; do not expose the inner writable signal. |
| Plain Rust update tests | Adopt | Test Ratcore reducers directly, without mounting Dioxus. |
| Context-provided handle | Adapt | Permit explicit application-level context provision; do not auto-inject or require hidden context for reusable components. |
| `TeaModel` trait | Reject | Keep domain-specific free reducers and outputs; Ratcore must not depend on a Dioxus-dependent trait crate. |
| `Default + Clone + PartialEq` model bounds | Reject | Accept an explicit initializer and require only bounds demanded by the selected Dioxus storage/adapter implementation. |
| Unbounded `use_coroutine` dispatch | Reject for pure updates | Dispatch pure transitions synchronously; app-owned async effects may later return messages through the typed application runtime. |
| In-place model-only update | Reject as the common contract | Preserve typed effects, diagnostics, selection/close outputs, and accepted/preserved state information. |
| README render-time `send` example | Reject | Initialization occurs in the hook initializer or explicit lifecycle message, never by unconditional dispatch during render. |

The reviewed Cargo metadata declares `MIT OR Apache-2.0`; the checked-in license file contains MIT text. This change adapts ideas rather than copying source. Any later copied implementation must identify the copied region and preserve the applicable notice.

## Decisions

### 1. Put the binding in Meteorite and semantics in Ratcore

**Choice:** A small hook/handle lives in `met-hooks`. Command-palette model, message, reducer, output, and diagnostics live in Ratcore. DOM key conversion, focus, RSX, icons, callbacks, and Dioxus lifecycle remain in `met-command-palette`.

**Rationale:** This preserves dependency direction and allows the replay target or a future Subwayrat adapter to use the same behavior without Dioxus.

### 2. Bind a transition function rather than a framework model trait

**Choice:** The hook accepts an explicit initializer and a typed update adapter. Dispatch reads the current model, invokes update exactly once, commits an explicitly returned next model when the transition accepts a change, and returns typed non-model output to the caller. The exact Rust generics may be adjusted for Dioxus ergonomics, but the public behavior must not require a Ratcore model to implement a Dioxus-owned trait.

The adapter-level transition needs to distinguish at least:

- accepted next model versus preserved model;
- typed output such as selection or close request;
- diagnostics or another typed rejected outcome;
- whether reactive invalidation is required.

Existing domain output types may be mapped into this shape by closures. Ratcore does not gain a mandatory universal transition trait.

**Rationale:** This supports existing immutable reducers and fail-closed outcomes while keeping the hook small. Explicit accepted/preserved state also avoids requiring `PartialEq` solely to suppress rejected-state writes.

### 3. Dispatch pure transitions synchronously

**Choice:** `dispatch` completes the pure reducer and model commit before returning its typed output. It does not spawn a task, enqueue onto an unbounded channel, or run effects. Reentrant dispatch during a reducer is unsupported; follow-up messages occur after the first dispatch returns.

**Rationale:** Keyboard and pointer handlers need clear state ordering, and a pure transition does not benefit from async scheduling. Serialized I/O and subscriptions belong to the application-runtime effect owner, not a reusable state hook.

### 4. Keep context explicit and optional

**Choice:** The handle can be passed as a prop or explicitly provided by an application with Dioxus context. The hook does not automatically register a hidden context, and the command-palette component remains usable through ordinary controlled props and event handlers.

**Rationale:** Automatic context makes nested component instances and same-message-type stores harder to reason about. Application shells may still choose context for broad state.

### 5. Create one production command-palette interaction model

**Choice:** Introduce a Ratcore command-palette model driven by a renderer-neutral candidate catalog and typed messages. The catalog uses stable action IDs, labels, enabled state, disabled reasons, and other shared action metadata; icons and DOM-only presentation stay renderer-owned. The model owns query, active action identity, open/reset lifecycle state where needed, and cancellation/activation state or output.

The reducer covers at least:

- open/reset;
- query replacement and filtered-result recomputation;
- next/previous movement;
- pointer hover or explicit active-action change;
- activation of enabled, disabled, missing, or stale actions;
- cancellation/close;
- empty results and candidate-list replacement.

Fuzzy matching delegates to `ratcore::fuzzy`. Action enablement should adapt `CommandPaletteItemProjection` or an equally renderer-neutral catalog rather than inventing another incompatible action vocabulary.

**Rationale:** Stable identities survive filtering and catalog changes better than retaining only an index. Reusing action projections aligns disabled behavior with menus, keymaps, and workspace action surfaces.

### 6. Resolve current behavioral differences explicitly

**Choice:** Before changing the Dioxus component, tests inventory the current differences between production and replay behavior. Movement policy—wrap, clamp, or reject—must be explicit in model input or one documented shared policy. The implementation must also decide and test fuzzy versus substring matching, open/reset timing, whether selection requests close, disabled-item navigation, and active-item repair when results change.

Compatibility defaults should preserve documented production behavior unless a fail-closed invariant or accessibility requirement justifies a visible change. Any intentional change updates examples, replay fixtures, and evidence together.

**Rationale:** Merely moving code can hide a semantic change. A shared reducer is valuable only when policy is named and both adapters use it.

### 7. Make replay delegate to production behavior

**Choice:** `CommandPaletteReplayTarget` becomes an adapter around the production Ratcore model/reducer. Replay retains fixture dimensions, focus-target checks, event-step diagnostics, and state snapshot formatting, but it does not reimplement filtering, movement, activation, disabled handling, or cancellation.

Existing fixture hashes may change only when the recorded model state or documented policy changes. Such updates name the reason and regenerate accepted evidence rather than weakening assertions.

**Rationale:** This closes the current false-positive path where replay proves one model while Dioxus mounts another.

### 8. Preserve the component boundary

**Choice:** `CommandPalette` remains controlled by `open` and reports selection and close through callbacks. The Dioxus adapter converts DOM keys and pointer events into Ratcore messages, dispatches synchronously, and translates outputs into callbacks after the model borrow is released. Existing `PaletteItem` constructors/builders remain available or receive a documented migration path if enablement metadata is added.

**Rationale:** Applications should not need the generic hook or Ratcore internals merely to mount the component. Controlled props also keep multiple palette instances and application ownership explicit.

### 9. Gate broader promotion on evidence

**Choice:** This change pilots only the command palette. After closeout, a follow-up may evaluate tree navigation, table editing, searchable select, or date-picker state. Trivial visibility booleans are not migration targets by default. Public API expansion or async task ownership needs a separate Cairn if the first pilot does not establish a stable seam.

**Rationale:** A generic-looking hook can attract unrelated state. One bounded high-interaction pilot is enough to test the binding without turning Meteorite into a framework within a framework.

## Validation strategy

- Unit-test the Ratcore reducer for explicit initialization, query changes, movement policy, enabled/disabled activation, stale action IDs, empty results, candidate replacement, cancellation, and deterministic diagnostics.
- Test that rejected transitions preserve the accepted model and do not request a model write or reactive invalidation.
- Test binding ordering: initialization runs once per hook instance, dispatch invokes update once, state is committed before output handling, and no coroutine/channel is involved.
- Test the component adapter's key/pointer-to-message and reducer-output-to-callback mapping without moving DOM types into Ratcore.
- Run existing and updated command-palette replay fixtures against the production reducer and verify final model fields, diagnostics, and BLAKE3 evidence.
- Prove through metadata and static searches that `dioxus-tea`, `futures-util` for this binding, Dioxus, and Meteorite do not enter Ratcore.
- Run focused `ratcore`, `met-hooks`, `met-command-palette`, `met-showcase`, formatting, quality, hygiene, and Cairn validation/gates.

## Risks / Trade-offs

- Dioxus hook generics can become difficult to document. Keep the adapter transition minimal and avoid a trait hierarchy.
- A synchronous dispatcher can expose nested-dispatch borrow errors. Effects and follow-up messages must run after dispatch returns, with tests for ordering.
- Command-palette movement and matching differences may alter fixture hashes or user-visible behavior. Resolve policy before migration and record intentional changes.
- Stable-ID selection may reveal duplicate or empty IDs previously tolerated by renderer-local vectors. Fail closed with diagnostics rather than selecting an ambiguous action.
- Fine-grained Dioxus stores may outperform whole-model signals for large state. This pilot is small; do not claim the binding is appropriate for every application model.
