## Context

Several Ratcore declarations look typed while remaining aliases:

- workspace `LiveId` and `PersistedId` both expand to `String`;
- action, shell, chrome, pointer, notification, activity, and hierarchy identifiers expand to primitive types;
- focus, knowledge, and fixture references use repeated raw strings without aliases;
- constructors such as workspace `Focus::new`, chrome control construction, desktop menu action construction, and notification diagnostics accept adjacent values that become the same Rust type.

The change must improve role safety without erasing the project's fail-closed validation model or producing one universal `Id(String)` that simply moves primitive obsession behind a generic name.

## Decisions

### 1. Classify identity namespaces before adding wrappers

**Choice:** Publish an inventory containing the declaring type, backing primitive, namespace owner, producers, consumers, map/set uses, serialization status, malformed-input policy, and whether the value is a reference to another shared contract.

**Rationale:** `ChromeActionId` may be the same namespace as registry `ActionId`, while `ChromeItemId` is not. Names alone are insufficient evidence for unification.

### 2. Use domain identities, not a universal untyped ID

**Choice:** Public contracts use meaningful concrete types such as `ActionId`, `FocusScopeId`, `FocusNodeId`, `NotificationId`, `ActivityId`, `DocumentId`, and `FixtureId`. A private macro may remove boilerplate, but generated public types retain domain names and independent Rust identity.

**Rationale:** `Id(String)` or aliases back to it would still allow unrelated IDs to cross. Domain names also improve diagnostics and API documentation.

### 3. Type workspace identity by entity and lifetime

**Choice:** Workspace, tab, and pane live IDs are distinct from each other and from their persisted forms. The implementation may use explicit six wrappers or a tagged generic with public aliases to distinct marker instantiations, provided the compiler rejects every cross-kind and live/persisted exchange. Retired IDs use a typed sum such as `RetiredLiveId` rather than an untyped mixed set.

Existing global-uniqueness behavior, if required by validation, is checked through explicit raw-key comparison; introducing entity types must not silently relax accepted invariants.

**Rationale:** Merely changing `LiveId` and `PersistedId` into two wrappers still permits workspace, tab, and pane arguments to be swapped.

### 4. Canonicalize action identity only at real registry routes

**Choice:** Add `ActionId` to the shared action registry. Registry projections, workspace action invocation, desktop menu action references, and shell/chrome/pointer action fields use it when they target that registry. Local callback keys or notification-local action keys remain distinct unless evidence proves registry membership.

**Rationale:** Sharing a type should express a shared namespace, not visual similarity or a common suffix.

### 5. Preserve malformed-input diagnostics through raw boundaries

**Choice:** Role newtypes are not automatically claimed to prove non-empty, normalized, or registered identity. Where a core validates caller-supplied malformed records, either:

- the role wrapper permits raw text and validation remains explicit; or
- a raw DTO uses primitives and converts atomically into a validated model.

The selected pattern is documented per domain. Empty IDs, duplicates, unknown references, and stale IDs must retain stable diagnostics.

**Rationale:** Making invalid values unconstructable can be useful, but it must not make persisted/configured bad data impossible to diagnose.

### 6. Keep backing values private and conversions explicit

**Choice:** String-backed identities normally provide `as_str`, `AsRef<str>`, `Borrow<str>` where keyed lookup needs it, `Display`, and derives for clone/equality/order/hash. They do not implement implicit conversion between identity domains. `Deref<Target = str>` is avoided unless a focused ergonomics review proves it necessary. Numeric IDs expose checked construction/access rather than arithmetic.

`From<&str>`/`From<String>` may be provided for role-only wrappers. Invariant-bearing wrappers use `TryFrom` or raw-to-validated conversion.

**Rationale:** Private fields prevent callers from depending on representation, while explicit conversion makes domain erasure visible.

### 7. Preserve serialization and evidence text

**Choice:** Existing serialized textual IDs remain byte-compatible through `serde(transparent)` where Serde is already part of the contract, or through explicit durable DTO mappings. Snapshot text and hashes change only when formatting necessarily changes, and such changes receive named evidence updates.

**Rationale:** Type safety should not gratuitously invalidate layouts, fixture evidence, or application persistence.

### 8. Migrate by bounded domain slices

**Choice:** Land in this order unless compatibility inventory identifies a safer sequence:

1. shared identity helpers and workspace IDs;
2. canonical action routing and action-surface IDs;
3. focus and notification/activity IDs;
4. chrome and pointer target/item IDs;
5. hierarchy, document, fixture, and remaining selected Ratcore references;
6. renderer adapters, examples, documentation, and compatibility cleanup.

Each slice compiles and tests independently. Temporary primitive compatibility functions are named and deprecated; no bidirectional blanket conversions between domains are added to make migration compile.

**Rationale:** A single mechanical workspace edit would be difficult to review and could hide namespace mistakes.

## Validation strategy

- Add positive construction, formatting, ordering, hashing, borrowed map lookup, and serialization tests where relevant.
- Add compile-fail documentation tests or small signature assertions proving workspace/tab/pane, action/item, scope/node, notification/activity, and document/fixture IDs cannot be exchanged.
- Preserve negative tests for empty, duplicate, unknown, stale, and cross-reference failures at raw validation boundaries.
- Compare renderer projections before and after migration at their string/serialized edge.
- Search for remaining public primitive aliases matching `*Id` and require every exception to be documented.
- Run focused Ratcore and affected renderer packages, formatting, metadata, quality/hygiene, and Cairn validation.

## Risks / Trade-offs

- This is a broad public API migration. Bounded slices and explicit compatibility notes are mandatory.
- Convenience `From<&str>` can preserve source ergonomics but does not validate identity. Documentation must distinguish role safety from value validity.
- Generic marker IDs reduce boilerplate but can make diagnostics and rustdoc harder to read. Prefer explicit exported names.
- `Borrow<str>` makes map lookup ergonomic but exposes the textual key convention; only implement it where textual identity is already part of the contract.
- Existing active changes may introduce new primitive IDs during migration. Their closeout checks must use the canonical types or record an ordering blocker.
