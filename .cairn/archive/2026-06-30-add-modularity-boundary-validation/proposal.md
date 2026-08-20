## Why

Modularization work can make code easier to maintain, but only if the new seams stay honest: pure cores remain pure, imperative shells stay thin, public imports remain stable, and negative routes fail deterministically. The workspace has validation wrappers and quality evidence, but it does not yet have a named modularity boundary profile for reviewing these refactors consistently.

## What Changes

- Add a documented modularity boundary validation profile for refactors that split large files or extract shared contracts.
- Record evidence for functional-core / imperative-shell boundaries: pure modules avoid I/O and renderer dependencies; shell modules own terminal/browser/filesystem/process integration.
- Require positive and negative tests for extracted reducers, layout helpers, route dispatch, adapters, and invalid/malformed inputs.
- Track large-file/module hotspots so future modularity work can be selected by evidence instead of intuition.

## Impact

- **Files**: workspace validation docs, `tools/check-workspace.sh` if a profile is automated, module hotspot inventory docs, affected crate tests, and Cairn specs.
- **Testing**: validation wrapper profile tests if automated, ratcore/chrome/showcase focused checks, positive and negative modularity seam tests, and Cairn validation/gates.
