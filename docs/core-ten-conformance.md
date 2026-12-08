# Core 10 conformance and mounted coverage

This profile owns the canonical Core 10 family scripts, their checked adapter
receipts, the thin-adapter source rail, and the mounted coverage rail. It does
not create a universal component runtime and does not claim visual, hardware,
accessibility, or cross-platform parity.

## Canonical scripts and receipts

`ratcore/src/headless/conformance.rs` declares one script per maintained
family. Each script drives the shared reducer or projection with a
keyboard-class step, a pointer-class step, and an invalid-class step that must
return a shared diagnostic without mutating accepted state.

The Subwayrat, Meteorite, and Iced adapters run the same scripts and must
reproduce the receipt byte for byte. Checked artifacts:

- `docs/generated/headless/core-ten-adapter-receipts.txt` is the complete
  three-stack receipt.
- `docs/generated/headless/families/` contains the same bytes split by family
  identity, one file per family.

Receipts contain only stable family/state/event/diagnostic identities and the
shared semantic hash. They exclude renderer markup, terminal bytes, paths,
timestamps, process output, and screenshots.

## Thin-adapter rail

`ratcore/src/headless/adapter_rail.rs` lists the reviewed adapter source path
and the exact shared calls each adapter must contain. It also names local
definitions that would recompute shared behavior, such as a listbox
`next_selection` helper or a tree `compute_visible_rows` traversal.

`ratcore/examples/headless_adapter_rail.rs` and
`ratcore/tests/headless_adapter_rail.rs` read the reviewed sources and fail
closed on a missing delegation, a recomputed behavior, or a universal component
runtime trait. The rail is a source-text check; filesystem acquisition stays in
the example and integration test.

## Mounted coverage rail

`ratcore/src/headless/mounted_family.rs` fixes the three maintained mounted
targets per family and publishes all thirty cells:

| Target | Exact path |
| --- | --- |
| `subwayrat.linux-pty` | Linux PTY through Crossterm and Ratatui |
| `meteorite.chromium-linux` | pinned exact-Chromium package |
| `iced.tiny-skia-offscreen` | Iced offscreen tiny-skia surface |

A cell is `complete` only when its cited receipt identity is backed by a checked
mounted artifact. `known_mounted_family_receipt_artifacts` owns that mapping and
`validate_mounted_receipt_artifact` rejects an empty artifact or a missing
marker before the rail publishes it.

The checked coverage is `docs/generated/headless/mounted-family-cells.tsv`:

- `headless.tabs.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-tabs.subwayrat-pty.v1` in
  `docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt`.
- `headless.tabs.v1` / `meteorite.chromium-linux` is complete behind
  `mounted-tabs.meteorite-chromium.v1` in
  `docs/generated/accessibility/browser-runtime-receipt.json`.
- `headless.dialog.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-dialog.subwayrat-pty.v1`, the
  `dialog.confirm-focus-activation-refusal.v1` facts produced by the
  production `rat-chrome` `DialogModel` through Crossterm and Ratatui.
- `headless.menu.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-menu.subwayrat-pty.v1`, the
  `menu.context-disabled-submenu-activation.v1` facts produced by the
  production `rat-chrome` context menu.
- `headless.listbox.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-listbox.subwayrat-pty.v1`, the
  `listbox.keyboard-selection-hidden-refusal.v1` facts produced by the
  production `rat-widgets` `SelectList` adapter.
- `headless.command-palette.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-command-palette.subwayrat-pty.v1`, the
  `command-palette.filter-disabled-activation.v1` facts produced by the
  production `rat-widgets` terminal command palette adapter.
- `headless.tree.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-tree.subwayrat-pty.v1`, the `tree.expand-select-leaf-refusal.v1`
  facts produced by the production `rat-tree` state and renderer.
- `headless.notifications-activity.v1` / `subwayrat.linux-pty` is complete
  behind `mounted-notifications.subwayrat-pty.v1`, the
  `notifications.dismiss-stale-refusal.v1` facts produced by the production
  notification stack and shared projector.
- `headless.docking-split-pane.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-docking.subwayrat-pty.v1`, the
  `docking.split-pane-divider-clamp.v1` facts produced by the production
  `rat-chrome` split pane.
- `headless.date-time-validated.v1` / `subwayrat.linux-pty` is complete behind
  `mounted-date-time-validated.subwayrat-pty.v1`, the
  `date-time.calendar-time-validated-refusal.v1` facts produced by the
  production `rat-datepicker` calendar and time input plus the validated
  percentage scalar.
- `headless.dialog.v1` / `meteorite.chromium-linux` is complete behind
  `mounted-dialog.meteorite-chromium.v1`, the checked
  `dialog.modal-focus-isolation.v1` facts in the same receipt.
- `headless.menu.v1` / `meteorite.chromium-linux` is complete behind
  `mounted-menu.meteorite-chromium.v1`, the `menu.context-keyboard-disabled-dismiss.v1`
  facts produced by the production `met-overlay` context menu.
- `headless.command-palette.v1` / `meteorite.chromium-linux` is complete behind
  `mounted-command-palette.meteorite-chromium.v1`, the
  `command-palette.filter-keyboard-pointer-disabled.v1` facts produced by the
  production `met-command-palette` surface.
- `headless.tree.v1` / `meteorite.chromium-linux` is complete behind
  `mounted-tree.meteorite-chromium.v1`, the
  `tree.pointer-keyboard-expand-collapse-select.v1` facts produced by the
  production `met-tree` surface.
- The remaining 16 cells are `partial` and name the exact target and family
  that still needs a mounted receipt. This includes the Iced virtualized table:
  its checked scroll receipt is measurement and materialization evidence, not
  mounted input or paint evidence.

