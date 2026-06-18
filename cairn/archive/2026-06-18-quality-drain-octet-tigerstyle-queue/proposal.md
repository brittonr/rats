## Why

Recent work drained Octet findings from several focused crates, but the remaining cleanup is still easy to treat as an ad hoc lint pass. The workspace needs a repeatable quality-drain pattern that records baseline failures, preserves behavior, and proves each crate with positive and negative tests before moving to the next package.

## What Changes

- Define a workspace validation expectation for Octet/TigerStyle quality drains.
- Track each drain with package-scoped baseline evidence, findings addressed, test coverage, and remaining blockers.
- Prefer functional-core extraction and explicit constants over lint suppression or broad formatting churn.

## Impact

- **Files**: `docs/workspace-validation.md`, `README.md`, crate source/tests for each drained package, root validation/config files as needed, `cairn/specs/workspace-validation/spec.md`.
- **Testing**: baseline failing quality check for each selected package, package-scoped post-change checks, positive and negative tests for changed logic, and Cairn validation/gates.
