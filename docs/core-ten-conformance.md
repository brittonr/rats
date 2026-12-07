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
- The remaining 28 cells are `partial` and name the exact target and family
  that still needs a mounted receipt. This includes the Iced virtualized table:
  its checked scroll receipt is measurement and materialization evidence, not
  mounted input or paint evidence.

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
asserts that exactly two mounted cells are complete and twenty-eight are partial
with next actions.
