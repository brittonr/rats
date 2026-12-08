# Headless component contracts

Ratcore now provides an executable checklist for deciding which behavior belongs in shared headless code and the tabs family contract that exercises it. The contract is deliberately a checklist and a set of family-specific types, not a universal widget, component, view, or reducer trait.

## Boundary

Ratcore may own validated behavior when it is deterministic, renderer-neutral, and useful to more than one frontend. It may own:

- stable domain identities and validated accepted state;
- semantic interaction messages and typed caller intents;
- deterministic transitions and catalog repair policy;
- immutable named-part, slot, capability, and accessibility projections;
- structured diagnostics and non-visual evidence.

Ratcore does not own markup, RSX, terminal buffers, styles, geometry, hit testing, physical key events, browser or terminal focus APIs, renderer lifecycle, callbacks, executors, clocks, randomness, filesystem/process/network access, or caller panel content. Meteorite and Subwayrat normalize physical input before invoking the shared reducer and translate projections inside their own lifecycles.

A shared family must declare and validate all of the following before adoption:

1. invariant and accepted-state model;
2. ownership split between shared state, adapter state, and caller state/content;
3. semantic messages, transition events, and caller intents;
4. immutable projections, named parts, and caller-owned slots;
5. accessibility roles, states, relations, actions, collection metadata, and focus semantics;
6. explicitly supported and unsupported capabilities;
7. structured public diagnostics for invalid or rejected input;
8. normal, edge, invalid, and cross-adapter evidence.

Declarations fail closed for missing ownership, hidden diagnostics, adapter recomputation of accepted behavior, framework leakage, undeclared capabilities, and missing evidence. This keeps the checklist useful without forcing unrelated component families through one mandatory abstraction.

## Scrubber contract

`ratcore::scrubber::Scrubber` owns only the drag state machine. It stores no committed value and applies no target: `ScrubberInput::Preview` opens or continues a drag and returns a preview intent, `ScrubberInput::Release` closes the drag and returns exactly one typed commit intent when a drag was open, and `ScrubberInput::Cancel` closes the drag and returns none. Non-finite previews are ignored and non-finite releases commit nothing. The caller keeps the committed fraction and applies a commit intent to every target it declares.

`iced-widgets::scrubber` is the thin adapter. It normalizes Iced pointer press, move, release, cursor-leave, and window-unfocused events into `IcedScrubberEvent`, draws the caller-owned fraction plus the shared preview, and publishes typed events. It defines no reducer, stores no target, and decides no commit. Folio's page scrubber forwards one release commit to the page and, when text/audio sync is on, the linked narration position; its chapter-time scrubber forwards one release commit to the audio service. Both cancel without committing.

## Caller-authored reading themes

`ratcore::theme_tokens::validate_authored_contrast` validates a caller-owned role set, such as `page`, `ink`, `text`, `muted`, and `accent`, at a caller-declared contrast level. The caller chooses the roles and the floor; Ratcore parses only explicit `#rrggbb` tokens, applies the same unrounded sRGB model used for generated presets, and reports missing, malformed, or duplicate roles. A failing pair's diagnostic names the theme, the level, the foreground/background roles, and the measured and required ratios. `iced-widgets::reading_theme` parses the same tokens into Iced colors by role and chooses no color or level of its own. Folio declares its four reading themes and their level floors; the shared validator supplies the evidence.

## Posture layout contract

`ratcore::posture_layout::project` consumes validated `PostureFacts` (window size, an optional fold band with its orientation, the reported posture, and whether a spread is wanted) and a `PosturePolicy`, and returns a `PostureLayout` of page and facing-page panes, a hinge band, the page-content region, and an optional tabletop controls region. The projection is pure and reads no platform API. Pages never intersect the hinge, a fold outside the window is rejected, and an invalid window, fold, or policy returns a stable diagnostic code instead of a clamped layout.

`iced-widgets::posture::project_iced_posture` maps the validated panes to Iced rectangles and computes no page, hinge, or tabletop geometry of its own. Folio reports the Android hinge and posture in `android.rs` and uses the projection for its single, spread, and tabletop layouts; changing posture leaves the saved reading position unchanged.

## Back-stack contract

Open surfaces are already ordered bottom-first as `ModalFrame` entries in `ratcore::focus::FocusGraph`. `ratcore::back_stack::next_back` reads that order and returns exactly one typed `BackIntent`: `CloseSurface { scope }` for the current top frame, or `CloseRoot` when no modal frame remains. It stores no frames and keeps no parallel stack.

