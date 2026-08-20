## Context

The repository already documents several gotchas in `AGENTS.md`, including path dependency expectations, retained subproject files, split showcase package names, and root formatting drift. Cleanup should not delete compatibility files blindly; it should classify drift and only change items with clear evidence.

## Decisions

### Inventory before cleanup

**Choice:** Create a workspace hygiene inventory that classifies each finding as accepted compatibility, actionable cleanup, blocked, or follow-up Cairn work.

**Rationale:** The workspace contains intentional legacy structure. Classification prevents destructive cleanup and makes deferred work visible.

### Guard known regressions

**Choice:** Treat reintroduced SSH ratcore dependencies, duplicate showcase package names, and stale root-validation instructions as negative cases.

**Rationale:** These are known sources of breakage in the unified workspace and should fail review or validation when practical.

### Behavior changes need tests

**Choice:** Pure documentation cleanup can use inventory evidence; any source or manifest change that affects behavior must include focused positive and negative validation.

**Rationale:** Cleanup should not silently change shared logic, package resolution, or showcase behavior.

## Risks / Trade-offs

- Broad TODO scans can produce noise. Scope the first pass to high-signal patterns and record expansion items separately.
- Some stale-looking files are intentionally retained for local compatibility. Mark them explicitly instead of deleting them.