The eight Subwayrat PTY receipts are produced by
`tools/mounted-family-pty-harness`, which drives each named production adapter
from crossterm key events inside a real Linux PTY and paints accepted frames in
the alternate screen. A run publishes a receipt only after every closed fact
passes; each receipt also proves one refusal path preserved accepted state and
records explicit cleanup with no diagnostics. The Dialog receipt proves focus
movement, activation, dismissal, and refused activation after dismissal; it does
not claim a sheet-placement variant. The Menu receipt proves refused focus on a
disabled item, disabled/separator skipping, submenu entry, activation, and
dismissal; it does not claim trigger focus restoration. The Listbox receipt
proves keyboard traversal, committed selection, refused selection while hidden,
and selection preservation after the compatibility visibility gate reopens; it
does not claim query filtering. The CommandPalette receipt proves query
filtering, refused activation of a disabled row, keyboard movement, committed
selection, and close; it does not claim pointer activation or action
authorization. The Tree receipt proves root and child expansion, traversal,
selection, and refused expansion of a leaf; it does not claim pointer input or
multi-root trees. The Notifications receipt proves two projected toasts with
live-region status nodes, one committed dismissal, and refused dismissal of the
same stale identity; it does not claim wall-clock expiry. The Docking receipt
proves divider movement in both directions, minimum-size clamping, and stable
regions; it does not claim nested campaigns or persistence. The Date/Time
receipt proves next-day movement, an accepted calendar confirmation, a
committed minute-field increment, and refused out-of-range percent validation
with calendar and time state preserved; it does not claim minimum/maximum date
constraints or a validated text-input widget.

`tools/check-mounted-family-pty-conformance.sh policy` revalidates the checked
bytes and the generated table. Its `runtime` mode rebuilds the harness, runs
each family twice, requires byte-identical receipts, compares them with the
checked artifacts, and proves a regular-file run cannot publish PTY evidence.

Each of the four new Chromium receipts is bounded to stable role, state,
callback-count, and cleanup facts and is regenerated by the checked browser
harness. The Dialog cell reuses the existing production `met-overlay` dialog
scenario: role/name/description, initial focus, forward and reverse Tab cycles,
Escape and backdrop dismissal with focus return, background key isolation,
sibling isolation, an always-enabled dismiss, and remount. The Dialog cell does
not claim a separate sheet-placement variant. The Menu cell proves context-event
opening, menu/menuitem roles, the disabled item's `aria-disabled` state, roving
focus, refused disabled activation, Escape dismissal, and pointer-event cleanup.
It does not claim trigger focus restoration or submenu traversal, which the
underlying primitive does not implement. The CommandPalette cell proves listbox
and option roles, the initial match selection, query filtering with highlight
marks, keyboard activation, a disabled row that refuses both Enter and pointer
activation, Escape dismissal, and remount reset. The Tree cell proves tree and
treeitem roles with level/posinset/setsize, pointer expansion, first-child and
sibling traversal, keyboard expand/collapse, caller-owned expansion applied from
one `on_toggle` callback, selection from `on_select`, a leaf that refuses
expansion, and remount reset. None of the four claims screen-reader behavior,
submenu support, action authorization, drag-and-drop, or visual parity.

The other four Chromium cells stay `partial` for exact reasons rather than an
unmeasured pass:

- The Virtualized Table/DataGrid family's existing `mounted_data_table` scenario
  proves rich header, group, nested-link, activation, and diagnostic behavior,
  but no mounted receipt proves windowed materialization, row recycling, or a
  virtualized scroll window, so the cell is not promoted.
- Docking/SplitPane has no browser-mounted production docking surface or checked
  harness scenario; the `met-docking` models are layout/state evidence only.
- Notifications/ActivityCenter has no browser-mounted production surface wired
  to the shared notification/activity projector.
- Date/Time/Validated Inputs has no browser-mounted date, time, or validated
  scalar input fixture.

`ratcore/examples/headless_mounted_family_receipts.rs` verifies the backing
artifacts, validates all cells, and emits the checked tab-separated artifact. A
complete cell without a backing receipt, a partial cell that cites a receipt, a
partial cell without a next action, a missing cell, or an unknown receipt fails
the rail.

## Iced virtualized table

`iced-widgets::virtualized_table` owns Iced measurement and materialization for
the 100,000-row fixture while Ratcore owns identity, offset arithmetic, and
materialization bounds. `docs/generated/headless/iced-virtualized-table-scroll-receipt.txt`
records the measured row height and viewport, the consumed collection and
measurement generations, and start/quarter/half/three-quarters/end/back
checkpoints with stable first and last row ids. It proves the scroll builds only
the measured window and preserves identities; it does not prove a mounted
surface received input or painted rows.

## Regenerate and verify

```sh
cargo run -q -p rat-widgets --example subwayrat_headless_family_receipts
cargo run -q -p ratcore --example headless_mounted_family_receipts -- "$PWD"
cargo run -q -p iced-widgets --example iced_virtualized_table_receipt
./tools/check-workspace.sh headless-conformance
```

The check runs the three family-receipt examples, compares them with each other
and with the checked artifacts, splits the subwayrat receipt into the ten family
files, runs the mounted rail, and compares the Iced table receipt. It also
rejects private, volatile, or raw runtime material in the checked artifacts and
asserts that exactly fourteen mounted cells are complete and sixteen are
partial with next actions.

```sh
tools/check-mounted-family-pty-conformance.sh policy
tools/check-mounted-family-pty-conformance.sh runtime
```
