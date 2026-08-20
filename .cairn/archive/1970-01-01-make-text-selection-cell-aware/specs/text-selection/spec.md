# Cell-Aware Text Selection Specification Delta

## Purpose

Defines finite renderer-neutral selection snapshots, typed grapheme/display-cell coordinates, exact linear and rectangular extraction, Unicode run snapping, and preserved clipboard effect isolation.

## ADDED Requirements

### Requirement: Cell-aware bounded selection model

r[text-selection.cell-aware-model] Reusable text selection MUST operate on one validated finite immutable snapshot with explicit identity/generation, logical and visual row order, grapheme text/boundaries, display-cell spans, wide lead/continuation meaning, and soft/hard break metadata. Selection coordinates MUST use nominal units and half-open boundaries and MUST NOT interpret a display-cell or grapheme coordinate as a UTF-8 byte offset. The pure model MUST perform no clipboard, terminal, process, filesystem, environment, clock, renderer, or downstream effect.

#### Scenario: Snapshot rejects ambiguous text geometry

r[text-selection.cell-aware-model.snapshot]
- GIVEN text rows contain ASCII, multibyte scalars, combining/ZWJ graphemes, wide cells, explicit trailing spaces, and soft/hard breaks, or contain malformed/overlapping/excessive spans and stale identity
- WHEN the selection snapshot is constructed or validated
- THEN valid graphemes map to ordered bounded display-cell and logical boundaries under one declared policy identity
- AND split graphemes, non-boundary bytes, malformed wide continuation, impossible wrap/row order, stale/cross-snapshot values, overflow, or item/byte/work excess MUST reject atomically without guessed coordinates

#### Scenario: Linear and rectangular selections stay on grapheme boundaries

r[text-selection.cell-aware-model.selection]
- GIVEN a current valid snapshot and pointer or logical boundaries in any forward/reverse drag direction
- WHEN characterwise or rectangular selection normalizes and updates
- THEN anchor/head/range remain half-open, ordered, current, and on valid grapheme/display-cell boundaries with deterministic wide-continuation affinity
- AND no result may bisect a combining/emoji grapheme, select only a wide continuation, retarget stale replacement text, or mutate prior accepted state after invalid input

#### Scenario: Extraction preserves logical text exactly

r[text-selection.cell-aware-model.extract]
- GIVEN a valid nonempty linear or rectangular selection containing multibyte, combining, wide, wrapped, hard-broken, and explicitly selected blank content
- WHEN bounded extraction runs
- THEN it emits each selected grapheme exactly once, joins soft wraps without newline, preserves hard breaks and selected trailing spaces, omits continuation placeholders, and returns exact byte/grapheme/line counts plus source snapshot identity
- AND empty selection emits no text while stale, malformed, or over-budget extraction fails rather than silently truncating or selecting a nearby scalar boundary

#### Scenario: Unicode and compound runs snap deterministically

r[text-selection.cell-aware-model.word]
- GIVEN a click falls on a Unicode letter/mark/number/connector, whitespace, punctuation/symbol run, identifier, path/location, URI component, or wide continuation under a bounded versioned token policy
- WHEN run snapping executes
- THEN it returns the documented grapheme range independent of UTF-8 byte length and continuation half
- AND surrounding prose, unrelated punctuation, malformed policy, excessive token work, or unsupported lexical assumptions do not enter the selected range silently

#### Scenario: Clipboard authority remains outside selection

r[text-selection.cell-aware-model.clipboard]
- GIVEN exact extraction is current and within the existing clipboard request bound
- WHEN reusable selection requests a copy
- THEN it may produce the existing generation-bound finite `ClipboardRequest` for an application shell and later classify content-free outcomes
- AND it MUST NOT choose or invoke `wl-copy`, OSC 52, stdout, browser/native clipboard, a process, a terminal writer, or another fallback, and a stale/denied/failed outcome MUST NOT mutate accepted selection state

#### Scenario: Renderer adapters cannot define shared text semantics implicitly

r[text-selection.cell-aware-model.adapters]
- GIVEN Ratatui, browser, or another renderer reports pointer, measurement, wrapping, or mounted-row facts
- WHEN a named adapter converts those facts for selection
- THEN it MUST bind them to the current snapshot/measurement generation and produce validated plain coordinate/span values or a deterministic diagnostic
- AND Ratcore pointer routing, raw framework events, fixed geometry constants, or renderer labels MUST NOT infer grapheme boundaries, text bytes, wrap meaning, clipboard authorization, or cross-renderer parity
