## Why

The fixture parity baseline now exists in `ratcore`, but users only see it in docs. Rats should make cross-renderer fixture coverage visible inside the showcases so maintainers can spot shared coverage, renderer gaps, documentation targets, and snapshot evidence status without reading lifecycle files.

## What Changes

- Add a `Parity` showcase surface to Subwayrat and Meteorite.
- Build the visible rows from shared pure data so both renderers describe the same fixture IDs, families, renderer support, docs targets, evidence status, and unsupported reasons.
- Keep rendering shells thin: `ratcore` owns the deterministic parity summary while each showcase owns presentation.
- Add positive tests that the parity surface is discoverable and contains shared fixtures, plus negative tests that invalid parity rows report diagnostics.

## Impact

- **Files**: `ratcore` shared parity sample/summary helpers, `rat-showcase`, `met-showcase`, docs.
- **Testing**: ratcore parity tests and showcase discoverability/summary tests.
