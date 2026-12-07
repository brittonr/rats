## Context

- The headless checklist requires: invariant and accepted-state model; ownership split; semantic messages, events, and intents; immutable projections and slots; accessibility roles, states, relations, actions, collection metadata, and focus; declared capabilities; structured diagnostics; normal, edge, invalid, and cross-adapter evidence. Declarations fail closed on missing ownership, hidden diagnostics, adapter recomputation, framework leakage, undeclared capabilities, and missing evidence.
- `iced-widgets` already has `tabs`, `date_picker`, `time_input`, `tree`, `listbox`, `menu`, and `dialog` adapters; Subwayrat and Meteorite have adapters or legacy widgets for each Core 10 family.
- `docs/elm-refactor-ledger.md`: controlled props, `update(&mut Model, msg) -> Transition`, no universal `App`/`Runtime` trait.
- `dispatch_resolved_binding` and `dispatch_workspace_contextual_key_sequence` already revalidate routing generation and store no callbacks.

## Decisions

### 1. Declare families where they live

**Choice:** Each Core 10 family gets a checklist declaration in `ratcore::headless_components` that references its owner module (`command_palette`, `docking`, `notification_activity_center`, `viewport`, `validated_values`, or the existing headless family). Modules do not move.

**Rationale:** Moving mature modules buys nothing and would churn every consumer; the checklist is the contract, not the file location.

### 2. Tabs is the template, not a special case

**Choice:** Each family gets the same kit tabs has: canonical keyboard, pointer, and invalid-input script; a checked adapter receipt; byte-identical reproduction by each stack's adapter; fixtures; and mounted receipts (Subwayrat PTY, Meteorite exact-Chromium, Iced offscreen) where those runtimes exist. The word "pilot" is removed from tabs.

**Rationale:** Byte-identical receipts are the only existing proof that adapters do not recompute shared meaning.

### 3. Adapters stay thin and family-specific

**Choice:** Each adapter owns one shared state value, maps normalized input to the family message, applies the shared reducer, and translates the shared projection. Caller-owned commits and generations stay as the family defines them. No shared adapter trait.

**Rationale:** Same decision as the Iced promotion and `rats-component-ir`; keeps each stack idiomatic.

### 4. Virtualization evidence is renderer-owned

**Choice:** Iced gets materialization through `ratcore::viewport` with Iced-measured row heights and an Iced scroll receipt for an `iced-showcase` table fixture. Exact-window parity across unlike coordinate families is not claimed.

**Rationale:** Follows the parity matrix's own next action for this cell.

### 5. One binding authority, migrated by surface

**Choice:** Default bindings move from descriptors into catalog layers. Then each surface (`rat-starter`, `rat-showcase`, `met-showcase`, `iced-showcase`) switches dispatch to `reduce_key_sequence` + `dispatch_resolved_binding`; widget-local `rat-keymap::Map` modes become catalog layers or are deleted. Only when no caller remains are `ActionShortcut`, `with_shortcut`, the one-shortcut editor API, and `binding_catalog_from_registry_defaults` removed.

**Rationale:** Per-surface cutover keeps each step testable and revertible; removal last guarantees no orphaned caller.

### 6. Displays are projections

**Choice:** Menu accelerators, palette rows, and shortcut help come only from `where_is_action`/`describe_key_sequence`/`project_binding_command_views`. Preformatted `Option<String>` shortcut fields are removed.

**Rationale:** A display string computed separately can disagree with resolver precedence, which the compatibility inventory already lists as a risk.

### 7. Leader is a layer entry, not a resolver

**Choice:** Pressing the leader stroke activates a generation-bound transient layer in the catalog; the leader menu renders and reduces its menu as today and emits `ActionId` invocations routed through contextual dispatch.

**Rationale:** Keeps one resolver while preserving the accepted leader-menu interaction model.

## Authority Boundaries

- Ratcore owns family state, reducers, projections, semantics, diagnostics, and the binding catalog. Renderers own physical input normalization, measurement, layout, and paint. Applications own action handlers, effects, and persistence of user bindings.
- No adapter stores a callback in shared state; routing generation is revalidated before every shell message.

## Non-Claims

- `complete` parity only where a current evidence path exists; any family or stack without it stays `partial` or `missing` with a reason and next action.
- No native accessibility or screen-reader claim.
- No exact-window virtualization parity across renderers.

## Failure and Rollback

- A family whose third adapter cannot reproduce the receipt stays `partial` for that stack and the change records the gap; the other stacks still land.
- Each surface's input cutover is one commit; if a surface regresses, that commit reverts and the legacy authority it used is not removed.
- Legacy API removal is the final commit and is reverted alone if a missed caller appears.
