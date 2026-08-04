## Phase 1: Freeze coordinate and source boundaries

- [x] [serial] `[selection-coordinate-inventory]` r[text-selection.cell-aware-model] Inventory every `rat-selection` coordinate, wrapping, extraction, highlighting, pointer adapter, clipboard request, and downstream call site with its actual unit, owner, generation, and current Unicode/wide/wrap behavior.
  - Verify: display cell, visual row, logical row, scalar, grapheme, UTF-8 byte, Ratatui area, and clipboard generation uses are distinct; exact current ASCII compatibility and known Unicode/wide failures are recorded.
- [x] [depends:selection-coordinate-inventory] `[selection-source-and-dependency-audit]` r[text-selection.cell-aware-model] Record Shitty concept provenance and rejection, public Unicode references, candidate grapheme/width dependency exact version/license/MSRV/WASM/features, and independently authored fixture policy.
  - Verify: no Shitty/GPL source or test corpus is copied, notices/provenance are complete, default features are reviewed, and dependency or Unicode-version drift fails freshness checks.
- [x] [depends:selection-coordinate-inventory] `[selection-compatibility-decision]` r[text-selection.cell-aware-model] Decide migration/deprecation/removal for `TextPos`, `visual_to_logical`, `screen_to_text_pos`, `col_range_for_row`, and string extraction APIs and freeze source-breaking examples plus ASCII compatibility fixtures.
  - Verify: no compatibility wrapper accepts an ambiguous raw column; old ASCII output remains explicit and Unicode correctness is not sacrificed for silent compatibility.

## Phase 2: Build the pure snapshot and coordinate model

- [x] [depends:selection-source-and-dependency-audit] [depends:selection-compatibility-decision] `[selection-nominal-coordinates]` r[text-selection.cell-aware-model] Add nominal logical/visual row, display-cell boundary, grapheme boundary, UTF-8 boundary interop, snapshot identity/generation, affinity, selection class, and typed diagnostic values.
  - Verify: cross-unit construction, stale/cross-snapshot values, overflow, invalid order, and non-boundary values fail at construction/validation; serde/debug output remains bounded and content policy is documented.
- [x] [depends:selection-nominal-coordinates] `[selection-text-snapshot]` r[text-selection.cell-aware-model] Implement the finite immutable selection snapshot with rows, grapheme text, source/logical/visual order, display-cell spans, lead/continuation facts, soft/hard breaks, checked item/byte/work bounds, and deterministic identity.
  - Verify: valid ASCII/multibyte/combining/emoji/ZWJ/wide/wrapped snapshots pass; malformed UTF-8 representation, split grapheme, duplicate/overlap/gap as forbidden by policy, invalid continuation, impossible width/wrap, excessive rows/cells/graphemes/bytes, and identity mismatch reject atomically.
- [x] [depends:selection-text-snapshot] `[selection-plain-text-adapter]` r[text-selection.cell-aware-model] Add a bounded plain-logical-lines plus supplied-width adapter for current Subwayrat widgets with pinned grapheme/width policy identity and no Ratatui or host authority in the pure core.
  - Verify: helper rows/spans concatenate to source text, never split a grapheme or wide span, expose unsupported layout facts, and agree with explicit fixtures where policy applies.

## Phase 3: Selection, extraction, and Unicode snapping

- [x] [depends:selection-text-snapshot] `[selection-linear-reducer]` r[text-selection.cell-aware-model] Implement half-open characterwise selection, anchor/head affinity, normalization, forward/reverse/cross-row drag, continuation snapping, clamp policy, empty selection, and stale snapshot handling.
  - Verify: direction and repeated-axis-crossing properties hold; boundaries never bisect graphemes or select only a wide continuation; invalid/stale input preserves prior accepted state.
- [x] [depends:selection-linear-reducer] `[selection-rectangular-reducer]` r[text-selection.cell-aware-model] Implement direction-independent rectangular ranges over visual rows/display cells with explicit whole-wide-grapheme copy policy separate from highlight expansion.
  - Verify: all drag directions and mid-drag axis crossings normalize identically; partial wide intersections follow policy, rows remain bounded, and impossible geometry fails without mutation.
