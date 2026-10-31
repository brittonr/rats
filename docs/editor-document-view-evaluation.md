# Editor document/view contract evaluation

## Decision

**Defer a shared Ratcore document/view contract and localize any immediate editor work in Subwayrat.** No public document, view, position, range, decoration, edit, transaction, or history API is added.

The maintained consumer gate is not met. `rat-editor` is a terminal prompt editor; `rat-outline` embeds it but adds terminal-specific heading/fold behavior rather than independently consuming the same renderer-neutral contract. The terminal IDE kit has only a buffer-adapter capability/summary seam. Meteorite has no maintained editor component, and Iced has no editor consumer. Tile is an externally authoritative downstream application, not a second Rats consumer.

Revisit only through a separate Cairn when two maintained semantic consumers and a named application integration need the same pure contract, at least 100 equivalent maintained lines would be removed, identity/authority evidence exists, and a canonical position plus conversion/stale policy is chosen. Until then, Unicode cursor/range or outline improvements belong to focused `rat-editor`/`rat-outline` work.

## Source audit

`docs/generated/editor-document-view/source-audit.tsv` pins GNU Emacs 30.2 tag commit `29f3f150af5c5b065c3a9f39969429e5bb3285da` and records GPL-3.0-or-later source and GNU Free Documentation License manual obligations. This evaluation is independently authored; no Emacs source, tests, or manual prose is copied.

Adapted only as concepts:

- semantic content identity can outlive and appear in multiple presentations;
- per-presentation cursor/selection/visibility state can be independent;
- decorations can be separate from underlying text;
- edit/undo boundaries require explicit ownership.

Rejected are mutable Lisp buffer/window objects, selected-global state, dynamic variables, arbitrary text properties/callbacks, command-loop undo, and any assumption that Emacs character indices map directly to UTF-8 bytes, graphemes, UTF-16 units, or terminal cells.

## Terminology and current ownership

`docs/generated/editor-document-view/terminology-inventory.tsv` distinguishes:

- **document**: application-owned semantic content identity/metadata;
- **view**: one presentation's cursor, selection, viewport and optional visibility facts;
- **pane**: workspace/layout host for a view or non-document content;
- **prompt editor**: bounded input widget such as `rat-editor`;
- **output buffer**: terminal/process stream storage;
- **render buffer**: Ratatui cells or equivalent renderer output.

Pane close does not imply document deletion. Equal strings/integers do not exchange document, pane, Rats view, Tile view, or renderer-buffer identity. Ratcore's existing knowledge-workflow `DocumentId`/`KnowledgeDocument` validates an application-supplied panel snapshot (including supplied body text); it is not an editor buffer/view lifecycle or promotion precedent. Ratcore viewport row indices and replay content summaries are not text offsets or editor implementations.

## Private candidate fixture

`tools/editor-document-view-evaluation.rs` is standalone private evidence, not a workspace crate or API. Its closed fixtures model supplied document/view/pane IDs, content revision/length metadata, capabilities, independent cursors/selections/scroll anchors, zero-to-many views, explicit pane attachments, and revision-bound closed decoration roles.

Five strict tests prove:

- one document supports two independently updated views;
- pane close/reattach does not delete document/view state;
- duplicate/missing identities and stale revisions reject atomically;
- invalid/stale decoration ranges reject;
- UTF-8/scalar/UTF-16 units diverge and edits inside ranges require explicit policy.

The fixture owns no text, path, file/terminal handle, I/O, watcher, parser, async task, renderer object, application repository, focus, persistence, authorization, or effect.

## Downstream Tile boundary

`docs/generated/editor-document-view/tile-boundary.tsv` reviews immutable Tile revision `62df72ca1ebbb33d96ca3c2714efed15054afe99`. Tile's `ResourceId`, `BufferId`, `ViewId`, workspace revisions, layout tree, focus, presentation/lens, input/capture, persistence and recovery remain Tile-owned. The current sibling checkout being dirty or at another revision does not alter the pinned Git-object audit and supplies no compatibility run.

A frontend may project a fresh Tile snapshot into local presentation and emit a typed intent. Only the Tile edge attaches current IDs/revisions/capabilities/authorization and executes a command. Rats cannot allocate, persist, repair, close, focus, capture, recover, or directly mutate Tile objects. Matching backing integers are unrelated.

## Consumer gate

`docs/generated/editor-document-view/consumer-gate.tsv` records one terminal family and no maintained cross-renderer consumer. Current application-owned adapters remain sufficient. Plain fixtures cannot create demand, and Tile's stronger object model cannot be imported as Ratcore authority.

## Position study

