## Context

The accepted popup overlay migration spec already requires an inventory, API preservation, shared overlay shell behavior, staged slices, and regression tests. This change turns that accepted contract into the next implementation slice: inventory-driven rollout through `rat-chrome` while preserving owning crate content rendering.

## Decisions

### 1. Start from inventory, not grep alone

**Choice:** Build or update the migration inventory before changing render code, including owner crate, visibility condition, anchoring, size policy, clearing behavior, style, and content ownership.

**Rationale:** Popup behavior is subtle. The inventory is the source of expected semantics and prevents accidental API or layout changes.

### 2. Migrate shell behavior only

**Choice:** Move centering/anchoring, constrained area calculation, clearing, border/title chrome, backdrop/toast placement, and content rectangle return into `rat-chrome`; leave specialized list/tree/search/notification content in the owning crate.

**Rationale:** `rat-chrome` should own chrome, not widget-specific content models.

### 3. Preserve public render call sites

**Choice:** Keep existing public render signatures and showcase usage compiling unless a separate versioned API change approves a breaking change.

**Rationale:** The migration should reduce duplicated internals without forcing downstream churn.

### 4. Require a regression matrix before claiming completion

**Choice:** Each migrated surface must have positive and negative rows for visible render, hidden no-op, empty content, themed style, tiny viewport, constrained area, and overflow placement as applicable.

**Rationale:** Those are the failure modes most likely to regress when geometry moves into a shared shell.

## Risks / Trade-offs

- Some popup surfaces may need small adapter structs to bridge existing options into `rat-chrome` primitives. Keep adapters local and pure.
- Exact rendered cells may change if duplicated implementations had inconsistent behavior. Such changes must be intentional and reflected in regression expectations.
