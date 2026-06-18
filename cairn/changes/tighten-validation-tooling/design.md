## Context

A previous workspace-validation change introduced a root wrapper and focused quality gates. This change is the tooling polish pass: keep the wrapper boring, make supported profiles discoverable, and ensure failures cannot be mistaken for successful validation.

## Decisions

### Named profiles over hidden commands

**Choice:** Expose validation profiles with stable names and documented command expansions.

**Rationale:** Contributors can ask for `ratcore`, showcase, metadata, formatting, or quality checks without reverse-engineering shell branches.

### Diagnostics are part of the contract

**Choice:** Treat unsupported profile names, missing prerequisites, and known blocked commands as testable failure modes.

**Rationale:** A loud failure is safer than a skipped check that appears green.

### Evidence stays concise

**Choice:** Record command, profile, package, result, and blocker fields rather than full logs unless a blocker needs more detail.

**Rationale:** Evidence should be easy to cite in Cairn tasks and docs without turning validation notes into a log dump.

## Risks / Trade-offs

- More profiles can make the wrapper harder to maintain. Keep profile definitions centralized and documented.
- Receipts can become stale if scripts change output shape. Validate the receipt shape or keep it intentionally simple.
