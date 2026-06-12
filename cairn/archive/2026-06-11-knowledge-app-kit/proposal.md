## Why

Subwayrat already contains pieces for knowledge workflows: outline editing, capture, tags, backlinks, agenda, markdown, branches, canvas/nodegraph, and fuzzy search. These crates can be composed into note-taking, org-mode, personal knowledge base, and agent-workspace apps, but there is no opinionated kit showing the shared model and wiring.

## What Changes

- Add a knowledge app kit that composes outline, capture, tags, backlinks, agenda, markdown, search, and graph/canvas views.
- Define shared document, heading, tag, backlink, capture, and agenda adapter traits rather than locking into one storage format.
- Provide default workflows for quick capture, outline navigation, tag filtering, backlink inspection, agenda review, and graph exploration.
- Add positive and negative integration tests for valid documents, malformed headings, missing backlinks, invalid tags, and failed capture commits.

## Impact

- **Files**: optional integration crate or showcase module, adapter traits, example fixtures, docs.
- **Testing**: integration tests and replay fixtures for knowledge workflows.
