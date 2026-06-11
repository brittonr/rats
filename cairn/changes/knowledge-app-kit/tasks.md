## Phase 1: Shared workflow adapters

- [ ] [serial] r[knowledge_kit.adapters] Define document, heading, tag, backlink, agenda, capture, search, and graph adapter traits.
- [ ] [serial] r[knowledge_kit.diagnostics] Define deterministic diagnostics for malformed headings, invalid tags, missing links, bad dates, and failed captures.
- [ ] [parallel] r[knowledge_kit.adapters.scenario] Add positive fixtures for a small valid knowledge workspace.
- [ ] [parallel] r[knowledge_kit.diagnostics.scenario] Add negative fixtures for malformed documents, invalid tags, missing backlink targets, and failed capture commits.

## Phase 2: Workflow panels

- [ ] [serial] r[knowledge_kit.workflows] Compose outline, capture, tags, backlinks, agenda, markdown, fuzzy search, and graph/canvas panels into reusable workflows.
- [ ] [parallel] r[knowledge_kit.workflows.scenario] Add positive replay tests for capture, outline navigation, tag filtering, backlink inspection, agenda review, and graph exploration.
- [ ] [parallel] r[knowledge_kit.diagnostics.scenario] Add negative replay tests for failed captures, empty search results, and broken link targets.

## Phase 3: Showcase

- [ ] [serial] r[knowledge_kit.showcase] Add a showcase workspace demonstrating the full knowledge workflow kit.

## Drain Blocker

Blocked pending product/storage decisions for the knowledge kit. Next best step: approve normalized document, heading, capture, tag, backlink, agenda, and graph adapter semantics, including whether capture commits may perform filesystem writes or remain application-owned only.