`docs/generated/editor-document-view/position-matrix.tsv` and `unicode-corpus.tsv` compare UTF-8 bytes, Unicode scalars, grapheme clusters, line plus named intra-line units, UTF-16 interoperability, terminal display cells, and revision-bound ranges.

ASCII is the only corpus case where all basic units coincide. Multibyte scripts, combining marks, emoji/ZWJ, wide/zero-width characters, tabs, CRLF, invalid byte boundaries, edits before/inside a range, and stale revisions require different policies. Grapheme handling would require versioned Unicode segmentation support not added here. Terminal cell columns remain renderer-owned; UTF-16 remains a DOM/LSP boundary conversion. A future canonical unit must name conversion complexity and reject/remap policy.

The terminal-local `rat-editor` uses UTF-8 byte cursor columns. `Editor::set_cursor` and mouse-click placement snap an offset inside a character to its preceding boundary; this also makes `rat-outline` vertical cursor moves safe before the next edit. It is not a grapheme, terminal-cell, UTF-16, or renderer-neutral position contract.

Backward-word deletion treats a multibyte whitespace character as one separator: deleting the word after it leaves the byte cursor immediately after that separator. `rat-outline::Action::DeleteWordBack` shares this editor behavior.

Left, right, backspace and delete step over one grapheme cluster (an emoji ZWJ sequence, a base letter with its accents) so the byte cursor never rests inside a cluster after a key press, matching `rat-widgets::TextInput`. Line breaks are one step. Both use the terminal-local `unicode-segmentation` dependency; that is not a shared position contract, and the evaluation gate keeps it out of Ratcore.

`render_editor` measures its prompt indicator in terminal cells before placing the backend cursor; a UTF-8 glyph need not occupy `indicator.len()` cells. The public editor geometry methods likewise take indicator *cell width*, not byte length. This does not change the byte-based content cursor.

Row breaks come from one word-aware layout in `rat-editor`: `render_editor` paints exactly the rows it computes, and `visual_line_count`, `visual_cursor_position` and `click_to_cursor` read the same rows, so the cursor and mouse placement cannot drift from the painted text. A word that fits a row moves whole to the next row; a longer word wraps at the last cell; blanks that do not fit hang past the row's edge and paint nothing. A prompt as wide as the editor is clipped to leave one cell for text.

## Decorations and transactions

`docs/generated/editor-document-view/decoration-matrix.tsv` permits only a future bounded, revision-bound semantic vocabulary for diagnostic, search, link, selection, fold, and annotation facts. Renderer style, geometry, tooltip content, arbitrary payloads and callbacks remain local. Stale revisions, missing sources/documents, invalid ranges and unknown roles reject.

`transaction-matrix.tsv` separates prompt submission history, text edit undo, outline structural edits, docking/layout undo, workspace commands, persistence migrations, and downstream commands. Their revisions, grouping, inverses/checkpoints, dirty effects and authorities differ; one untyped global history is rejected.

The terminal-local `rat-editor` submission history restores every logical line of a recalled entry, including trailing blank lines. Navigating back down to the saved draft restores its original lines; this widget-local history is not document edit undo.

## Renderer and evidence feasibility

`docs/generated/editor-document-view/renderer-matrix.tsv` separates model fixtures, editing, input, rendering, positions, decorations, transactions, accessibility and persistence:

- Subwayrat has terminal-local editor/outline behavior, not renderer-neutral parity.
- Terminal IDE summaries are capability evidence only.
- Meteorite/Iced have no editor implementation evidence.
- Tile evidence is external authority compatibility only.
- Persistence may eventually store durable identity/preferences, never live cursor/focus/capture by default.

Candidate hashes prove deterministic evaluation bytes only, not editing, rendering, runtime, visual, focus, accessibility, save, undo, or downstream support.

## Closeout evidence

The focused profile passes strict formatting and five private-fixture tests, all matrix/inventory/hash checks, dependency/API absence rails and exact source pins. Root metadata, hygiene and updated maintained `all` pass. Strict Cairn validation reports all 28 tasks complete with no issues or findings.

The fail-closed workspace quality run retains the existing stable IDs absent from `tools/octet-baseline-stable-ids.txt`; it names no editor-document-view evaluation path. No baseline, dependency, runtime source or public API changed.

The accepted requirements are `.cairn/specs/editor-document-view-contract/spec.md`; completed planning/task evidence is archived under `.cairn/archive/2026-08-02-evaluate-editor-document-view-contract/`.

## Validation

```bash
./tools/check-workspace.sh editor-document-view-evaluation
```

The profile format/tests the private fixture, validates all inventories/matrices and checked hashes, checks exact Emacs/Tile pins, seeds namespace/revision/payload negatives, and proves no public API or dependency was added. It is included in `all` because it uses no external runtime infrastructure.
