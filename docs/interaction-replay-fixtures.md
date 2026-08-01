# Interaction replay fixture adoption

Interaction replay fixtures use renderer-neutral logical events and model-state assertions before any renderer snapshot evidence. Widget adapters stay pure: terminal and browser shells translate physical input into logical replay events and do not own reducer logic.

## Adoption matrix

| Widget family | Fixture IDs | Pure model adapter | Assertion coverage | Renderer snapshot status | Evidence hashes | Unsupported reasons | Next adoption action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Tree navigation | `tree.navigation.baseline` | `TreeReplayTarget` | selected node `src/lib.rs`, expanded set `src`, visible rows `src,src/lib.rs,README.md` | model-state snapshot only; no renderer artifact checked in | state BLAKE3 `5fb8dd632fe14377ee6da2377edff2d8a40f7a2d455c33753fe65ce872bc790d` | renderer snapshot artifact pending | add TUI and web renderer snapshots after artifact generation is deterministic |
| Command palette | `command-palette.selection.baseline` | `CommandPaletteReplayTarget` over shared `CommandPaletteModel`/`reduce_command_palette` | query `open`, active action `action.open`, selected action `action.open`; disabled keyboard activation preserves state with `DisabledAction` | model-state snapshot only; no renderer artifact checked in | state BLAKE3 `7ad050cc3224d537b6628fcddea3b5c622d4d53e479cea1868a2679cd2cbe61a` (unchanged by production/replay convergence) | renderer snapshot artifact pending | add renderer snapshots; keep replay and Dioxus adapters on the production reducer |
| Workspace shell | `workspace-shell.positive`, `workspace-shell.negative`; contextual multi-surface route steps | `WorkspaceShellReplayTarget`; production `replay_action_routes` and `replay_workspace_contextual_actions` | split background pane, preserve editor focus, update task status, focus task pane; contextual close/find/select-all/refresh/palette/dismiss targets and runtime messages; stale live/route IDs, disabled/blocked/unsupported/unhandled actions, unsupported wait predicate, and impossible geometry diagnostics | checked `subwayrat-tui` text and `meteorite-dom` HTML artifacts under `docs/generated/replay-snapshots/`; contextual route receipts are semantic artifacts rather than visual snapshots | positive state/snapshot BLAKE3 `178e777affc1f4fb6cf1800f778ff983fe8c627978572a2518218ff33d32d17f`; negative state/snapshot BLAKE3 `0f42e9c2dc0c7ebd7739bd20886552b12555634b72c3b6c55a6ffdd0d512c4c5`; contextual receipts retain explicit generation/route provenance; renderer artifact hashes listed below | none for the bounded workspace pilot; compatibility action callbacks outside it are not contextual parity evidence | keep checked artifact hashes fresh when fixtures change; mount route-aware projections in additional app surfaces before expanding the claim |
| Leader-key | `leader-key.workspace-action.baseline`, `leader-key.invalid.baseline` | `LeaderReplayTarget` | submenu `Workspace`, selected action `workspace.save`, closed menu state; disabled action, stale focus, and unsupported key diagnostics | model-state snapshot only; no renderer artifact checked in | positive state BLAKE3 `ade5ac90c3ac299c2adacc3fdda38fd355bee2c37704da926404fd5a93efab33`; negative state BLAKE3 `9f4c7a44cefdae4e8fcf9ba7f10a23d0dd0dcb83d1815b4279b1bdb0c325472f` | renderer snapshot artifact pending | add renderer-owned menu snapshots after artifact generation is deterministic |
| Full mouse support | `full-mouse.positive`, `full-mouse.negative` | `PointerMouseReplayTarget` | click, double-click, context/nonprimary, hover, wheel, drag start/update/release/cancel, shift selection, chrome, docking, table/tree, command palette, overlay, workspace-shell, disabled, stale capture, missing drag start, unsupported backend, out-of-bounds, impossible geometry | checked `subwayrat-tui` text and `meteorite-dom` HTML route-summary artifacts under `docs/generated/replay-snapshots/` | positive state/route BLAKE3 `d8c4a7a4cd5a61ef94ec11ad45d234f738e53ca94d36003bb1c934c3071a965d`; negative state/route BLAKE3 `18e427eb6485e0b2fc5c5c6f4e30d47db539abda6f0175e2a5c6e61f4343b934`; renderer artifact hashes listed below | Ratzilla/browser wheel smoke is recorded as partial when backend synthesis is unavailable | keep matrix and artifacts fresh when adapter or route taxonomy changes |
| Accessibility semantics | `accessibility.menu-dialog`, `accessibility.tree` | `SemanticTree`, generation-checked updates, and `route_semantic_action` | non-focusable descriptions, relationships, values, collection position, selected/expanded/disabled states, accepted action, stale/disabled/malformed actions, atomic update rollback, evidence classification | semantic snapshot and adapter summaries only; no visual or screen-reader runtime artifact | menu/dialog BLAKE3 `e169ff2fa51404a32e488b3a1f57c40c450f7d51e449800124d71d0d41aceff8`; tree BLAKE3 `8f910f79fffcf4203503c776078dbf4e3194059a329a31db27eb6cf94227f779` | terminal output is not a native accessibility tree; browser/native runtime evidence is untested | add platform runtime evidence only through renderer-owned harnesses; keep semantic hashes distinct from visual evidence |
| Chrome menu | pending | pending | pending | none | none | pure adapter and renderer artifact contract pending | add enabled/disabled menu item replay once menu state is renderer-neutral |
| Spreadsheet | pending | pending | pending | none | none | pure cell-edit model adapter pending | add valid cell edit plus invalid coordinate fixture |
| Nodegraph | pending | pending | pending | none | none | pure graph mutation adapter pending | add valid edge creation plus missing-node failure fixture |

