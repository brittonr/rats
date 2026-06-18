# Interaction replay fixture adoption

Interaction replay fixtures use renderer-neutral logical events and model-state assertions before any renderer snapshot evidence. Widget adapters stay pure: terminal and browser shells translate physical input into logical replay events and do not own reducer logic.

## Adoption matrix

| Widget family | Fixture IDs | Pure model adapter | Assertion coverage | Renderer snapshot status | Evidence hashes | Unsupported reasons | Next adoption action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Tree navigation | `tree.navigation.baseline` | `TreeReplayTarget` | selected node `src/lib.rs`, expanded set `src`, visible rows `src,src/lib.rs,README.md` | model-state snapshot only; no renderer artifact checked in | state BLAKE3 `5fb8dd632fe14377ee6da2377edff2d8a40f7a2d455c33753fe65ce872bc790d` | renderer snapshot artifact pending | add TUI and web renderer snapshots after artifact generation is deterministic |
| Command palette | `command-palette.selection.baseline` | `CommandPaletteReplayTarget` | query `open`, active action `action.open`, selected action `action.open` | model-state snapshot only; no renderer artifact checked in | state BLAKE3 `7ad050cc3224d537b6628fcddea3b5c622d4d53e479cea1868a2679cd2cbe61a` | renderer snapshot artifact pending | add renderer snapshots and additional disabled-action fixture artifacts |
| Leader-key | pending | pending | pending | none | none | pure adapter and negative replay scripts pending | expose a pure menu-state adapter, then add open/submenu/activate plus disabled-action scripts |
| Chrome menu | pending | pending | pending | none | none | pure adapter and renderer artifact contract pending | add enabled/disabled menu item replay once menu state is renderer-neutral |
| Spreadsheet | pending | pending | pending | none | none | pure cell-edit model adapter pending | add valid cell edit plus invalid coordinate fixture |
| Nodegraph | pending | pending | pending | none | none | pure graph mutation adapter pending | add valid edge creation plus missing-node failure fixture |

## Adopted replay pack

The first committed adoption pack covers tree navigation and command palette selection. Positive scripts live in the committed `tree_navigation_replay_script` and `command_palette_replay_script` helpers. Negative coverage exercises stale focus, out-of-bounds movement, unknown commands, disabled actions, malformed text input, unsupported events, and assertion or snapshot mismatches.

Replay manifests may include optional renderer artifact hashes, but every behavioral claim should have a final state assertion. Snapshot bytes are identified with BLAKE3 hashes.

## Validation evidence

- Baseline and post-change focused check: `./tools/check-workspace.sh ratcore` — passed with 140 unit tests and 6 doc tests.
- Unsupported or malformed replay scripts fail with deterministic `ReplayIssueCode` diagnostics and leave previously accepted state snapshots unchanged.
