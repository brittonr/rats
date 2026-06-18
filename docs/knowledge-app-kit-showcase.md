# Knowledge app kit showcase workspace

The knowledge kit keeps storage application-owned. The reusable core consumes normalized adapter snapshots for documents, headings, tags, backlinks, agenda items, capture targets, search records, and graph edges.

## Fixture workspace

- Documents: `doc` and `other`
- Outline: one level-1 heading under `doc`
- Tags: `#tag` assigned to `doc`
- Backlinks: `other -> doc`
- Agenda: `2026-06-11 Review`
- Capture: writable `Inbox` target supplied by the application
- Search: normalized title/body record for `doc`
- Graph: `doc -> other`

The showcase workflow exercises capture, outline navigation, tag filtering, backlink inspection, agenda review, markdown preview, fuzzy search, and graph exploration without requiring filesystem writes inside the kit. Invalid headings, tags, missing link targets, bad date ranges, read-only capture targets, and empty search data produce deterministic diagnostics.

## Renderer evidence

- Subwayrat Typst snapshot: `docs/generated/snapshots/knowledge-workflow.subwayrat.typ`
- Meteorite DOM snapshot: `docs/generated/snapshots/knowledge-workflow.meteorite.html`
- Generated component page: `docs/generated/components/knowledge-workflow.md`

Meteorite projects the shared fixture data into graph, agenda, metadata, and diagnostics panels without duplicating fixture definitions.
