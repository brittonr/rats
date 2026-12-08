# Mounted rich-view conformance

This document records the mounted-browser evidence added for the read-only code
viewer (#21), supplied diff renderer (#22), and bounded log view (#23). The
evidence is produced by the existing `browser-accessibility-harness` against the
Dioxus web fixture in Chromium. It is browser-automation evidence over supplied
DOM state and typed callbacks; it is not screen-reader, physical-input,
cross-browser, or product-workflow evidence.

## Evidence class

- Target: `meteorite.chromium-linux`, pinned Chrome for Testing
  `Chrome/149.0.7827.53`, headless mode `new`.
- Delivery: Chrome DevTools Protocol input and `Runtime.evaluate` observations.
- Artifact: one key per scenario inside
  `docs/generated/accessibility/browser-runtime-receipt.json`.
- Determinism: the harness is run twice and the receipts are compared byte for
  byte. Payloads contain bounded pass/fail facts and counts only: no DOM text
  bodies, paths, timestamps, process ids, screenshots, or protocol ids.
- Fixtures: `met-widgets` exports `BrowserMountedCodeViewFixture`,
  `BrowserMountedDiffViewFixture`, and `BrowserMountedLogViewFixture`. They mount
  the production `CodeViewer`, `DiffView`, and `LogView` components and own every
  caller-side signal used by the scenario.

## `mounted_code_view`

Schema `rats.code-view.browser.v1`, scenario
`code-view.supplied-spans-selection-generation.v1`.

Covers:

- Supplied highlighted document with a tab, an empty line, a combining
  character, an astral scalar, a valid final-newline document, and a document
  without a final newline.
- Rendered line text rejoins the supplied text exactly for valid lines.
- Overlapping and out-of-range spans fall back to the plain supplied text with a
  visible diagnostic; no approximate span is substituted.
- Empty, binary, truncated, and long-line states render explicit notices rather
  than invented content.
- Wrap changes one mounted viewer only.
- Pointer and keyboard line-range selection emit bounded inclusive intents; the
  accepted selection is applied only when the fixture changes the caller prop.
- Replacing the opaque document generation keeps the mounted line focus and the
  scroll container position, preserves the caller-owned coordinates, and never
  marks an unsupplied line. A retired selection intent from the previous
  generation is rejected explicitly.
- Copy and download controls emit requests only.

## `mounted_diff_view`

Schema `rats.diff-view.browser.v1`, scenario
`diff-view.supplied-coordinates-unified-split.v1`.

Covers:

- Supplied files, status, side-specific paths, hunk order, and old/new
  coordinates render exactly; the fixture never computes a comparison.
- Added, deleted, and renamed files; empty comparison; no-final-newline marker;
  long and Unicode lines; binary, truncated, and unavailable sides.
- Malformed supplied coordinates produce an explicit diagnostic.
- Unified and split presentation select the same supplied file/side/line
  coordinate, and the selection remains visible across the mode change.
- Annotation and viewed-mark controls emit requests only; the fixture leaves
  caller props unchanged.
- A stale-generation snapshot is mounted beside the current model. Its intent is
  rejected by generation and cannot replace the current selection.

## `mounted_log_view`

Schema `rats.log-view.browser.v1`, scenario
`log-view.chunks-follow-search-retention-lifecycle.v1`.

Covers:

- Controlled appends preserve chunk boundaries, including an astral scalar in
  its own chunk and a combining sequence split across chunks; a chunk without a
  trailing newline is not given one.
- Empty, connected, and complete states are caller-supplied and distinct.
- Long lines and HTML/ANSI-looking text render as inert text; no markup element
  is created.
- Error line marks and search marks render; search next changes the active mark.
- Follow at tail scrolls with appends. An upward wheel event stops follow while
  an append leaves the inspected scroll position unchanged. `End` resumes
  follow and the next append returns to the tail.
- Source gaps and retention drops produce distinct notices and counts.
- Line selection emits a typed intent and the rendered line remains selectable
  text.
- Replacing the stream generation resets search, marks, gaps, and retention; a
  late append aimed at the retired generation is rejected and does not mutate
  the replacement stream.
- `Read more` emits a request only.

## Non-claims

- No clipboard write, file download, network request, filesystem read, provider
  command, transport polling, or stream admission is performed or proved.
- No syntax grammar, language detection, comparison algorithm, revision
  admission, comment persistence, review approval, or completion inference is
  validated.
- Focus and scroll facts are observed through the DOM and CDP input; they are
  not physical keyboard, assistive-technology, or cross-browser proof.
- The scenarios do not claim WCAG conformance, screen-reader usability, Kiln
  route adoption, or application parity.
