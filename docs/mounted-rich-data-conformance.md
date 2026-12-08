# Mounted rich data conformance

This document records the mounted Chromium scenarios for the rich icon/status,
data-table and fact/record/activity/peek acceptance items. The evidence is
produced by `tools/browser-accessibility-harness` from
`meteorite/crates/met-accessibility-runtime-fixture` against the pinned
`Chrome/149.0.7827.53` binary.

## Receipt keys

| Key | Schema | Scenario |
| --- | --- | --- |
| `body.mounted_rich_icon` | `rats.rich-icon.browser.v1` | `rich-icon.multi-shape-status.v1` |
| `body.mounted_data_table` | `rats.data-table.browser.v1` | `data-table.rich-groups-activation.v1` |
| `body.mounted_record_views` | `rats.record-views.browser.v1` | `record-views.states-bounds-peek.v1` |

All three values are bounded pass/fail facts and counts. They contain no DOM
markup, text bodies, paths, timestamps, process identifiers or screenshots.

## rich-icon.multi-shape-status.v1

- A caller-supplied `SvgContent` with a path, circle and line renders every
  declared shape with its exact geometry, `viewBox`, dimensions and `fill`.
- The SVG inherits `currentColor`; the computed stroke of the root and a
  supplied child shape both resolve to the caller's CSS color.
- A labelled icon exposes the caller's name exactly once. A decorative icon is
  `aria-hidden` and the accessibility tree reports it as ignored. The labelled
  control keeps the caller's `aria-label` without a duplicate name from its
  icon or visible text.
- The caller status text, supplied icon element and caller tone class render
  independently; changing the tone class leaves the text and icon unchanged.
- An unsupported application status string is never classified: the badge keeps
  the supplied variant class plus the caller's tone class and never derives a
  status class from the string.
- Incomplete `SvgContent` falls back deterministically to the emoji or named
  source and carries `data-icon-diagnostic="incomplete-svg-content"`. Absent
  content renders the named source with an empty diagnostic. The harness proves
  the same result across two byte-identical runs.

## data-table.rich-groups-activation.v1

- Rich headers render their supplied SVG, text and link; the column label stays
  the header's accessible fallback, and every header cell declares `scope=col`.
- Rich cells preserve supplied links, buttons, SVG icons and text. Optional row
  numbers declare their own column header.
- Group headers render before their declared `start_row`, span the full row
  (including the row-number column) and declare `scope=colgroup`.
- Duplicate row/group ids, missing ids, duplicate group starts, out-of-bounds
  groups and cell-count mismatches produce explicit alert diagnostics while the
  supplied rows still render.
- Replacing a row's rich cell keeps the same row node and caller selection.
  Reordering rows keeps selection, link href, nested button and status content
  bound to the same caller row id, and group headers still precede the rows at
  their declared positions.
- Plain pointer activation of a row runs only the row click handler. Nested
  links and buttons stop propagation in the caller content and run only their
  own counters. Double click and Enter/Space run the separate activation
  handler; an unrelated key does not.
- A modified (control) click on a nested link records the modifier without
  activating the row, and the copy-link href remains byte-identical.
- At wide (1024px) and narrow (360px) viewports the interactive content count is
  unchanged, every control stays inside the table container, and a row click
  still changes the accepted selection.
- Empty tables render the supplied empty state; a long wrapped cell keeps more
  than 200 characters visible.

## record-views.states-bounds-peek.v1

- Fact values distinguish empty string, `0`, `false`, empty state, missing,
  redacted and unavailable with explicit `data-state` values and distinct
  visible text. Only copyable values render a copy control.
- Record fields expose the same distinctions plus group fields. Every value
  carries `aria-labelledby` pointing at its own field's label element, and DOM
  ids are scoped per inspector instance so a list and a peek can coexist.
- Declared depth, item and text bounds truncate visibly: an ellipsis and a
  status line for text, an omitted-count status for items, and a depth notice
  for nested fields.
- Disclosure works by pointer and by native keyboard activation (Enter and
  Space), and copy, fact-navigation, load-more and full-detail actions emit
  their typed intents.
- Activity order follows the supplied entries. An unknown total renders as
  `unknown total`; a supplied total renders `3 total`. The partial marker and
  next-page control reflect the supplied completeness.
- The peek renders loading, loaded, empty, error and unavailable states with the
  caller's selected subject. The loaded peek composes exactly the same supplied
  facts/fields as the list views: the harness compares the ordered state/value
  projections of both.
- After selecting a new subject, a late result for the prior subject is
  rejected: the rejected count increments, the subject and loading state do not
  change, and only a result matching the current selection generation is
  accepted.
- Light, dark and narrow (320px) presentation containers keep the supplied
  colors/scheme and keep disclosure controls usable.

## Non-claims

- Browser automation delivery, not hardware input, screen-reader usability,
  assistive action delivery or a keyboard-only user study.
- Chromium 149 on the documented Linux target only; no cross-browser,
  cross-platform, native, AccessKit, speech or braille evidence.
- Not WCAG conformance or accessibility certification.
- The record peek correlation is a caller-owned helper and fixture proof; it
  does not fetch, retry or cancel application requests.
- The fixtures do not authorize application effects. `authorized_effects` stays
  zero in every scenario.
- The table fixture suppresses link navigation so the mounted app remains
  loaded; href preservation is proven, navigation delivery is not.
