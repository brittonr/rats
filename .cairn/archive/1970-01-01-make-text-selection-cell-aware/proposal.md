## Why

`rat-selection` currently mixes incompatible coordinate units. `TextPos::col` is documented as a visual column, wrapping uses terminal display width, and extraction later interprets those values as UTF-8 byte offsets rounded to scalar boundaries. A position can therefore select the wrong text around multibyte characters, combining sequences, emoji/ZWJ clusters, tabs, and wide terminal cells. Plain strings also cannot distinguish a soft visual wrap from a hard line break or an ordinary space from a wide-cell continuation.

Shitty at `pg83/shitty@685a32b` was reviewed as behavioral reference material for Unicode word selection, wide-cell snapping, soft-wrapped extraction, rectangular selection, direction independence, history/viewport coordinates, and selection mutation tests. Rats should independently adapt the reusable cell/grapheme selection semantics without adding a terminal engine, PTY, clipboard executor, downstream Tile types, or renderer authority.

## What Changes

- Replace the canonical ambiguous row/column-to-byte path with validated typed coordinates for UTF-8 boundaries, grapheme boundaries, and terminal display-cell spans.
- Add a finite immutable selection-text snapshot containing ordered logical/visual rows, grapheme text, source/display-cell spans, selectable continuation facts, and explicit soft/hard break metadata supplied or derived by a renderer adapter.
- Define half-open characterwise and rectangular selections with deterministic normalization and wide-continuation snapping.
- Extract text by grapheme/cell mapping: join soft wraps without a newline, preserve hard breaks, and never duplicate or bisect a wide/combined grapheme.
- Add deterministic Unicode-aware word/run snapping for letters/marks/numbers/connectors, whitespace, punctuation, paths/identifiers, and URI-shaped tokens under bounded policy.
- Migrate current Subwayrat selection consumers and retain clipboard delivery solely as the existing bounded `ClipboardRequest` intent/outcome boundary.
- Add property, mutation, and renderer-adapter fixtures for forward/reverse drag, wrapped rows, Unicode, wide cells, rectangular selection, stale snapshots, and malformed spans.

## Capabilities

### New Capabilities

- `text-selection.cell-aware-model`: reusable text selection uses validated grapheme and display-cell coordinates, explicit wrap semantics, exact extraction, and bounded Unicode run snapping without host effects.

### Modified Capabilities

- `reusable_host_effects.clipboard`: clipboard intents receive exact current selection text and snapshot generation without changing application-owned authorization or mechanism execution.
- `pointer_input_routing.subwayrat_crossterm_adapter`: renderer pointer coordinates may enter selection only through a named current measurement/snapshot adapter; pointer routing itself does not infer text boundaries.

## Impact

- **Packages**: `subwayrat/crates/rat-selection` and its direct Subwayrat consumers/tests; Ratcore pointer facts only if an existing plain coordinate type needs a non-authoritative adapter, not selection ownership.
- **Dependencies**: a Unicode grapheme dependency may be added only after exact version/license/MSRV/WASM review. Ratatui remains an adapter dependency and does not define the pure selection coordinate model.
- **Compatibility**: ambiguous existing string/column helpers are migrated, deprecated, or removed through an explicit source-compatibility decision. They cannot remain the canonical Unicode path.
- **Authority**: applications still own content freshness, selection snapshot generation, clipboard policy, authorization, execution, and outcome delivery.

## Out of Scope

- Adding a PTY, terminal parser, terminal session, subprocess, raw scrollback, clipboard implementation, URI opener, filesystem access, timer, or environment inspection.
- Moving Tile terminal IDs, cells, revisions, effects, or daemon authority into Rats.
- Claiming terminal-emulator conformance, exact Ratatui/browser/native layout parity, bidi layout, universal word-boundary behavior, or IME correctness.
- Copying Shitty source/tests or adopting its terminal screen/history implementation.
- Moving the model into Ratcore before a second maintained renderer-neutral consumer justifies shared-core ownership.
