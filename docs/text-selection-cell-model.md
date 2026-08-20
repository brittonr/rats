# Cell-aware text selection

`rat-selection` now uses one finite immutable snapshot from renderer hit testing through exact extraction. The canonical API does not interchange display cells, graphemes, UTF-8 bytes, logical rows, or visual rows even when ASCII gives them equal backing values.

Accepted requirements are in `.cairn/specs/text-selection/spec.md`; implementation history is archived with `make-text-selection-cell-aware`.

## Source and dependency record

Shitty revision `685a32b` was reviewed as GPL behavioral reference for direction-independent linear/rectangular selection, wide-cell snapping, soft/hard wrapped extraction, Unicode runs, and mutation tests. No source, assertion, fixture, corpus, terminal screen/history, PTY, or effect code was copied. Rats' fixtures are independently authored from the accepted contract and public Unicode behavior. Any future copied material requires separate license admission and notices.

The pure snapshot adapter uses exact `unicode-segmentation 1.13.3` (`MIT OR Apache-2.0`) for extended grapheme clusters and `unicode-width 0.2.2` (`MIT OR Apache-2.0`) for the explicitly labeled plain-line width helper. Both are locked, compile for `wasm32-unknown-unknown`, and support the workspace toolchain. The helper policy identity is `unicode-segmentation-1.13.3+unicode-width-0.2.2+tabstop-4`; renderer-supplied spans remain authoritative when real wrapping differs.

Bidi layout, universal lexical boundaries, terminal-emulator conformance, IME behavior, and native/browser geometry parity are unsupported claims.

## Snapshot and nominal coordinates

r[text-selection.cell-aware-model]

`SelectionTextSnapshot` binds `SelectionSnapshotId`, `SelectionSnapshotGeneration`, `SelectionPolicyId`, ordered `SelectionVisualRow` records, source `LogicalRowIndex`, validated `GraphemeSpan` text, `GraphemeBoundary`, `Utf8Boundary`, half-open `DisplayCellBoundary` spans, and explicit `RowBreak::{SoftWrap, HardBreak, End}`. Wide lead/continuation meaning is represented by a single grapheme whose cell span is wider than one; no continuation placeholder can emit text.

Bounds are 4,096 visual rows, 131,072 graphemes, 1 MiB source text, 16,384 cells per row, and 1,024 bytes per grapheme. Empty snapshots, split graphemes, malformed UTF-8 lengths, overlapping/gapped cells, impossible row/break order, zero/excessive geometry, and aggregate overflow reject atomically with content-free diagnostics.

The old `TextPos`, `TextSelection`, `visual_to_logical`, `screen_to_text_pos`, `col_range_for_row`, and string/column `extract_text` APIs were removed rather than retained as an ambiguous Unicode path. The package had no production call sites outside its own tests. Migration constructs one snapshot, obtains a `SnapshotCellPoint` through a named adapter, reduces `LinearSelection` or `RectangularSelection`, and calls exact extraction. ASCII behavior remains covered through the same new path.

## Linear, rectangular, and exact extraction

Selection endpoints are generation-bound half-open boundaries. A point inside a wide grapheme snaps before or after the complete grapheme according to `BoundaryAffinity`; a stale/cross-snapshot, missing-row, or rejected out-of-cell update preserves prior accepted state. `CellClampPolicy` makes rejection versus current-row clamp explicit.

Forward and reverse linear drag normalize identically. Extraction emits each selected grapheme once, joins soft wraps without a newline, emits hard breaks, preserves explicitly selected trailing spaces, and rejects over 65,536 bytes rather than truncating. `SelectionExtraction` reports exact byte/grapheme/line counts, source identity/generation, selection class, and BLAKE3 digest while keeping Debug content-free.

Rectangular extraction is visual-row/display-cell based and includes only graphemes whose entire display-cell span lies inside the half-open rectangle. It never copies only a wide continuation, and renderer highlight expansion does not widen copied text.

## Unicode run policy

`UnicodeRunPolicy` classifies graphemes as whitespace, word (Unicode alphanumeric/attached marks/connectors), punctuation/symbol, or other. The bounded `rats-unicode-run-v1` compound policy admits identifiers, paths/locations, and URI punctuation while trimming unrelated edge punctuation. Run work is bounded to 4,096 graphemes and the standard selection bound is 1,024. This deterministic application policy is not universal UAX #29 or programming-language parsing.

Tests cover accented and combining text, emoji/ZWJ clusters, wide cells, identifiers, absolute paths, URIs, whitespace/punctuation, reverse drag, soft/hard wrapping, malformed spans/breaks, stale generations, explicit clamp, rectangular whole-wide policy, trailing spaces, extraction pressure, and content-free diagnostics.

## Renderer and clipboard authority

`RatatuiSelectionMeasurement` is the named current adapter. It converts supplied area, scroll, physical cell, and measurement generation into a plain snapshot point. Borders, zero geometry, stale measurement, overflow, and out-of-snapshot rows reject. It does not segment text, derive renderer wrapping, authorize clipboard output, or put Ratatui into the pure snapshot model. There were no active Subwayrat production consumers to migrate; future consumers must use this adapter rather than restoring fixed/ambiguous helpers.

Exact extraction can construct the existing bounded `ClipboardRequest`, binding the extraction's generation to `ClipboardSnapshotGeneration`. Application code still owns request identity, content freshness, privacy/capability policy, authorization, mechanism selection, execution, and later outcome. Selection cannot invoke browser/native clipboard, `wl-copy`, OSC 52, stdout, a process, terminal writer, or fallback; stale/denied/failed outcomes do not mutate selection.

## Validation

Repository command:

```bash
./tools/check-workspace.sh text-selection
```

It runs focused formatting, 15 unit/malformed/privacy tests, strict Clippy, exact WASM compilation, dependency/license/source/legacy-API checks, reusable-host-effect and backend-neutral-input boundaries, metadata/hygiene, and Cairn gates. No downstream checkout is used.

Passing proves the bounded pure model and named Ratatui adapter only. It does not prove bidi, physical render parity, terminal/session behavior, clipboard execution, all Unicode lexical conventions, IME, accessibility delivery, browser runtime, or downstream product support.
