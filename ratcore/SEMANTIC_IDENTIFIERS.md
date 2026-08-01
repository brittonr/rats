# Ratcore semantic identifier policy

Ratcore public identities are domain types, not aliases to their backing primitives. The internal `semantic_string_id!` helper generates concrete public types with private string storage, `new`, `as_str`, `into_inner`, `Display`, `AsRef<str>`, `Borrow<str>`, equality, ordering, and hashing. It does not generate conversions between identity domains or `Deref<Target = str>`.

These identifiers are **role-only**. Construction accepts empty or malformed text so existing validators can still report empty, duplicate, unknown, disabled, and stale data deterministically. Invariant-bearing parsing should use a separate raw DTO and atomic `TryFrom`; callers must not infer validation from the identifier wrapper alone.

String-backed IDs preserve existing text at renderer, snapshot, and persistence edges through `as_str`/`Display`. Ratcore currently has no Serde dependency and none of the migrated contracts had a direct Serde implementation, so no wire encoding was changed. A future persisted DTO must serialize the textual representation transparently and convert atomically.

## Namespace rules

- Reuse an identity only when records route to the same owning registry or entity namespace.
- Registry-backed menu, workspace, chrome, shell, and pointer actions use `ActionId`.
- Item, surface, target, scope, node, notification, activity, document, and fixture identities remain distinct.
- Workspace live IDs are distinct by entity kind and from each persisted kind. `RetiredLiveId` retains the entity kind while stale validation compares raw keys explicitly to preserve the former global stale-ID behavior.
- Renderer attributes and legacy callback APIs may convert an ID to text at the final adapter edge; shared projections stay typed.

## Compatibility

Constructors continue to accept `&str` and `String` through `Into<DomainId>`. Public field literals and enum payloads now require the corresponding identifier (`"value".into()` or `DomainId::new("value")`). `ActionRegistrySnapshot::action_by_raw_id` is the named compatibility/ingestion lookup; normal registry lookup accepts `&ActionId`.

The static boundary audit is:

```sh
./ratcore/check-semantic-identifiers.sh
```

The only allowed public primitive `*Id` aliases are `arrange::PanelId` and `docking::ShellPanelId`. Both belong to the docking identity migration tracked by `type-docking-identities`; this change must not partially redefine that namespace.
