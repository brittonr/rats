## Why

Rats has many components, but documentation and visual regression evidence can drift from real examples. `rat-typst` can already serialize terminal buffers into Typst documents, and Meteorite can render web component examples. A unified snapshot-doc flow would turn shared fixtures into reviewed docs and stable visual evidence.

## What Changes

- Add a docs generator that renders fixture-backed TUI and Meteorite examples into component pages.
- Use BLAKE3 hashes for generated snapshot artifacts and manifests.
- Include state tables, keyboard controls, edge cases, and code snippets next to real rendered examples.
- Add positive and negative checks for stale snapshots, missing fixtures, unsupported renderers, and changed component output.

## Impact

- **Files**: docs generator, snapshot manifests, `rat-typst` integration, showcase fixture integration, generated docs.
- **Testing**: snapshot freshness checks, fixture coverage checks, positive and negative doc generation tests.