`ratcore::back_stack::committed` checks a caller-committed intent against the current top frame and returns the remaining frames. A stale or mismatched intent fails with a stable diagnostic rather than closing a different surface. Folio commits three Backs as Display, Contents, then the reader, and the saved locator stays byte-identical across the sequence.

## Generation-guarded task slots

`ratcore::task_slots::WorkRegistry` owns bounded asynchronous work identities for an application shell. `WorkId` values are validated and bounded to `MAX_ACTIVE_WORK` active identities; `start` issues a `WorkTicket` carrying a monotonic `TaskGeneration`. Reissuing an active identity supersedes its generation and reports the replaced class. A `complete`, `fail`, `cancel`, or `source_closed` carrying a superseded ticket is a typed stale outcome: it never completes the current work and never removes the current owner.

`GenerationSlot` is the single-key form for a catalog refresh or a seek. Issuing a new generation supersedes the previous one, `complete` accepts only the current generation, and a late completion is reported `SlotCompletion::Stale` with the current generation when one remains. Executors, threads, scheduling, persistence, and effects stay in the shell. `rat-showcase` application operations and Folio catalog and narration requests use the shared contract; `rats-sim` exercises a late superseded completion.

## Downstream authority

Ratcore and `iced-widgets` are upstream of Folio, not the reverse. They may not import `folio_engine` or `folio_reader`, name their types, or take a Folio package dependency. `cargo xtask check downstream-authority` scans the Ratcore and `iced-widgets` source and manifests for those names; a probe that adds `use folio_reader::FolioReader` fails naming the file and the downstream type. The reading applications depend on the shared crates; shared crates never acquire the application.

## Tabs family contract

`ratcore::headless_components` contains the tabs contract. `TabsState` owns a validated catalog, selected identity, focused identity, orientation, and activation policy. Selection remains caller-controlled: automatic focus movement or pointer activation emits a typed `SelectionProposed` intent, and accepted selection changes only after `CommitSelection`. Focus is therefore never inferred from selection.

The contract has stable `TabId`, `TabPanelId`, and `TabSlotId` values. Catalogs reject empty, duplicate, missing, empty-label, disabled-selected, hidden-selected, and no-eligible-focus states. Traversal wraps, supports first/last movement, and skips disabled and hidden triggers. The navigation scan borrows eligible triggers in one pass and materializes only the destination ID before the focus transition instead of cloning every eligible ID on each keypress. An identical catalog snapshot is ignored without changing generation or emitting events; a changed catalog preserves valid selected/focused identities and otherwise repairs them deterministically to the first eligible trigger while emitting explicit repair events.

The immutable projection exposes:

- tab list, trigger, panel, indicator, and caller-content-slot named parts;
- horizontal/vertical orientation and manual/automatic activation;
- selected and focused states independently;
- disabled and hidden truth, with unavailable actions removed;
- one-based position and set size for visible triggers;
- tablist, tab, and tabpanel semantics plus tab-to-panel `Controls` relations;
- stable semantic IDs and a canonical semantic snapshot identity.

“narrow” is a non-visual fixture classification only. Ratcore does not calculate responsive geometry. The renderer decides layout while consuming the same named parts and accepted state.

## Thin adapters

Meteorite's `MeteoriteTabsAdapter` and Subwayrat's `SubwayTabsAdapter` keep framework events and lifecycle out of Ratcore. Each adapter:

- maps its physical key vocabulary to `TabsMessage` according to orientation;
- forwards stable pointer identities after renderer hit testing;
- exposes the shared `TabsProjection` rather than recomputing selection or traversal;
- returns typed transition events/intents so the caller can accept controlled selection;
- leaves panel content in Dioxus `Element` values or terminal/application-owned rendering.

The existing Meteorite `SimpleTabs` wrapper derives its trigger list and active content slot from the shared projection. Existing renderer primitives remain available for compatibility; the capability inventory marks their migration status rather than pretending that every existing widget already uses the shared contract.

## Capability inventory

The reviewed inventory is executable in `ratcore/src/headless/inventory.rs`.

