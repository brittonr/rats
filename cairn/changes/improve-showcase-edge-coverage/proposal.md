## Why

The showcases are the fastest way to see how shared component ideas behave, but demos can overrepresent happy paths. Coverage should make edge states visible too: empty data, invalid input, disabled actions, oversized content, unsupported renderer capabilities, and expected diagnostics. That makes showcases useful as regression evidence rather than just visual examples.

## What Changes

- Extend showcase fixture expectations with edge-case state coverage and diagnostic metadata.
- Add representative positive and negative showcase/demo states for selected high-value components.
- Record smoke evidence that both `rat-showcase` and `met-showcase` handle edge states intentionally instead of silently omitting them.

## Impact

- **Files**: shared fixture data, `rat-showcase`, `met-showcase`, `docs/showcase-fixtures.md` or related docs, `cairn/specs/showcase-fixtures/spec.md`.
- **Testing**: fixture validation, positive showcase states, negative malformed/unsupported states, and focused showcase package checks.
