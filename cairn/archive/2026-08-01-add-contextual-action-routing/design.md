## Context

An action descriptor answers what a command is. A contextual route answers whether it can run now and which active owner receives it. The route must be shared because the same action appears on several command surfaces, yet execution must remain local because a handler may mutate app-owned state or request effects.

The current focus graph and workspace shell provide the necessary accepted inputs: active focus, scopes, pane/workspace identities, action metadata, and typed commands. The typed application runtime provides the effect boundary. This change connects those pieces without turning Ratcore into an object/event framework.

## Source adoption decision

Before implementation, record immutable Qt and GPUI/Zed source or documentation identities, licenses, and copied-versus-adapted status.

| Source | Adapt | Reject |
| --- | --- | --- |
| Qt | Stable actions separate from presentation, shortcut contexts, model/view command targeting, enablement reflected on every action surface | `QObject`, signals/slots, widget pointers, event loops, GUI-thread assumptions, or Qt shortcut types in shared logic |
| GPUI / Zed | Typed actions, focus/key-context chains, nearest-context dispatch, contextual keymaps, workspace command composition | Global/window contexts, entities, closures, async tasks, element lifecycle, or framework focus handles in Ratcore |

Rats uses original typed data and reducers. Copied algorithms or tables require explicit provenance and notices.

## Decisions

### 1. Separate action identity, handler registration, and route

**Choice:** `ActionId` continues to identify the command. A handler registration has its own typed identity and declares an owner `ActionContextId`, applicability predicate, priority, propagation policy, and enablement metadata. Resolution returns a route naming the action, registration, owner context, observed generation, and provenance.

**Rationale:** An action can have several contextual implementations without inventing several user-visible command IDs.

### 2. Model contexts as immutable accepted snapshots

**Choice:** An action-context snapshot contains stable context IDs, parent links, deterministic sibling/order data, generation, active/visible/enabled state, modal boundary metadata, associated focus scope/node where applicable, and a bounded set of typed facts. Validation rejects duplicates, cycles, missing parents, stale focus links, contradictory modal ownership, and malformed facts.

**Rationale:** Resolution should be replayable and should not consult mutable renderer context or arbitrary application globals.

### 3. Use a bounded predicate AST

**Choice:** Applicability uses a small pure predicate vocabulary such as always, all, any, not, fact-present, typed fact equality, context kind, focused/ancestor, and action-state checks. Predicate depth, node count, and value types are bounded and validated. Arbitrary code and string evaluation are forbidden.

**Rationale:** Context expressions are useful for declarative keymaps and menus, but an unrestricted language creates hidden execution and denial-of-service risks.

### 4. Resolve through an explicit active chain

**Choice:** The caller supplies or derives a validated active context chain from focus toward the surface/application root. Resolution filters registrations by current action, context membership, predicates, enablement, and modal policy. The nearest eligible context wins; priority breaks registrations within the same context; stable registration ID is ordering evidence but not permission to resolve an otherwise ambiguous equal-priority conflict.

**Rationale:** Nearest-context behavior matches editor expectations while deterministic ambiguity diagnostics prevent registration order from silently choosing behavior.

### 5. Make propagation and modal behavior explicit

**Choice:** Registrations declare stop, bubble, root-only, or focused-chain policy from a closed vocabulary. Modal boundaries block routes outside the active modal scope unless the action or boundary explicitly allows application-level escape behavior. Destructive actions default to non-bubbling policy.

**Rationale:** Implicit bubbling can invoke the wrong pane or bypass a modal.

### 6. Derive command-surface enablement from route probes

**Choice:** Menus, palettes, toolbars, shortcut help, and semantic actions ask the same resolver for a non-executing route probe. Projections include target provenance or disabled/block reason. Invocation re-resolves against an observed generation and rejects stale routes rather than trusting old enabled UI.

**Rationale:** Visible enabled state and actual dispatch must agree while still handling state changes between render and activation.

### 7. Keep execution in the typed shell

**Choice:** Ratcore returns a typed accepted route. Renderer/application shells map the registration ID or application target to local update messages/effect requests after resolution. Completion returns through the typed runtime. Ratcore never stores or invokes executable handlers.

**Rationale:** Routing policy is pure; execution has lifecycle, effects, and application ownership.

### 8. Pilot with workspace contexts

**Choice:** The pilot includes application root, workspace, pane, editor/tree content, and modal contexts. Representative actions cover pane close, find, select all, refresh, command palette, and modal dismiss with overlapping handlers, disabled owners, focus changes, stale generations, and modal blocking.

**Rationale:** This slice exercises local override, fallback, and safety behavior using existing shell semantics.

### 9. Keep UI context distinct from authorization

**Choice:** A route can report UI applicability but does not grant permission to filesystem, process, network, or terminal effects. Effect executors revalidate application authorization and capability policy as required.

**Rationale:** A disabled menu item is not a security boundary.

## Validation strategy

- Validate context snapshots, registration catalogs, bounded predicates, active chains, and deterministic ordering.
- Test nearest context, same-context priority, explicit bubble/stop/root behavior, modal blocking, fallback, disabled owners, no handler, and equal-priority ambiguity.
- Verify route probes and invocation agree at the same generation and stale invocation fails closed after context/focus change.
- Replay equivalent key, menu, palette, pointer, and semantic requests through the same resolver.
- Confirm accepted routes become typed runtime messages/effects only in shells.
- Search Ratcore for framework callbacks, context objects, executors, windows, raw events, and side-effectful predicate evaluation.

## Risks / Trade-offs

- A generic context expression language can become hard to reason about. Keep facts typed, predicates bounded, and diagnostics inspectable.
- Re-resolution may disable an action between display and activation. Rejecting stale invocation is safer than executing against the wrong pane.
- Context chains differ between DOM, terminal, and native widget trees. Build them from the shared focus/workspace model where possible and require explicit adapter evidence where not.
- Too many context-specific handlers can fragment command semantics. Preserve one `ActionId` and document when contextual implementations are legitimate.
