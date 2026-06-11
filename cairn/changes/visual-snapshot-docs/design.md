## Context

Documentation should be generated from the same fixtures that drive showcases and replay checks. Terminal snapshots can use `rat-typst`; web snapshots can start with HTML/CSS or DOM-like evidence and later add browser rendering when a bounded renderer is available.

## Decisions

### 1. Treat examples as source, docs as generated evidence

**Choice:** Generate component docs from shared fixture metadata, renderer outputs, state tables, control descriptions, and code snippets.

**Rationale:** Docs stay aligned with tested examples instead of becoming hand-written screenshots.

### 2. Hash generated artifacts with BLAKE3

**Choice:** Snapshot manifests record BLAKE3 hashes for rendered outputs and generated pages.

**Rationale:** Hashes make snapshot freshness and visual evidence deterministic.

### 3. Keep renderers pluggable

**Choice:** The docs generator accepts renderer outputs from TUI/Typst and Meteorite/web pipelines through explicit adapters.

**Rationale:** This allows TUI docs to land first while leaving room for browser-backed web snapshots later.

## Risks / Trade-offs

- Snapshot updates can become noisy. Require manifest review and explicit stale-snapshot diagnostics.
- Web rendering may require external tooling. Keep the first version adapter-based and avoid unbounded browser requirements.
