# Knowledge app kit showcase workspace

The knowledge kit keeps storage application-owned. The reusable core consumes normalized adapter snapshots for documents, headings, tags, backlinks, agenda items, capture targets, search records, and graph edges. `KnowledgeGraphModel` turns the current document and edge snapshot into deterministic renderer-safe topology; it never allocates application identities or mutates documents.

## Fixture workspace

- Documents: `doc` and `other`
- Outline: one level-1 heading under `doc`
- Tags: `#tag` assigned to `doc`
- Backlinks: `other -> doc`
- Agenda: `2026-06-11 Review`
- Capture: writable `Inbox` target supplied by the application
- Search: normalized title/body record for `doc`
- Graph: `doc -> other`

The showcase workflow exercises capture, outline navigation, tag filtering, backlink inspection, agenda review, markdown preview, fuzzy search, and graph exploration without requiring filesystem writes inside the kit. Invalid headings, tags, missing backlink or graph endpoints, bad date ranges, read-only capture targets, and empty search data produce deterministic diagnostics.

## Knowledge graph component

`met-widgets::KnowledgeGraph` renders the shared model as a finite directed graph with an accessible relationship list. It supports pointer selection, double-click activation, stable-order navigation with Up/Down/Home/End, edge traversal with Left/Right, and Enter activation. Inputs resolve through `ratcore::knowledge_kit`; outputs are typed `SelectDocument` or `ActivateDocument` intents.

Selection is controlled by the caller. The application must reattach current revisions, capabilities, authorization, and canonical downstream identities before acting on an intent. The component does not write storage, repair graph data, authorize opening a document, or persist layout. Meteorite owns DOM/SVG layout and styling; no shared scene or pixel-parity API is inferred.

Rendering is bounded to 256 nodes and 1,024 edges. A visible status reports omitted data rather than allowing an unbounded DOM projection.

## Renderer evidence

- Subwayrat Typst snapshot: `docs/generated/snapshots/knowledge-workflow.subwayrat.typ`
- Meteorite DOM snapshot: `docs/generated/snapshots/knowledge-workflow.meteorite.html`
- Generated component page: `docs/generated/components/knowledge-workflow.md`
- Mounted Chromium receipt: `docs/generated/accessibility/browser-runtime-receipt.json`, under `body.mounted_knowledge_graph`

Meteorite projects the shared `built_in_knowledge_workspace` fixture into the interactive graph, agenda, metadata, and diagnostics panels. It does not duplicate document or edge definitions.

Focused Rust tests cover topology normalization, malformed endpoints, navigation, intent resolution, layout, cycles, self-links, key normalization, and finite limits. The mounted receipt covers keyboard selection, keyboard activation, pointer selection, double-click activation, DOM focus, and rejected input. It records zero authorized effects.
