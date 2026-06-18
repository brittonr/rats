## Context

The accepted showcase fixture spec already covers renderer-neutral fixtures, parity baselines, diagnostics, and evidence. This change narrows in on demo quality: each selected component family should show not only the normal state but also edge and failure states that users and maintainers need to understand.

## Decisions

### Edge states are first-class fixture variants

**Choice:** Model empty, boundary, disabled, invalid, malformed, and unsupported cases as named fixture states with expected diagnostics or renderer support metadata.

**Rationale:** Edge cases should not live only in ad hoc UI code or screenshots. Stable fixture IDs make them testable and comparable.

### Start with high-value components

**Choice:** Expand edge coverage for a small representative set before requiring every showcase entry to be complete.

**Rationale:** The workspace has many components. A focused slice creates the pattern without blocking unrelated work.

### Diagnostics remain visible

**Choice:** Unsupported or invalid edge states must display or report deterministic reasons instead of disappearing from the showcase.

**Rationale:** Silent omissions hide parity gaps and make regressions look like intentional simplification.

## Risks / Trade-offs

- Too many edge variants can clutter showcases. Group variants by state family and keep renderer presentation concise.
- Some renderer gaps may require follow-up implementation changes. Record unsupported reasons rather than faking parity.