## Adopted replay pack

The first committed adoption pack covers tree navigation and command palette selection. Positive scripts live in the committed `tree_navigation_replay_script` and `command_palette_replay_script` helpers. Leader-key coverage adds committed `leader_key_positive_replay_script` and `leader_key_negative_replay_script` helpers for submenu navigation, action activation, disabled actions, stale focus, and unsupported keys. Negative coverage exercises stale focus, out-of-bounds movement, unknown commands, disabled actions, malformed text input, unsupported events, and assertion or snapshot mismatches.

Replay manifests may include optional renderer artifact hashes, but every behavioral claim should have a final state assertion. Snapshot bytes are identified with BLAKE3 hashes. Deterministic wait predicates evaluate supplied state, snapshot bytes, focus targets, and diagnostic events; they do not sleep, poll terminals, scrape process output, or depend on wall-clock time.

Contextual workspace replay delegates every normalized key/menu/palette/toolbar/pointer/semantic step to the production contextual invocation function, then maps accepted routes to typed workspace messages. It cannot store callbacks or choose a target independently, and stale generations yield no message. Full provenance and source inventory are in `docs/contextual-action-routing.md`.

Command-palette filtering, movement, active repair, disabled activation, selection, and cancellation now delegate to the production Ratcore reducer used by Meteorite. Both current adapters select wrapping navigation and shared fuzzy matching over labels and typed action IDs. The migration intentionally replaces replay's former substring/clamped-index behavior; the accepted baseline state and hash remain unchanged. Full policy and binding evidence is recorded in `docs/dioxus-command-model-binding.md`.

## Workspace shell renderer artifacts

