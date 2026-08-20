## Why

The terminal IDE kit says applications own editor buffers, but its current shared adapter contract records only whether a buffer adapter exists. Workspace panes carry content summaries, the shared viewport works in row indices, `rat-editor` is a small multi-line prompt editor with submission history, `rat-outline` embeds that editor, and Ratatui itself uses the word `Buffer` for render cells. Rats therefore has no precise reusable answer to whether a document can appear in several panes with independent cursor, selection, scroll, fold, or narrowing state.

GNU Emacs demonstrates a valuable separation between buffers and windows, plus buffer identity, per-window view state, marks, narrowing, overlays, and undo boundaries. Copying that object model would conflict with Rats' application-owned data and functional-core boundaries. Before adding public editor abstractions, Rats needs a go/no-go evaluation of document/view terminology, consumers, Unicode positions, revision semantics, decoration ownership, transactions, persistence, and renderer responsibilities.

## What Changes

- Audit a pinned GNU Emacs source/documentation revision, license, buffer/window/point/mark/narrowing/overlay/undo semantics, adopted concepts, rejected runtime behavior, and attribution obligations.
- Inventory every current meaning of buffer, document, editor, content, view, cursor, selection, revision, fold, decoration, and history across Ratcore, Subwayrat, Meteorite, workspace adapters, replay, persistence plans, and reviewed downstream applications.
- Audit Tile's pinned `ResourceId`/`BufferId`/`ViewId`, daemon-authority, lens, focus, protocol, and persistence boundaries as downstream compatibility evidence; do not treat Tile's object model as a Rats implementation source or let a Rats projection become canonical Tile state.
- Define a terminology and ownership matrix distinguishing application documents, per-presentation views, workspace panes, prompt editors, streaming/output buffers, and renderer cell buffers.
- Require named maintained consumers and duplication evidence before proposing a Ratcore document/view API; otherwise choose a Subwayrat-local improvement or defer.
- Evaluate candidate stable document/view identities, immutable metadata snapshots, content revisions, capability flags, pane-to-view relationships, same-document multi-view behavior, and generation-checked updates using plain fixtures only; prefer caller-owned/generic identity parameters or explicit adapters where an application already owns canonical identity.
- Evaluate text position representations for UTF-8 bytes, Unicode scalar values, grapheme clusters, line/column, UTF-16 interoperability, wide terminal cells, edit remapping, and stale revision behavior before exposing a public range type.
- Evaluate revision-bound decorations for diagnostics, search hits, links, selections, folds, and annotations without modifying application-owned text or duplicating semantic/accessibility state.
- Evaluate edit intent, transaction grouping, inverse/checkpoint history, save/dirty state, and undo/redo ownership as follow-up boundaries rather than implementing a universal history manager here.
- Publish renderer and application feasibility for Subwayrat, Meteorite/native or browser consumers, terminal IDE adapters, and persistence/replay without representing semantic fixtures as an editor implementation.
- Record one decision: promote one or more bounded implementation Cairns, retain behavior in renderer/application crates, defer with consumer triggers, or reject the shared abstraction.

## Out of Scope

- Implementing a text engine, rope/piece table, source editor, syntax highlighter, parser, LSP client, collaborative editing/CRDT, file watcher, autosave, or persistence backend.
- Adding public document/view/range/transaction APIs during this evaluation.
- Moving file contents, paths, handles, clocks, renderer buffers, Dioxus signals, Ratatui state, DOM selections, or application repositories into Ratcore.
- Allocating, serializing, persisting, repairing, focusing, authorizing, or routing canonical Tile resources, buffers, views, lenses, input, capture, or daemon generations from Rats.
- Replacing `rat-editor`, `rat-outline`, the viewport core, workspace shell, or application buffer adapters.
- Implementing undo/redo, kill rings, mark rings, registers, overlays, narrowing, keyboard macros, major/minor modes, or Org storage behavior.
- Claiming cross-renderer editing parity from plain fixtures, content summaries, or a terminal-only widget.
- Copying GNU Emacs implementation code or adopting its mutable global object/runtime model.

## Impact

- **Files**: editor/document/view inventory and decision evidence, terminal IDE and invariant documentation, renderer feasibility matrix, plain evaluation fixtures/validators if justified, and a new editor-document-view evaluation specification.
- **Dependencies**: no Emacs, GPL source, rope, parser, editor, LSP, filesystem, watcher, persistence, renderer, Unicode-segmentation, or collaboration dependency is added by this evaluation.
- **Coordination**: this evaluation consumes semantic identity, validated-value, headless-component, viewport, workspace-shell, application-runtime, and persistence decisions as evidence but does not replace them. It records a pinned Tile downstream-compatibility snapshot without adding a cross-repository dependency or moving Rats types into Tile core/protocol contracts.
- **Testing**: inventory validation, candidate fixture identity/revision checks, Unicode position corpus evaluation, stale-reference and multi-view scenarios, ownership/dependency checks, decision consistency, focused metadata/Ratcore checks where fixtures are added, and Cairn gates.
