## Context

The existing workspace validation spec already covers root-owned checks, showcase package validation, rustc wrapper isolation, and quality-drain evidence. Stabilization builds on that foundation by making the command matrix and baseline state explicit, so future agents can choose the smallest reliable gate without rediscovering known blockers.

## Decisions

### Command matrix first

**Choice:** Start by documenting the supported root, package, showcase, and quality profiles with exact commands and expected evidence.

**Rationale:** A matrix is cheaper and safer than changing tooling first. It exposes missing coverage and prevents accidental root-wide churn.

### Baseline before mutation

**Choice:** Capture current command results and known blockers before changing workspace manifests, wrappers, or validation scripts.

**Rationale:** The repository already has known formatting drift. Stabilization should distinguish pre-existing noise from regressions introduced by the change.

### Focused fixes over global normalization

**Choice:** Prefer package-scoped fixes and documentation updates unless the baseline proves a root-wide normalization is low risk.

**Rationale:** The workspace spans multiple UI stacks with retained subproject compatibility. Focused changes keep review and rollback simple.

## Risks / Trade-offs

- A matrix can go stale if commands change without updating validation notes. The change should add validation or review hooks where practical.
- Avoiding root-wide normalization may leave some pre-existing drift visible until a separate cleanup pass addresses it.
