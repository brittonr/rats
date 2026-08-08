# Ratzilla Knowledge Workflow

## Scope

`knowledge.workflow` is a maintained Ratzilla browser fixture. It uses the checked synthetic workspace from `ratcore::showcase_fixtures::built_in_knowledge_workspace`.

The fixture shows these Ratcore projection panels:

- capture targets;
- document outline;
- tags;
- backlinks;
- agenda entries;
- Markdown preview facts;
- search facts;
- graph nodes and edges.

The adapter also uses existing Subwayrat contracts when the projection has matching data. It uses `rat-outline` for Markdown headings, `rat-tags` for tag formatting, `rat-backlinks` for backlink counts, and `rat-fuzzy` for search scores.

## Authority boundary

Ratcore owns document identity, topology, validation, search facts, and typed graph intents. The application owns document content and all effects.

`rat-ratzilla::knowledge::KnowledgeWorkflowAdapter` owns only renderer state:

- focus;
- selected panel;
- viewport offset;
- measured columns and rows;
- measurement generation;
- local graph hit rows;
- the last typed intent and diagnostic.

The adapter receives one immutable `KnowledgeWorkspaceInput`. It does not mutate a document. It does not open a file, URI, network connection, or clipboard. It does not authorize an effect. The rendered evidence reports an effect count of zero.

## Input

The Ratzilla shell normalizes physical input before it changes adapter state:

- Arrow Down and Arrow Right emit `navigate.next`.
- Arrow Up and Arrow Left emit `navigate.previous`.
- Enter emits `activate`.
- A bounded graph hit emits a typed `SelectDocument` intent.
- A resize advances the shared fixture and adapter measurement generation.

The adapter rejects stale generations, disabled targets, missing document IDs, narrow geometry, and out-of-bounds pointer coordinates. A rejected input preserves the accepted document, focus, panel, viewport, and generation.

## Evidence roles

Native Ratatui `TestBackend` tests prove buffer content, component integration, typed transitions, atomic rejection, narrow fallback, and zero effect authority.

The `fixture-knowledge` Chromium scenario proves a real mounted Ratzilla surface. It selects the fixture with a pointer, resizes measured geometry, sends Arrow Down and Enter, and requires both rendered `activate:other` text and this body marker:

```text
data-ratzilla-knowledge="selected=other:intent=activate:other:generation=2:effects=0"
```

The mounted geometry, remount, and lifecycle scenarios separately prove resize routing, old-mount cleanup before replacement, new mounting, post-cleanup inertness, and idempotent cleanup. Browser evidence applies only to the exact built bundle, source set, browser, and Linux runner named by the validation receipt. Native buffer tests do not replace mounted browser evidence. These tests do not prove hardware input or screen-reader accessibility. They do not grant effect authority or downstream support.

Run the maintained gate:

```text
./tools/check-workspace.sh subwayrat-web
```