- [x] [depends:selection-linear-reducer] [depends:selection-rectangular-reducer] `[selection-exact-extraction]` r[text-selection.cell-aware-model] Implement exact linear/rectangular extraction, soft-wrap joining, hard-break newlines, explicit trailing spaces, continuation omission, complete counts/digest/source identity, and no-silent-truncation bounds.
  - Verify: expected strings for ASCII, multibyte, combining, ZWJ, wide pre-wrap, reverse drag, hard/soft wraps, rectangle, empty, trailing-space, stale, and over-budget fixtures agree with an independent oracle.
- [x] [depends:selection-text-snapshot] `[selection-unicode-run-snapping]` r[text-selection.cell-aware-model] Implement deterministic grapheme classes and bounded compound-token policy for Unicode letters/marks/numbers/connectors, whitespace, punctuation/symbol runs, identifiers, paths/locations, and URIs.
  - Verify: clicks on each grapheme/continuation component produce documented spans, prose/trailing punctuation exclusions hold, malformed/excess configuration fails, and Unicode/policy identity is present in evidence.

## Phase 4: Adapters, clipboard boundary, and replay evidence

- [x] [depends:selection-exact-extraction] [depends:selection-unicode-run-snapping] `[selection-subwayrat-adapters]` r[text-selection.cell-aware-model] Migrate current Subwayrat pointer/render/scroll/wrap/resize consumers to construct current validated snapshots and convert Ratatui coordinates only at named adapters.
  - Verify: borders, scroll offsets, visual/logical rows, resize, stale measurement/snapshot, out-of-bounds pointer, and unsupported layout cases are typed; no caller interprets display cells as bytes or duplicates selection logic.
- [x] [depends:selection-exact-extraction] `[selection-clipboard-intent-integration]` r[text-selection.cell-aware-model.clipboard] Feed exact current extraction into existing bounded `ClipboardRequest` construction while preserving application-owned generation, authorization, mechanism, execution, and content-free outcomes.
  - Verify: empty selection emits no request; current exact text is bounded; stale/denied/unsupported/process/writer outcomes preserve selection and reveal no content; no environment/stdout/process/terminal/browser clipboard fallback appears.
- [x] [depends:selection-subwayrat-adapters] `[selection-replay-and-mutation-suite]` r[text-selection.cell-aware-model] Add deterministic scripts/properties for linear/rectangular direction, Unicode runs, soft/hard wraps, wide cells, pointer conversion, resize/staleness, extraction, clipboard intent, and malformed/mutation cases with normalized evidence hashes.
  - Verify: byte/cell confusion, scalar instead of grapheme boundary, duplicate wide text, false soft-wrap newline, lost hard newline, stale selection retarget, partial wide rectangle, and hidden truncation mutations fail.

## Phase 5: Documentation and gates

- [x] [depends:selection-replay-and-mutation-suite] [depends:selection-clipboard-intent-integration] `[selection-docs-and-migration]` r[text-selection.cell-aware-model] Document coordinate units, snapshot shape/bounds, grapheme/width/wrap policy, linear/rectangular semantics, Unicode run policy, adapter ownership, API migration, clipboard authority, Shitty provenance, unsupported bidi/runtime claims, and examples.
  - Verify: docs do not describe visual columns as byte offsets, do not claim terminal session/emulator or cross-renderer runtime parity, and retain exact host-effect/downstream authority boundaries.
- [x] [depends:selection-docs-and-migration] `[selection-closeout]` r[text-selection.cell-aware-model] Run package formatting/tests/doc tests/strict Clippy, native/WASM checks, selected Unicode vectors, property/mutation/replay, clipboard boundary, dependency/license/MSRV, reusable-host-effects, backend-neutral-input, workspace hygiene/quality, Cairn gate, and strict validation checks.
  - Verify: positive and negative suites pass, silent checks print explicit `exit=0` evidence, pre-existing unrelated blockers remain explicit, and no lint/baseline/support claim is weakened.

## Closeout

`rat-selection` now uses nominal immutable grapheme/display-cell snapshots, explicit soft/hard rows, direction-independent half-open linear and whole-wide rectangular selection, exact bounded extraction, versioned Unicode/compound runs, current Ratatui measurement conversion, and the existing data-only clipboard intent. The ambiguous APIs had no production consumers and were removed. Fifteen independently authored Unicode/wide/wrap/malformed/stale/capacity/privacy tests, strict Clippy, exact WASM compile, reusable-host-effect and backend-neutral-input rails, metadata, hygiene, formatting, and Cairn gates pass. Shitty remained GPL concept-only provenance; bidi, IME, clipboard runtime, render parity, and downstream claims remain unsupported.
