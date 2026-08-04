## Context

The current `rat-selection` API stores `TextPos { row: usize, col: usize }`. `screen_to_text_pos` converts a terminal cell coordinate to a logical line plus an offset measured with `UnicodeWidthStr`; `extract_text` then clamps the same number against `String::len()` and rounds it to a Unicode scalar byte boundary. This works for ASCII examples but does not define one consistent coordinate domain.

The reusable-host-effects migration correctly removed clipboard mechanism authority. This change preserves that boundary and repairs only finite selection semantics.

## Source Adoption Record

Reviewed Shitty revision: `685a32b` (2026-08-03).

Relevant behavior references:

- `tests/test_selection.py` for linear/rectangular extraction, trailing spaces, scrolled state, resize, and bounds;
- `tests/test_selection_direction_matrix.py` for forward/reverse and axis-crossing equivalence;
- `tests/test_selection_wrapped_lines.py` for soft versus hard breaks and wide pre-wrap behavior;
- `tests/test_selection_word_unicode.py` for Unicode letters/marks, connector punctuation, whitespace/punctuation runs, identifiers, paths, URIs, and wide continuations;
- `tests/test_selection_editing.py`, `tests/test_selection_screen_buffers.py`, and `tests/test_selection_autoscroll.py` as mutation/lifecycle inventory, not direct Rats scope.

Adapted concepts:

- visual cell coordinates map through explicit grapheme spans;
- endpoints are half-open and snap away from invalid continuation positions;
- soft wraps form one logical line while hard breaks emit a newline;
- selection result is direction-independent;
- word/run snapping uses Unicode-aware classes and explicit compound-token policy;
- malformed/stale coordinates cannot silently select replacement text.

No Shitty code, assertions, or corpus files are copied. Shitty remains a combined GPL work with file- and corpus-specific terms. Rats is MIT; any future copied material requires separate license admission and notices. Tests for this change are independently authored from the accepted contract and public Unicode behavior.

## Goals / Non-Goals

**Goals:**

- Use one explicit coordinate vocabulary from renderer hit testing through extraction.
- Never bisect or duplicate grapheme/wide-cell content.
- Preserve soft/hard wrap meaning and exact trailing spaces.
- Support deterministic linear, rectangular, and Unicode run selection.
- Keep snapshots finite, validated, generation-bound, and renderer-neutral.
- Preserve the existing clipboard request/outcome authority split.

**Non-Goals:**

- Do not build terminal screen/history state.
- Do not infer physical cell geometry in Ratcore.
- Do not execute clipboard or host effects.
- Do not promise UAX word-boundary behavior for every application token language; document the selected bounded policy.

## Decisions

### 1. Define distinct nominal coordinate units

**Choice:** Introduce nominal values for logical row identity/index, visual row index, display-cell column/boundary, grapheme index/boundary, and UTF-8 byte boundary where byte interop is required. Selection APIs cannot accept a raw `usize` whose unit is inferred from call site.

**Validation:** Display-cell and grapheme endpoints are half-open boundaries. UTF-8 boundaries are derived from validated grapheme text and never supplied as unchecked offsets. Conversions require one immutable snapshot identity/generation.

**Rationale:** A display cell, Unicode scalar, grapheme, UTF-8 byte, and UTF-16 unit are different coordinates even when ASCII makes their values equal.

### 2. Make the input a finite immutable selection snapshot

**Choice:** Define `SelectionTextSnapshot` (name subject to package conventions) containing a generation/identity, bounded ordered source/logical/visual rows, and grapheme spans. Each grapheme span carries nonempty UTF-8 text, logical grapheme order, display-cell start/end, and lead/continuation/selectability facts. Row metadata states whether its successor is joined by a soft wrap or separated by a hard break.

**Ownership:** Domain/application or renderer adapters supply current text and layout facts. The pure model validates them but does not read a Ratatui buffer, DOM, terminal, file, clipboard, clock, or environment. A helper may derive a bounded snapshot from plain logical strings and a supplied terminal width for existing Subwayrat widgets, but explicit renderer rows remain authoritative when rendering behavior differs.

**Bounds:** Limit rows, graphemes, cells, per-grapheme bytes/scalars, aggregate text bytes, and conversion work. Invalid or excessive snapshots are rejected atomically.

### 3. Validate grapheme and cell spans

**Choice:** Segment text with one reviewed Unicode grapheme implementation/version or accept already segmented spans only through a validator that proves concatenation and boundaries. Display-cell spans must be positive for selectable content, ordered, nonoverlapping, inside row width, and compatible with declared lead/continuation facts. Combining and ZWJ content remains one grapheme even when multiple scalars/bytes exist.

**Width:** A renderer-supplied display-cell span is authoritative for hit testing. Plain-string helpers use one pinned width policy and expose its identity/limitations. The extractor does not recalculate width.

### 4. Use normalized half-open selections

