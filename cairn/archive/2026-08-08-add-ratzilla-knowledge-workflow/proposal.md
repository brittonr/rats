## Why

The Meteorite browser showcase supports `knowledge.workflow`. The Ratzilla browser showcase supports only dialog, chrome, and theme fixtures.

Subwayrat has knowledge components, but none implements the same read-only Ratcore knowledge contract. This gap weakens the browser story and hides Rats' cross-renderer advantage.

## What Changes

- Add a Subwayrat read-only knowledge-workflow adapter over `ratcore::knowledge_kit`.
- Keep graph layout, terminal geometry, hit regions, and Ratatui rendering in the Subwayrat adapter.
- Add keyboard and pointer navigation that emits typed knowledge intents.
- Render capture, outline, tags, backlinks, agenda, markdown, search, and graph summary states from shared fixture data.
- Admit `knowledge.workflow` to the Ratzilla functional fixture registry.
- Add native Ratatui buffer and exact mounted Chromium render and interaction evidence.
- Add empty, narrow, stale, disabled, missing-target, and malformed fixture cases.
- Update browser portal and renderer parity evidence without claiming whole-Subwayrat browser parity.

## Out of Scope

- Sharing paint geometry, SVG paths, Manhattan edges, hit maps, or a generic scene API.
- Replacing the editable `rat-nodegraph` contract.
- Filesystem writes, document mutation, URI opening, clipboard access, or other application effects.
- Native Iced, Windows, or macOS support.
- Pixel equality between Meteorite DOM and Ratzilla terminal cells.

## Impact

- **Files**: a Subwayrat knowledge adapter, Ratzilla fixture registry and shell, browser harness scenarios, portal and parity docs, and specification deltas.
- **API**: the adapter consumes shared knowledge snapshots and emits typed intents. Applications retain document and effect authority.
- **Dependencies**: no Ratatui, Ratzilla, browser, or renderer dependency enters Ratcore.
- **Testing**: pure adapter tests, terminal buffer tests, exact WASM and Chromium evidence, malformed fixtures, cleanup, and Cairn gates.