| Stack | Component family | Shared status | Notes |
| --- | --- | --- | --- |
| Ratcore | tabs | shared | Full shared contract, reducer, projection, semantics, diagnostics, fixtures |
| Meteorite | tabs | adapter | Physical browser/Dioxus translation and caller-owned `Element` content |
| Subwayrat | tabs | adapter | Physical terminal translation and caller/application-owned panel rendering |
| Iced | tabs, date picker, time input, tree, listbox, menu, dialog, command palette | adapter (candidate) | Native Iced translation through `iced-widgets`; six families have bounded offscreen mounted receipts through `HeadlessSurface`, focus is partial until a mounted native-window receipt exists, and semantics is direct only for the four families whose shared projection carries a semantic snapshot for the Iced projection to map |
| Ratcore | scrubber | shared | Drag/preview/commit/cancel state machine and typed commit intent; no committed value or target routing |
| Iced | scrubber | adapter (candidate) | Pointer normalization and track rendering through `iced-widgets`; the caller applies the single release commit to its declared targets |
| Meteorite | accordion | candidate | Selection-like behavior; not adopted without family-specific evidence |
| Subwayrat | selectable lists/tree | candidate | Roving selection/focus overlap; no forced universal trait |
| Meteorite/Subwayrat | input/completion | excluded for this change | Depends on editor/session contracts and is reviewed by later Cairns |
| Both | modal/popover/menu | renderer-owned or candidate | The production Meteorite dialog, context menu, palette, and tree have exact Chromium mounted receipts for their delivered roles and input; geometry, focus trapping, portals, ranking, and lifecycle remain adapter concerns |

Ratcore's tabs row conforms for shared focus state and projection. The Meteorite and Subwayrat rows now also conform for their exact admitted mounted targets: pinned Chromium DOM focus and a Linux PTY Crossterm/Ratatui focused frame. The original byte-identical adapter receipt remains semantic evidence only; the separate bounded mounted receipts close only those exact focus cells. The Meteorite Dialog/Sheet, Menu/ContextMenu/Popover, CommandPalette, and Tree Chromium cells are complete behind their own mounted receipts; they prove delivered roles, refusal, and cleanup on the production surfaces, not shared reducer adoption. The Subwayrat Dialog/Sheet, Menu/ContextMenu/Popover, Listbox/Select/Combobox, CommandPalette, Tree, Notifications/ActivityCenter, and Docking/SplitPane PTY cells are complete behind their own bounded receipts from the production terminal adapters. Those receipts prove delivered keys, accepted frames, one refusal path, and cleanup in one real Linux PTY; they do not prove hardware input, screen-reader or terminal-native accessibility, geometry parity, or shared-reducer adoption outside the adapters that already delegate to Ratcore.

The Date/Time/Validated Inputs PTY cell is complete behind its bounded receipt from the production calendar, time input, and validated percentage scalar. It proves accepted date and time transitions plus a refused out-of-range percent value with calendar and time state preserved; it does not claim minimum/maximum date policy or a validated text-input widget.

Claims that a family is shared must name all required evidence roles. Unsupported claims, unknown families, duplicate rows, and adapter rows without evidence fail validation.

The Iced rows are `candidate`, not `conforming`. Keyboard, pointer, dynamic replacement, and fixtures are direct for each family because the adapter tests drive them through a real Iced interface loop. Two cells can be partial. The Dialog/Sheet, Menu/ContextMenu/Popover, Listbox/Select/Combobox, CommandPalette, Tree, and Date/Time/Validated Inputs families have bounded offscreen `tiny-skia` mounted receipts that prove the production views painted and accepted or refused delivered input; those receipts are not native-window or screen-reader evidence. Focus is partial for every family: roving focus is shared state drawn as a focus ring, but no mounted native-window receipt proves keyboard focus reaching it, unlike the exact Chromium and PTY receipts behind the Subwayrat and Meteorite rows. Semantics is direct for tabs, date picker, tree, and listbox, whose shared projections carry a `SemanticSnapshot` that `iced-widgets::semantics::project_iced_semantics` maps by stable identity, and partial for time input, menu, and dialog, whose shared projections have named parts but no snapshot for the Iced projection to map. The Iced projection is shared data, not native accessibility, and the pinned Iced release has no accessibility API. A row cannot be promoted to `conforming` while either cell is partial, and the inventory tests reject the promotion.

## Promotion decision

The tabs contract is retained as bounded shared behavior. It removes duplicated navigation, identity repair, caller-controlled selection, diagnostic, and semantic decisions from the two new adapters while preserving Dioxus composition and Ratatui styling/content ownership. It improves semantic parity by making both adapters consume the same named parts and emit byte-identical transition/semantic receipts.

