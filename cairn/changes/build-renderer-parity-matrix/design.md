## Context

Existing showcase fixture specs already track fixture-level parity, but the brainstormed matrix is broader: it should cover feature families across crates, accepted specs, shared core ownership, renderer support, and evidence gaps. This change should not force feature convergence by itself; it should make convergence decisions visible.

## Decisions

### Matrix owns roadmap facts

**Choice:** Represent parity as stable rows with feature ID, family, core owner, Subwayrat status, Meteorite status, evidence links, unsupported reason, and next action.

**Rationale:** A single row shape lets maintainers compare implementation, showcase, test, and documentation evidence without mixing it into prose-only notes.

### Validation fails closed

**Choice:** Reject duplicate feature IDs, unknown statuses, missing renderer labels, missing evidence for complete rows, and unsupported rows without reasons.

**Rationale:** The matrix is only useful if gaps cannot disappear silently.

### Do not imply forced symmetry

**Choice:** Allow intentionally different rows when the reason and next action are explicit.

**Rationale:** Subwayrat and Meteorite have renderer-specific strengths. Parity evidence should support conscious divergence as well as convergence.

## Risks / Trade-offs

- The first matrix may expose many gaps. Keep the initial scope representative and record expansion tasks instead of pretending coverage is complete.
- Generated validation can add maintenance cost. Prefer a simple typed data shape and focused tests before building larger tooling.
