## Context

The current registry stores `Option<ActionShortcut>` on each action and projects it into one keymap row and one display label. The current Subwayrat keymap stores `HashMap<Mode, HashMap<Chord, Action>>`, where `Chord` is built from a Crossterm event. This is adequate for isolated one-key widget modes but not for a shared command system with nested overlays, focused content, workspace commands, user overrides, and multiple renderer targets.

The active contextual-action-routing change answers which registered handler owns an `ActionId` for the accepted focus/context generation. It must not also parse key sequences. Conversely, this change must not select handlers. The intended pipeline is:

`physical event -> renderer normalization -> logical key-sequence resolution -> ActionId -> contextual route probe/invocation -> shell-owned execution`.

## Source adoption decision

Before implementation, record an immutable GNU Emacs source or documentation identity and applicable licensing facts.

| Emacs concept | Adapt | Reject |
| --- | --- | --- |
| Key sequences and prefix maps | Bounded logical sequences, pending-prefix state, explicit continuation projection | Lisp vectors/strings, character encoding rules, command symbols, or copied GPL implementation |
| Ordered active keymaps | Explicit validated layer order and deterministic shadowing | Dynamic variable lookup, buffer object mutation, global mutable maps, or insertion-order behavior |
| Transient maps | Explicit generation-bound transient layers with shell-owned activation and cancellation | Hidden recursive command loops or timers in shared logic |
| Self-documentation | Describe sequence, where-is action, active map/layer provenance, conflicts, and continuations | Emacs help-buffer rendering or assumptions about Emacs key notation |

Behavior should be independently implemented from published semantics. Any copied code or tables require an explicit license decision and applicable notices before landing.

## Decisions

### 1. Model logical input separately from physical events and display text

**Choice:** Ratcore receives a logical keystroke made from a bounded key token and canonical modifier set. Renderer adapters own Crossterm/DOM/Iced conversion, key location, repeat events, IME composition, platform reservation, and user-facing glyph/notation. Text composition is not interpreted as a command sequence unless the owning surface explicitly classifies it as shortcut input.

**Rationale:** Physical event models and available modifiers differ. The shared resolver needs stable semantic equality, not backend structs or one platform's display spelling.

### 2. Separate bindings from action descriptors

**Choice:** A binding catalog contains stable binding identity, `ActionId`, non-empty bounded `KeySequence`, source/provenance, layer association, enabled state, and override/default metadata. An action can have multiple bindings. The action registry remains the source of labels, descriptions, categories, and route identity.

The compatibility inventory decides whether `ActionDescriptor::shortcut` becomes a convenience/default input, a deprecated projection shell, or a migrated field. It must not remain a second authoritative binding store.

**Rationale:** Commands and bindings have different cardinality and lifecycle. User overrides and transient maps should not clone action descriptors.

### 3. Reuse contextual action facts without duplicating contextual routing

**Choice:** Active binding layers reference accepted semantic context/layer identities and a generation derived from the contextual action/focus snapshot. Layer activation, precedence, and optional modal/transient status are explicit data. Binding applicability may consume the accepted bounded context facts from contextual routing, but this change does not add another expression language or choose handler registrations.

**Rationale:** Key choice and handler choice are distinct, but both must observe the same accepted context generation.

### 4. Resolve through validated bounded prefix structures

**Choice:** Catalog validation builds or validates a deterministic prefix representation with limits on sequence length, bindings per layer, active layers, and continuation fan-out. Empty sequences, duplicate binding IDs, unknown actions/layers, unsupported key tokens, equal-precedence duplicates, and exact-versus-longer-prefix conflicts at one effective precedence fail closed.

Across precedence levels, the highest eligible layer controls whether the current input is a completed binding or a prefix. Lower layers cannot bypass a higher transient/modal prefix. Stable IDs order diagnostics and projections but do not silently break semantic ambiguity.

**Rationale:** Prefix handling must be predictable and bounded under untrusted configuration.

