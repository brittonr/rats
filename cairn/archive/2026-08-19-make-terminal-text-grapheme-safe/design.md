## Context

`rat-chrome` measures terminal text with `unicode-width`. Five render modules also contain private truncation functions.

These functions walk `char` values. A displayed grapheme can contain multiple `char` values and still occupy one or two cells.

## Reference Source

The design review used `kristoferlund/ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`. The reviewed files were `text_width.rs` and related component tests.

Ratcn uses the MIT license. The planned implementation is independent. No source region is approved for copying by this design.

If implementation copies source, the evidence must identify each region. The distribution must also retain the required MIT notice.

## Decisions

### 1. Keep terminal text in Subwayrat

**Choice:** Add the helper to `rat-chrome`, not Ratcore.

**Rationale:** Display cells and Ratatui clipping are renderer facts. Ratcore remains free of terminal layout dependencies.

### 2. Use grapheme boundaries and cell widths

**Choice:** Segmentation uses extended grapheme clusters. Width uses the workspace Unicode cell-width policy.

Truncation returns the longest grapheme prefix that fits. It never returns half of a wide grapheme.

**Rationale:** Byte, scalar, grapheme, and terminal-cell positions are different domains.

### 3. Separate truncation from ellipsis

**Choice:** Plain truncation and ellipsis truncation are separate operations.

Ellipsis truncation reserves the ellipsis width first. A zero-width result is empty.

If the ellipsis cannot fit, the result follows one documented narrow-width rule. Tests bind this rule.

**Rationale:** Tooltip clipping and heading labels do not always use the same visible suffix.

### 4. Define bounded wrapping

**Choice:** Wrapping preserves explicit newlines. It prefers ASCII-space boundaries and trims those boundary spaces.

An overwide grapheme occupies one output row by itself. This rule guarantees progress and prevents dropped content.

A zero-width wrap returns one bounded row for each explicit input line. It does not loop.

**Rationale:** The helper must produce deterministic rows for narrow notification and dialog content.

### 5. Preserve arithmetic safety

**Choice:** Public cell-width conversion to `u16` saturates. Rect calculations use checked or saturating arithmetic.

**Rationale:** Long untrusted labels must not overflow terminal geometry.

### 6. Migrate all known duplicates together

**Choice:** Heading, tooltip, breadcrumb, toolbar, and menu rendering use the same helper in this change.

The inventory remains checked so a new private duplicate fails the boundary check.

**Rationale:** A partial migration keeps divergent Unicode behavior.

### 7. Keep compatibility evidence precise

**Choice:** Existing ASCII fixtures must remain byte-identical. Unicode differences require an approved correction record.

The evidence does not claim equal glyph appearance across terminals or fonts.

## Validation Strategy

- Add a failing regression before each implementation change.
- Cover CJK, combining marks, emoji, ZWJ families, flags, and variation selectors.
- Cover zero width, one cell, overwide graphemes, explicit newlines, and very long labels.
- Compare migrated ASCII buffers with the current output.
- Scan `rat-chrome` for private replacement truncation helpers.
- Run focused format, test, Clippy, WASM-consumer, and Cairn checks.

## Risks

- Unicode width tables can change between dependency versions. Pin the dependency through the workspace lock file.
- Some terminals display ambiguous-width characters differently. The evidence must state this limitation.
- Unicode corrections can change snapshots. Each changed fixture needs a reviewed reason.