**Choice:** A linear selection stores anchor and head boundaries plus affinity needed to normalize reverse drags. A rectangular selection stores ordered visual row and display-cell boundary ranges. Normalization must be direction-independent. A point inside the continuation half of a wide grapheme snaps to the containing grapheme according to start/end affinity; no selection can contain only a continuation placeholder.

**Empty selection:** Equal half-open boundaries produce no text and therefore no clipboard request, preserving current behavior.

### 5. Extract exact logical text

**Choice:** Linear extraction emits each selected grapheme once in logical order. Crossing a soft wrap emits no newline; crossing a hard break emits one newline. Explicit selected trailing spaces remain. Continuation placeholders never emit text. Rectangular extraction emits one slice per selected visual row under documented wide-intersection policy and joins rows with newlines.

**Rectangular wide policy:** Default to include a grapheme only when its complete display-cell span lies inside the rectangle. Any alternative must be an explicit policy value and independently tested; render highlight expansion does not silently change copied text.

**Outcome:** Return text plus exact byte/grapheme/logical-line counts, source snapshot generation/identity, selection class, and no hidden truncation. Over-budget extraction fails rather than emitting a partial request.

### 6. Define deterministic Unicode run and compound-token snapping

**Choice:** Classify graphemes into whitespace, word (`Letter`, `Mark`, `Number`, connector), punctuation/symbol runs, and other. Add a bounded explicit compound-token policy for identifier separators, path/location punctuation, and URI components. Direct punctuation clicks select their run/token only under documented rules; surrounding prose and trailing punctuation are excluded deterministically.

**Versioning:** Unicode and compound-token policy identity is part of deterministic fixtures. This is an application-oriented selection policy, not a claim of universal lexical or UAX #29 word-boundary equivalence.

### 7. Keep pointer measurement and selection semantics separate

**Choice:** A named Subwayrat adapter converts current Ratatui area, scroll/viewport, and pointer cell facts into a validated snapshot boundary. Ratcore pointer routing continues to normalize and route physical facts; it does not inspect strings, segment graphemes, derive wraps, or authorize clipboard output.

Stale geometry/snapshot generation, border/out-of-bounds points, impossible row maps, and dropped content return typed diagnostics and preserve the prior accepted selection.

### 8. Preserve clipboard effect isolation

**Choice:** Extraction may construct the existing bounded `ClipboardRequest` only after current snapshot/selection validation. Request ID and `ClipboardSnapshotGeneration` bind to application-owned current authority. Outcomes remain content-free later messages. No fallback selects `wl-copy`, OSC 52, stdout, browser clipboard, or another mechanism.

### 9. Migrate rather than perpetuate ambiguous helpers

**Choice:** Inventory every `TextPos`, `visual_to_logical`, `screen_to_text_pos`, `col_range_for_row`, and `extract_text` caller. Add compatibility wrappers only where their coordinate unit can be proven. Otherwise migrate the caller and remove/deprecate the ambiguous API with a clear source-breaking note. ASCII compatibility fixtures retain accepted behavior.

**Ratcore boundary:** Keep implementation in `rat-selection` while Subwayrat is the only maintained consumer. A later shared-core change requires a second maintained consumer and independent renderer adapter evidence.

## Risks / Trade-offs

**The richer snapshot is more verbose** → Keep values finite, borrow where API lifetime permits, and optimize only after benchmark evidence. Correct coordinate units take priority over compact ambiguous APIs.

**Renderer wrapping may differ from a plain helper** → Let renderer-supplied spans/wraps be authoritative and label plain width-derived helpers with policy identity.

**Word/token expectations vary** → Use closed deterministic classes, explicit compound-token configuration, and fixtures; avoid claiming language-aware parsing.

**Source compatibility may break** → Provide a short migration guide and compile-fail/positive examples rather than silently retaining incorrect semantics.

**Bidi is unresolved** → Keep logical extraction and visual hit mapping explicit; mark bidi layout unsupported until a separate maintained consumer and design exist.

## Validation Plan

- Baseline ASCII compatibility plus failing pre-change Unicode/wide/wrap examples.
- Snapshot validator tests for UTF-8, grapheme concatenation, row order, cell spans, width, wrap, generation, bounds, and malformed continuations.
- Official/public Unicode grapheme vectors selected under a pinned dependency policy, plus combining, emoji/ZWJ, variation, regional indicator, Indic, and wide-cell fixtures.
- Linear forward/reverse/cross-axis and rectangular direction/property tests.
- Soft-wrap/hard-break, trailing-space, wide pre-wrap, row-edge, empty, clamp, stale-generation, and over-budget extraction tests.
- Unicode run/identifier/path/URI/whitespace/punctuation fixtures and mutation negatives.
- Ratatui adapter tests for area borders, scroll offsets, wrapping, resize/stale measurement, and exact snapshot identity.
- Clipboard request/current/stale/denied/failed tests proving no mechanism authority or content-bearing outcome.
- Native and WASM package checks, dependency/license/MSRV audit, source boundary checks, docs, Cairn gates, and strict validation.
