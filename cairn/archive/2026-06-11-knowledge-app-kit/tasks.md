## Phase 1: Shared workflow adapters

- [x] [serial] r[knowledge_kit.adapters] Define document, heading, tag, backlink, agenda, capture, search, and graph adapter traits.
- [x] [serial] r[knowledge_kit.diagnostics] Define deterministic diagnostics for malformed headings, invalid tags, missing links, bad dates, and failed captures.
- [x] [parallel] r[knowledge_kit.adapters.scenario] Add positive fixtures for a small valid knowledge workspace.
- [x] [parallel] r[knowledge_kit.diagnostics.scenario] Add negative fixtures for malformed documents, invalid tags, missing backlink targets, and failed capture commits.

## Phase 2: Workflow panels

- [x] [serial] r[knowledge_kit.workflows] Compose outline, capture, tags, backlinks, agenda, markdown, fuzzy search, and graph/canvas panels into reusable workflows.
- [x] [parallel] r[knowledge_kit.workflows.scenario] Add positive replay tests for capture, outline navigation, tag filtering, backlink inspection, agenda review, and graph exploration.
- [x] [parallel] r[knowledge_kit.diagnostics.scenario] Add negative replay tests for failed captures, empty search results, and broken link targets.

## Phase 3: Showcase

- [x] [serial] r[knowledge_kit.showcase] Add a showcase workspace demonstrating the full knowledge workflow kit.

## Drain Resolution

Resolved by approving normalized application-owned adapter snapshots in `ratcore`; capture commits remain application-owned and are represented by writable/read-only capture target diagnostics. The showcase fixture workspace is documented in `docs/knowledge-app-kit-showcase.md`.
