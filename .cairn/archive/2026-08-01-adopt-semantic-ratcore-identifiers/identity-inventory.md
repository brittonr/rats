# Semantic identity inventory and compatibility baseline

This inventory records the selected Ratcore migration. `Ratcore/SEMANTIC_IDENTIFIERS.md` is the maintained policy; this file preserves the change-time classification and rejected unifications.

## Selected namespaces

| Namespace / type | Former representation and declarations | Owner and producers | Consumers and collections | External text / malformed-input policy | Compatibility result |
|---|---|---|---|---|---|
| `WorkspaceId`, `WorkspaceTabId`, `WorkspacePaneId` | shared workspace `LiveId = String` | workspace shell constructors, reducers, restore input | commands, focus, effects, views; retired-ID set and global uniqueness scan | role-only text; duplicate, unknown, and stale validation remains explicit | constructors accept strings; command fields require the correct live kind |
| `PersistedWorkspaceId`, `PersistedWorkspaceTabId`, `PersistedWorkspacePaneId` | shared `PersistedId = String` | workspace restore/application input | state and restore uniqueness scans | role-only text; raw duplicate payloads remain representable | durable text is unchanged; no live/persisted conversion exists |
| `RetiredLiveId` | mixed `BTreeSet<String>` | close reducer and restore/application setup | stale command/focus diagnostics | typed sum retains kind; explicit raw-key comparison preserves prior global stale behavior | `with_retired_live_id` accepts one of the three live ID types |
| `ActionId` | registry, workspace, keybinding, menu, chrome, shell, and pointer action strings | action registry and application action assembly | descriptor vectors, diagnostic ID vectors, blocked maps, keymap/leader/palette/menu/toolbar/help projections | role-only text so empty/duplicate/conflict diagnostics remain stable | typed `action`; named `action_by_raw_id` only for raw ingestion/compatibility |
| `DesktopMenuItemId` | desktop menu `id`, `parent_id`, focus IDs as strings | desktop menu declarations | parent/duplicate/mnemonic/accelerator sets and renderer focus projections | role-only text; missing parent and duplicate diagnostics unchanged | string-accepting constructors/builders retained |
| `FocusScopeId`, `FocusNodeId`, `FocusErrorId` | repeated focus strings | focus graph scope/node constructors | typed graph maps, traversal order, active/modal/restore state, transitions and projections | role-only text; unknown scope and unknown node remain separately typed diagnostics | graph lookups and transitions now require the correct identity |
| `NotificationId`, `ActivityId`, `NotificationActionId` | three aliases to `String` | notification/activity application records | records, commands, diagnostic subjects, projections and duplicate sets | role-only text; malformed local actions, duplicates, expiry, disabled and stale commands remain diagnostic | constructors accept strings; command payloads and diagnostic fields are typed |
| `ChromeSurfaceId`, `ChromeItemId` | chrome aliases to `String` | chrome model and item constructors | duplicate item sets, diagnostics, projections, showcase evidence | role-only text; empty labels/actions and duplicate items remain representable | text is converted only by renderer attributes and evidence formatting |
| `MeteoriteOverlaySurfaceId` | overlay evidence alias to `String` | overlay evidence records | classification vectors, duplicate sets and diagnostics | role-only text; required-field validation remains explicit | evidence text remains identical |
| `PointerTargetId` | pointer target alias to `String` | renderer geometry adapters and hit regions | capture state, hit maps, routes and diagnostics | role-only text; stale/hidden/disabled/unsupported diagnostics remain explicit | docking and web adapters erase to text only at their pre-existing raw boundaries |
| `NodeId` | `u32` alias | tree adapters / checked index conversion | tree maps, expanded sets, rows and renderer state | private `u32`; `new`, `get`, `From<u32>`, checked `TryFrom<usize>` | numeric value and ordering are unchanged; no arithmetic API is exposed |
| `DocumentId` | knowledge document and cross-record strings | knowledge workspace adapter | heading/tag/agenda/search references, backlink and graph maps | role-only text; unknown cross-references and duplicate documents remain explicit | constructors accept text; panel maps now retain document keys |
| `FixtureId`, `FixtureStateId`, `FixtureControlId` | catalog IDs and fixture references as strings | showcase fixture catalog | coverage, parity, browser support/navigation, edge cases, snapshot docs, maps and sets | role-only text; malformed/duplicate/unknown/stale coverage diagnostics remain explicit | showcase/manifest constructors accept text; renderer display rows convert at final edge |

`ActionId` is intentionally reused by workspace invocation, desktop menu action references, chrome controls, window-shell controls, and pointer action routes because each of those values invokes the shared registry namespace. Their visual item/target IDs are not action IDs.

## Rejected unifications

- Workspace, tab, and pane are not one live namespace even though global duplicate/stale checks compare their raw keys.
- Live and persisted workspace IDs are never interchangeable.
- Desktop menu items, chrome items, pointer targets, focus nodes, and hierarchy nodes are not actions.
- Chrome surfaces and overlay-evidence surfaces are separate: overlay evidence also names web-native and renderer-owned surfaces.
- Focus scopes and focus nodes are separate, including in diagnostics.
- Notification-local actions are not registry actions without an explicit registry route.
- Notifications and activities are separate event streams.
- Knowledge documents and showcase fixtures remain separate even if an adapter uses the same text.
- Fixture states and controls are local fixture namespaces, not fixture identities.
- Replay script metadata IDs are a replay-corpus namespace, not automatically `FixtureId`; scripts can describe non-showcase probes.

## Explicit exceptions and follow-ups

| Primitive identity surface | Owner / namespace | Why retained | Follow-up |
|---|---|---|---|
| `arrange::PanelId = String` | docking layout panel | docking panel/node/zone/snapshot migration is explicitly outside this change | `type-docking-identities` |
| `docking::ShellPanelId = String` | docking/window shell panel | must move with canonical docking panel compatibility rather than creating a competing panel type | `type-docking-identities` |
| Replay metadata and evidence `fixture_id: String` | interaction replay corpus | IDs name replay scripts/evidence rows, including probes with no showcase catalog member | keep separate; add an explicit showcase reference if cross-catalog linking is introduced |
| Animation, renderer capability/feature, and Ratatui feature strings | their inventories | selected as vocabulary/evidence keys, not cross-record entity IDs in this migration | feature-specific typed-vocabulary changes |
| Renderer `host_id`, `content_slot_id`, generated DOM/data attributes | renderer/application slots | final renderer-private identity/text boundaries | convert from shared IDs explicitly where a shared reference exists |

## Baseline and evidence

Before migration, public constructors accepted strings and public field literals used `String`; snapshots and renderer attributes contained the raw text. After migration:

- convenience constructors still accept text;
- direct field literals and enum payloads require their domain ID;
- formatting and borrowed map lookup preserve the text convention;
- no selected contract had direct Serde support, so no wire format changed;
- checked-in snapshot documentation and replay hashes remain unchanged under the Ratcore tests;
- compile-fail docs prove action/item, workspace/tab/live/persisted, scope/node, notification/activity/local-action, and document/fixture separation;
- the static audit allows only the two docking aliases above.

Active Cairns coordinated by dependency order are `adapt-dioxus-command-model-binding` (consume `ActionId`), `expand-accessibility-semantic-tree` (extend typed focus nodes/scopes), `pilot-versioned-application-persistence` (typed DTO mapping), `type-docking-identities` (the two panel aliases), and fixture/renderer changes that consume typed projections rather than reintroducing primitive IDs.
