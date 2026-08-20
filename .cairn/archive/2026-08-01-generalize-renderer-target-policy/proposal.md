## Why

Rats now has several renderer concepts at different levels: Subwayrat and Meteorite component families, Subwayrat terminal and Ratzilla runtime targets, Meteorite DOM, and snapshot adapters such as `subwayrat-typst`. The shared catalog and general parity validators still encode a two-family world directly: `ShowcaseRenderer` has only Subwayrat and Meteorite variants, fixture coverage is classified as TUI-only or Meteorite-only, and general parity validation requires two literal labels. Snapshot validation separately hardcodes two evidence adapters, while specialized mouse and embedding matrices own other fixed renderer columns.

Adding an Iced native target directly to those lists would make the immediate feature compile, but it would repeat the same schema migration for every later target and could let experimental evidence accidentally satisfy maintained parity. Rats needs a typed, policy-driven renderer registry before onboarding another renderer.

## What Changes

- Inventory renderer family, runtime target, and evidence-adapter labels and classify every hardcoded required-renderer list by its actual scope.
- Introduce distinct renderer-family, renderer-target, and evidence-adapter identities plus a renderer registry that records parent relationships and lifecycle state.
- Replace two-renderer assumptions in generic feature parity, showcase fixture coverage, and snapshot evidence mapping with explicit validation scopes supplied by the registry.
- Preserve built-in compatibility wrappers whose default scope still requires Subwayrat and Meteorite and maps them to the current snapshot adapters.
- Keep specialized Ratzilla embedding, browser, full-mouse, and platform matrices explicit; they adopt the common identities but do not automatically acquire every registered target.
- Distinguish experimental targets from maintained targets so pilot evidence is visible without changing the completion meaning of existing global parity rows.
- Add positive and negative tests for duplicate, unknown, missing, mis-parented, retired, and out-of-scope renderer declarations.

## Out of Scope

- Adding Iced or any other renderer dependency or application shell; `pilot-iced-native-renderer` owns that work.
- Renaming existing public renderer labels, artifact paths, generated document paths, or changing accepted snapshot bytes merely to introduce the registry.
- Building a dynamic plugin system, loading renderer definitions from the filesystem, or allowing arbitrary unvalidated strings to become renderer identities.
- Forcing specialized matrices to include irrelevant renderer targets.
- Defining one universal renderer/widget trait or moving renderer event loops, buffers, DOM nodes, windows, graphics devices, or component lifecycle into Ratcore.

## Impact

- **Files**: Ratcore catalog, renderer parity/capability models, snapshot manifest validation, related docs and generated projections, renderer-parity/fixture/snapshot specifications, and focused tests.
- **API compatibility**: generic source-of-truth coverage becomes ordered renderer cells under an explicit scope; existing two-family summaries may remain as compatibility projections while callers migrate.
- **Dependencies**: no Ratatui, Dioxus, Iced, windowing, graphics, async-runtime, or I/O dependency enters Ratcore.
- **Testing**: registry and scope validation, legacy-scope compatibility, malformed relationship and lifecycle cases, fixture/parity/snapshot regressions, generated artifact hash stability, focused Ratcore checks, and Cairn gates.
- **Coordination**: consume the semantic-identifier policy where applicable without blocking on unrelated identity domains; the Iced pilot depends on this change and must use an experimental scope.