It does **not** authorize a universal component framework or a wholesale rewrite of existing primitives. Existing renderer-native tabs remain available where they provide stronger lifecycle or focus behavior. Mounted input and focus are direct only for the exact pinned Chromium tabs, dialog, menu, command palette, and tree paths and the exact Linux PTY tabs, dialog, menu, listbox, command palette, tree, notifications/activity, and docking/split-pane paths, and no visual, hardware-input, screen-reader, terminal-native-accessibility, or cross-platform parity is claimed. Listbox/select authority reconciliation is the most plausible follow-up, but it requires a focused Cairn; overlays, menus, editors/completion, trees/tables, and date pickers keep their current explicit candidate, renderer-owned, divergent, or blocked classifications.

## Source audit and independent expression

The design was informed by, but does not copy or depend on, these pinned sources:

- Radix UI Primitives tabs at commit `f7ecd5ab16f5e1e820eb5786a1419a98a2d594ae` (MIT): controlled values, orientation, activation mode, stable trigger/content association, and disabled triggers.
- React Spectrum / React Aria / React Stately tabs at commit `d038f46152341b0afb15b191f34a4b60a074d7a8` (Apache-2.0): collection identity, disabled-key handling, selected-key ownership, and focus traversal.
- WAI-ARIA Authoring Practices tabs pattern at commit `7e4034b262bc0d25332e330d8a582aaf34113829` (W3C Software and Document License): tablist/tab/tabpanel roles, selected state, controls association, orientation, arrow/Home/End behavior, and manual versus automatic activation.

Ratcore uses independently named Rust domain types and repository-native semantic snapshots. It contains no React hooks, DOM props, Dioxus elements, Ratatui buffers, external state machines, or source dependency on those projects. No source region was copied, so no third-party source notice is added to generated artifacts; this pinned attribution and the upstream license names remain the documentation obligation.

## Checked evidence

- `docs/core-ten-conformance.md` describes the canonical Core 10 family
  receipts, the thin-adapter source rail, and the mounted coverage rail:
  fourteen exact cells are complete and the other sixteen cells are published
  partial with next actions.
- `docs/generated/headless/tabs-fixtures.txt` covers normal, disabled, hidden, empty, replacement, narrow, manual, automatic, and invalid scenarios. It explicitly labels itself semantic behavior evidence, not visual evidence.
- `docs/generated/headless/tabs-adapter-receipt.txt` is the byte-identical semantic receipt produced by the Meteorite and Subwayrat adapter examples.
- `docs/generated/accessibility/browser-runtime-receipt.json` contains the exact pinned-Chromium mounted tabs DOM-focus receipt and the mounted Dialog, Menu, CommandPalette, and Tree role/refusal/cleanup receipts.
- `docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt` contains the exact Linux PTY Crossterm/Ratatui runtime receipt. See `docs/mounted-tabs-conformance.md` for source adoption, scenario, privacy, lifecycle, and non-claim details.
- `docs/generated/headless/mounted-dialog-subwayrat-pty-receipt.txt`,
  `mounted-menu-subwayrat-pty-receipt.txt`,
  `mounted-listbox-subwayrat-pty-receipt.txt`, and
  `mounted-command-palette-subwayrat-pty-receipt.txt` contain the exact Linux
  PTY receipts for those four production terminal adapters.
  `mounted-tree-subwayrat-pty-receipt.txt`,
  `mounted-notifications-activity-subwayrat-pty-receipt.txt`, and
  `mounted-docking-split-pane-subwayrat-pty-receipt.txt` do the same for the
  tree, notification stack, and split pane.
  `mounted-date-time-validated-subwayrat-pty-receipt.txt` covers the calendar,
  time input, and validated percentage scalar. Each receipt is bounded to
  ordered pass facts, one refusal path, cleanup, and canonical hashes.

Regenerate and compare evidence with:

```sh
./subwayrat/.cargo-check.sh run -q -p ratcore --example headless_component_evidence \
  > docs/generated/headless/tabs-fixtures.txt
nix develop ./meteorite -c cargo run -q -p met-widgets --example meteorite_headless_tabs_receipt \
  > /tmp/meteorite-tabs.txt
nix develop ./ratcore -c cargo run -q -p rat-widgets --example subwayrat_headless_tabs_receipt \
  > /tmp/subwayrat-tabs.txt
diff -u /tmp/meteorite-tabs.txt /tmp/subwayrat-tabs.txt
```

The original adapter evidence proves shared semantic transitions, accepted identities, diagnostics, and semantic snapshot identity. The separate mounted receipts additionally prove browser-automation DOM focus and input on pinned Chromium for tabs, dialog, menu, command palette, and tree, and concrete Crossterm/Ratatui delivery in one exact Linux PTY. They do not claim equal markup, terminal cells, styles, geometry, hardware input, screen-reader behavior, accessibility integration on every platform, or pixel parity.
