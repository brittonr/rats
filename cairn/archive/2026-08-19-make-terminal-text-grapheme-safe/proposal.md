## Why

`rat-chrome` has separate terminal-text truncation helpers in heading, tooltip, breadcrumb, toolbar, and menu code. These helpers iterate over Unicode scalar values instead of grapheme clusters.

A helper can split an emoji sequence, a flag, or another multi-scalar glyph. The duplicate implementations can also produce different output for the same cell width.

A single renderer-owned terminal-text module can make measurement, truncation, ellipsis, and wrapping consistent. Ratcore does not need terminal-cell or Ratatui dependencies for this work.

## What Changes

- Inventory all terminal-cell width, truncation, ellipsis, and wrapping helpers in `rat-chrome` and its direct consumers.
- Add one `rat-chrome` terminal-text module for display width, grapheme-safe truncation, ellipsis, and wrapping.
- Define behavior for zero width, wide graphemes, combining marks, emoji sequences, explicit line breaks, overwide graphemes, and arithmetic saturation.
- Replace the duplicate helpers in heading, tooltip, breadcrumb, toolbar, and menu rendering.
- Add Unicode regression tests and compatibility evidence for ASCII output.
- Record the pinned `ratcn` reference, its MIT license, copied regions, and attribution result.

## Out of Scope

- Text editing, cursor movement, selection extraction, bidirectional text, shaping, font discovery, terminal probing, or locale policy.
- A renderer-neutral text-layout API in Ratcore.
- Pixel, font, terminal-emulator, or cross-platform visual parity.
- Adoption of the `ratcn` runtime, component traits, theme schema, or physical key map.

## Impact

- **Files**: `rat-chrome` text helpers, five chrome render modules, tests, dependency manifests, and evidence documentation.
- **Dependencies**: `unicode-segmentation` enters the narrow Subwayrat renderer slice. Ratcore remains unchanged.
- **Compatibility**: ASCII output remains stable. Unicode output can change only to prevent broken graphemes or cell overflow.
- **Testing**: CJK, combining marks, emoji, ZWJ sequences, flags, variation selectors, zero width, narrow width, wrapping, and existing chrome snapshots.
