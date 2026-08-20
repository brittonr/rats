## Phase 1: Inventory and identity policy

- [x] [serial] r[semantic_identifiers.inventory] Inventory every selected Ratcore public primitive `*Id` alias and role-bearing ID/reference field, including namespace owner, producer, consumer, map/set usage, serialization, malformed-input policy, and compatibility surface.
- [x] [serial] r[semantic_identifiers.inventory] Decide which action references share the registry namespace and which shell, chrome, pointer, notification, focus, hierarchy, document, and fixture identities remain separate; record rejected unifications.
- [x] [parallel] r[semantic_identifiers.representation] Define the role-only versus validated-ID policy, private representation, trait implementations, borrowed lookup, serialization, raw DTO boundary, and deprecation conventions.
- [x] [parallel] r[semantic_identifiers.compatibility] Capture current constructor, field-literal, serialized, snapshot, and renderer-adapter compatibility baselines and identify active Cairns that must consume the new identities.

## Phase 2: Workspace and action identities

- [x] [serial] r[semantic_identifiers.workspace] Replace workspace, tab, and pane live/persisted primitive aliases with compiler-distinct identities and add a typed retired-ID representation without silently changing global uniqueness or stale-ID behavior.
- [x] [parallel] r[semantic_identifiers.workspace.scenario] Add positive workspace command/reducer tests and type-separation evidence for cross-entity and live/persisted argument swaps, duplicate IDs, stale IDs, focus repair, and restore mapping.
- [x] [serial] r[semantic_identifiers.action_routing] Introduce canonical `ActionId` and migrate registry descriptors, diagnostics, projections, workspace invocation, desktop-menu action references, and proven shell/chrome/pointer registry routes.
- [x] [parallel] r[semantic_identifiers.action_routing.scenario] Prove action IDs cannot be exchanged with menu/item/target IDs, preserve duplicate/missing/disabled action diagnostics, and compare keymap/menu/palette/toolbar/help projection identity.

## Phase 3: Remaining shared model identities

- [x] [serial] r[semantic_identifiers.focus] Add distinct focus scope and node IDs throughout scopes, parent references, maps, traversal state, transitions, errors, and renderer projections.
- [x] [parallel] r[semantic_identifiers.focus.scenario] Test unknown scope versus node diagnostics, modal entry, focus restore, active transitions, map lookup, and compile-time scope/node separation.
- [x] [serial] r[semantic_identifiers.notification] Replace notification, activity, and local notification-action aliases with concrete identities and migrate commands, diagnostics, projections, sets, and adapters.
- [x] [parallel] r[semantic_identifiers.notification.scenario] Prove notification/activity/action arguments cannot be permuted while duplicate, stale, disabled, expiry, and projection behavior remains deterministic.
- [x] [serial] r[semantic_identifiers.shared_models] Migrate selected chrome surface/item and pointer target IDs, hierarchy node IDs, knowledge document references, fixture references, and browser/edge/parity catalog references according to the approved namespace inventory.
- [x] [parallel] r[semantic_identifiers.shared_models.scenario] Add reference-integrity, duplicate/unknown ID, borrowed lookup, ordering, formatting, and renderer/evidence projection tests for each migrated domain.

## Phase 4: Compatibility and verification

- [x] [serial] r[semantic_identifiers.compatibility] Add documented migration helpers or deprecations for public primitive constructors and field access, preserve transparent wire text or explicit DTO mappings, and remove temporary conversions that permit cross-domain exchange.
- [x] [parallel] r[semantic_identifiers.representation.scenario] Test raw malformed input conversion, accepted typed model construction, serialization round trips where applicable, and stable text at renderer/persistence boundaries.
- [x] [parallel] r[semantic_identifiers.boundary] Add a static audit for remaining public primitive `*Id` aliases and require an explicit exception for renderer-private or intentionally generic IDs.
- [x] [serial] r[semantic_identifiers.verification] Update identity, invariant, action, focus, notification, knowledge, fixture, and active-change coordination evidence; run focused formatting, Ratcore, affected renderer packages, metadata, hygiene/quality, and Cairn checks without weakening malformed-input diagnostics or compatibility failures.

## Verification evidence

- `cargo test -p ratcore`: 261 unit tests and 13 doctests pass, including seven compile-fail identity-separation examples; checked-in snapshot and replay evidence remains unchanged.
- `cargo test -p rat-tree -p rat-ratzilla`: 34 unit tests and Rat Tree doctests pass.
- `cargo test -p met-tree -p met-widgets`: Met Tree's 6 tests pass and 137 of 138 Met Widgets tests pass; the remaining pre-existing `workspace_shell::tests::diagnostics_and_disabled_actions_remain_visible` failure expects a model-level diagnostic helper to include a pane-local diagnostic and is unchanged from `HEAD`.
- `cargo check --workspace --all-targets`, focused `cargo fmt --check`, `cargo metadata --no-deps --format-version 1`, and `ratcore/check-semantic-identifiers.sh` pass.
- Strict Clippy remains blocked by the repository's broad pre-existing denied-lint baseline (wildcard imports, argument-count/style findings, raw-string hashes, and related findings); no lint level was weakened.
- Cairn content validation reports zero content issues, but `cairn validate --strict`/`cairn doctor` remain blocked because the configured `cairn-policy/generated/cairn-policy.json` is absent from the checkout.