### 5. Make pending sequence state explicit and generation-bound

**Choice:** The pure reducer stores accepted prefix strokes plus the catalog/context generation they observed. Inputs include stroke, cancel, explicit expire, reset, and accepted catalog/context replacement. Outcomes include pending continuations, resolved `ActionId` and binding provenance, cancelled, expired, unbound, blocked, ambiguous, and stale.

No clock is read in Ratcore. A renderer or application runtime may schedule expiry and later submit an explicit generation-bound expire message. Context or catalog replacement repairs or cancels pending state according to one documented fail-closed policy.

**Rationale:** Explicit state supports replay and prevents a prefix started in one pane or modal from invoking a command after focus changes.

### 6. Route only after key resolution

**Choice:** A resolved binding returns an `ActionId` and provenance receipt. Contextual action routing then probes or invokes that action against the same or a revalidated context generation. A binding cannot embed a handler callback or bypass route checks. Disabled/unhandled route results remain distinct from unbound key-sequence results.

**Rationale:** Users need diagnostics that distinguish “no binding” from “binding exists but the action cannot run here.”

### 7. Treat introspection as a first-class projection

**Choice:** Pure projections answer at least:

- what the current sequence means in the accepted layer stack;
- which continuations are available for a pending prefix;
- which binding and layer won;
- which bindings were shadowed or disabled and why;
- all accepted bindings for an action;
- source/default/override provenance and platform support status.

Menus, palettes, shortcut help, leader-key, and a future describe-key surface consume these projections rather than reconstructing labels or precedence.

**Rationale:** Layered keymaps are usable only when users can inspect them.

### 8. Upgrade keybinding editing atomically

**Choice:** Capture and editing operate on complete sequences and support multiple bindings per action according to explicit policy. Assign, add, replace, clear, and reset validate the whole candidate catalog atomically. Prefix conflicts, layer conflicts, reserved sequences, unsupported strokes, excessive length, duplicate overrides, and stale generations preserve the previous accepted catalog and return recovery diagnostics.

**Rationale:** Applying strokes incrementally could leave the catalog in an ambiguous prefix state.

### 9. Preserve renderer capability truth

**Choice:** Each adapter reports which logical key tokens/modifiers it can normalize. Unsupported Meta/Super/location/dead-key behavior remains explicit. Display formatting is renderer/platform-local but binds back to the same sequence identity. Similar display text is not proof of equal input capability.

**Rationale:** Terminal, browser, and native backends expose different keyboard facts.

## Validation strategy

- Validate logical keys, sequence bounds, binding IDs, action/layer references, exact-prefix conflicts, duplicate effective bindings, and deterministic ordering.
- Property-test prefix resolution across layer permutations without relying on hash-map iteration order.
- Test pending state under stroke, cancellation, expiry, context/catalog generation replacement, modal/transient activation, and stale messages.
- Prove resolved actions pass through production contextual routing and direct handler dispatch is rejected by adapter tests or inventory evidence.
- Test describe-key/where-is/continuation projections against the same production catalog and resolver.
- Exercise one-stroke compatibility plus sequence add/replace/clear/reset and conflict recovery in the keybinding editor.
- Compare equivalent logical sequences and diagnostics across Subwayrat, Meteorite, and applicable maintained/experimental adapters without requiring equal physical event bytes.

## Risks / Trade-offs

- A general keymap engine can become a second policy language. Layer activation must reuse accepted context facts and stay bounded.
- Prefix waiting adds latency and timeout policy. Reject ambiguous exact/prefix catalogs at one precedence and keep expiry explicit.
- Multiple bindings complicate existing projections and compatibility. Migrate one authoritative catalog before deprecating convenience fields.
- Platform keyboard capability differs substantially. Preserve unsupported reasons instead of normalizing unavailable information.
- GPL Emacs source is not a code donor for this workspace by default. Prefer independent behavior design and require explicit review before any copying.
