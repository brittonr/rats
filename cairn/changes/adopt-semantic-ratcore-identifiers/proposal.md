## Why

Ratcore names many semantic identifiers but represents them as primitive aliases or repeated `String`/`u32` fields. `LiveId` and `PersistedId`, `NotificationId` and `ActivityId`, `ChromeItemId` and `ChromeActionId`, `PointerTargetId` and `PointerActionId`, `PanelId`, and hierarchy `NodeId` therefore remain interchangeable with their backing primitives. Constructors with several IDs can compile when arguments are swapped, maps lose their key domain, and downstream renderer code repeatedly converts typed intent back into untyped text.

Existing opaque identifiers in `rat-nodegraph`, `rat-layers`, `rat-scrolltile`, and terminal image dimensions demonstrate the desired direction. Ratcore needs one documented identity policy and a staged migration for its public shared contracts before the active command-model and persistence work make more primitive aliases durable.

## What Changes

- Inventory Ratcore primitive ID aliases and cross-record ID references, classify their namespaces, and identify which action and panel references are genuinely shared.
- Replace workspace aliases with entity- and lifetime-specific workspace, tab, and pane identities so live and persisted IDs, and IDs of different entity kinds, cannot be exchanged accidentally.
- Introduce a canonical action identity for registry-backed commands and use distinct newtypes for menu items, chrome surfaces/items, pointer targets, focus scopes/nodes, notifications, activities, hierarchy nodes, documents, fixtures, and other independent namespaces.
- Reuse a canonical identity across projections only when values belong to the same namespace; otherwise preserve a separate newtype even when the serialized text is identical.
- Keep malformed external records representable at raw validation boundaries so deterministic empty/duplicate/stale diagnostics are not lost merely to gain type safety.
- Define private backing fields, explicit string access, formatting, map lookup, ordering, hashing, and transparent serialization behavior where persistence or existing wire data requires it.
- Migrate pure models, reducers, commands, diagnostics, projections, renderer adapters, fixtures, examples, and tests in bounded domain slices with compile-fail or type-signature evidence for formerly swappable arguments.

## Out of Scope

- Docking panel, node, zone, legacy-name, and layout snapshot migration, which is owned by `type-docking-identities`.
- Wrapping every label, title, message, category, source name, local loop index, coordinate, or renderer-private string.
- Treating a newtype as validation when the existing contract intentionally accepts malformed raw input for diagnostics.
- Adding UUID generation to caller-defined textual IDs or changing stable serialized ID text.
- Replacing closed string vocabularies with enums; that requires feature-specific decisions.
- A workspace-wide breaking release without per-crate compatibility inventory and migration notes.

## Impact

- **Files**: Ratcore workspace shell, action registry and desktop menu, focus, notification/activity, chrome, pointer routing, hierarchy, knowledge adapters, catalog/showcase models, their renderer adapters, examples, tests, and identity/invariant documentation.
- **API compatibility**: public fields, map keys, command payloads, diagnostics, constructors, and return values gain semantic types. String-based convenience may remain only at explicit construction/ingestion boundaries; direct primitive field construction receives a documented migration.
- **Serialization**: textual representations remain stable through transparent wrappers or explicit DTO conversion; raw malformed payloads continue to fail through deterministic validation.
- **Coordination**: the active Dioxus command-model change should consume the canonical `ActionId`; application persistence should map typed live/persisted IDs through dedicated DTOs rather than reintroducing primitive aliases.
- **Testing**: type separation, raw-to-typed conversion, duplicate/stale diagnostics, map lookup, ordering, serialization round trips where applicable, renderer projection parity, focused package checks, and Cairn gates.