| Fixture | Renderer | Artifact | Artifact BLAKE3 |
| --- | --- | --- | --- |
| `workspace-shell.positive` | `subwayrat-tui` | `docs/generated/replay-snapshots/workspace-shell-positive.subwayrat.txt` | `5d3b60dc1629effe2b98155bd194414a75520198c40c12c4df1ba2ce2856ded7` |
| `workspace-shell.positive` | `meteorite-dom` | `docs/generated/replay-snapshots/workspace-shell-positive.meteorite.html` | `614b0a69ed0d289723fd69ec2c59e97ebac58eb6b0954946904e8251c3699175` |
| `workspace-shell.negative` | `subwayrat-tui` | `docs/generated/replay-snapshots/workspace-shell-negative.subwayrat.txt` | `a8c4cf1f2d8a41bbd0d0090adb80e40954fa621a3f88f2d894cdda4d9af53d42` |
| `workspace-shell.negative` | `meteorite-dom` | `docs/generated/replay-snapshots/workspace-shell-negative.meteorite.html` | `e5556db15b6f7429a6a4021ac152e9078795b486d8bd3f96a3e3b15e41e2d5ea` |

`ratcore::interaction_replay::workspace_shell_renderer_snapshots()` generates these bytes from replay evidence rows, and `validate_workspace_shell_renderer_snapshots()` rejects missing fixture evidence, duplicate artifact identities, unsupported renderers/generators, empty artifacts, and stale hashes.

## Full mouse route artifacts

| Fixture | Renderer | Artifact | Artifact BLAKE3 |
| --- | --- | --- | --- |
| `full-mouse.positive` | `subwayrat-tui` | `docs/generated/replay-snapshots/full-mouse-positive.subwayrat.txt` | `e6ab052476ba152af82ecc3f11ef9109073c928b1e01bf9708b3a7e2d2dce080` |
| `full-mouse.positive` | `meteorite-dom` | `docs/generated/replay-snapshots/full-mouse-positive.meteorite.html` | `5e1e7b22e65d9682a605cc0e3074e550e35fa6fea7033c54de74f73cbe417a51` |
| `full-mouse.negative` | `subwayrat-tui` | `docs/generated/replay-snapshots/full-mouse-negative.subwayrat.txt` | `7a92a9ffbcc90c3bf781fb611b88b3c774879d4e068953b6a159af45b5fe985e` |
| `full-mouse.negative` | `meteorite-dom` | `docs/generated/replay-snapshots/full-mouse-negative.meteorite.html` | `634ab846428de7b7515088efb26b841d99de0548b9d07133a290db8c856aab22` |

`ratcore::interaction_replay::pointer_mouse_renderer_artifacts()` generates these route-summary bytes from replay evidence rows. The positive artifact records accepted route outcomes; the negative artifact records `DisabledAction`, `MissingDragStart`, `StaleCapture`, `UnsupportedEvent`, `OutOfBoundsMouse`, and `ImpossibleGeometry` while preserving the empty accepted route state.

## Validation evidence

- Baseline and post-change focused check: `./tools/check-workspace.sh ratcore` — passed after the workspace shell core, wait predicates, and replay fixtures were added.
- Unsupported or malformed replay scripts fail with deterministic `ReplayIssueCode` diagnostics and leave previously accepted state snapshots unchanged.
- Workspace shell failed waits and invalid commands preserve the last accepted state and emit stable diagnostics: `DisabledAction`, `UnsupportedWaitPredicate`, `OutOfBoundsMouse`, and `ImpossibleGeometry` in the negative fixture.
- Leader-key positive replay proves submenu-to-action activation with state hash `ade5ac90c3ac299c2adacc3fdda38fd355bee2c37704da926404fd5a93efab33`; negative replay preserves the root menu and reports `DisabledAction`, `StaleFocus`, and `UnsupportedEvent` with state hash `9f4c7a44cefdae4e8fcf9ba7f10a23d0dd0dcb83d1815b4279b1bdb0c325472f`.
- Full mouse positive replay proves shared click, double-click, context, hover, wheel, drag/capture/release/cancel, and shift-selection route summaries across chrome, docking, table/tree, command palette, overlay, spreadsheet, and workspace-shell surfaces. Full mouse negative replay preserves the empty accepted state for disabled regions, stale captures, missing drag starts, unsupported backend events, out-of-bounds coordinates, and impossible geometry.
