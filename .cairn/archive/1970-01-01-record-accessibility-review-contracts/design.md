## Context

The behavior is already implemented and tested in commits `4b19b98`, `b4ee5c8`, `9dce27c`, `614570c`, `d74bc46`, `4e3313e`, `2db7c98`, and `58d0040`. This change records the contracts those commits established so future work cannot silently regress them. The specs use ADDED requirements with new identifiers; no existing requirement text is rewritten.

## Decisions

### Decision: Record contracts in the owning capabilities

**Choice:** Add each requirement to the existing capability that owns the behavior (`notification-activity-center`, `headless-component-contracts`, `spreadsheet-interaction-model`, `theme-tokens`, `animation-runtime`, `focus-accessibility`) instead of creating a new umbrella capability.

**Rationale:** The behavior belongs to those domains. A separate "accessibility fixes" capability would duplicate ownership and make future changes cross two specs.

### Decision: Requirements name observable facts, not implementation files

**Choice:** Each requirement states the projection or observation contract and its scenario; file paths and test names stay in this change and the docs.

**Rationale:** Requirements survive refactors; the implementation slice did move code (for example `rat-spreadsheet` gained a semantics module).

### Decision: Leave platform gaps explicit

**Choice:** Motion requirements name shell observations without claiming a terminal API or a Ratzilla source; tooltip requirements keep pointer-onto-content behavior with the pinned primitive.

**Rationale:** The alternatives would require a fake source or a local copy of the primitive, both larger than this recording change.

## Risks / Trade-offs

- The new requirements add spec surface without new runtime work; they are satisfied by the cited commits and tests.
- The browser-mounted dialog proof (issue #5) is intentionally absent, so `focus_accessibility.traversal` keeps its current claim boundary.
- The density mapping is recorded in Rust even though the authored metrics remain logical steps; a future generator change can move the constants into generated data without changing the requirement.
