## Context

Snapshot docs already have a pure validation core: manifest entries carry fixture IDs, renderer labels, artifact paths, BLAKE3 hashes, logical sizes, generator metadata, and source fixture references. Documentation rendering is also pure, but only `dialog.basic` has a generated page and that page still contains a placeholder hash. There are no checked-in snapshot artifacts or manifest files for the three shared baselines that unblock the next parity step.

## Decisions

### 1. Keep artifact generation in the pure core

**Choice:** Add deterministic built-in snapshot artifact and documentation source builders to `ratcore::snapshot_docs`.

**Rationale:** Renderers and filesystem writes remain outside the core, but the fixture-backed evidence content can be tested without I/O. The imperative shell for this slice is the checked-in docs/artifacts produced from those pure builders.

### 2. Use text artifacts per renderer adapter

**Choice:** Store Subwayrat artifacts as Typst-friendly `.typ` files and Meteorite artifacts as DOM/CSS `.html` files under `docs/generated/snapshots/`.

**Rationale:** The workflow explicitly allows `rat-typst` terminal evidence and a DOM/CSS evidence adapter until browser-backed snapshots are approved. Text artifacts produce reviewable diffs and stable BLAKE3 hashes.

### 3. Publish a generated Markdown manifest

**Choice:** Add `docs/generated/snapshot-manifest.md` with one row per fixture/renderer artifact.

**Rationale:** Markdown is the existing generated docs format, keeps review easy, and still records all required manifest fields. The ratcore tests validate that every checked-in row can be regenerated from the pure manifest builders.

### 4. Limit this slice to the three requested shared baselines

**Choice:** Generate artifacts for `dialog.basic`, `chrome.shell`, and `theme.tokens`. Leave `knowledge.workflow` as TUI-only evidence outside this manifest slice.

**Rationale:** The immediate next step names these three baselines. `knowledge.workflow` has a separate explicit Meteorite gap and should not be conflated with the shared snapshot baseline work.

## Risks / Trade-offs

- Text artifacts are adapter evidence, not browser screenshots. The workflow names this as the approved interim path, and the manifest keeps renderer labels explicit.
- Generated Markdown manifests are less strict than a parsed machine format. Ratcore tests compensate by regenerating expected content exactly and checking the checked-in artifact bytes.
