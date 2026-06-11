## Why

Subwayrat has many pieces needed for an IDE-like terminal app: trees, command palettes, leader keys, diff viewer, markdown rendering, nodegraph, spreadsheet, streaming output, chrome, keymaps, and scroll-tiled layout. Application authors still need to discover and wire those pieces manually. A Terminal IDE kit would provide an opinionated app shell and integration examples.

## What Changes

- Add a `rat-ide` style package or showcase module that composes existing Subwayrat crates into a batteries-included terminal IDE shell.
- Provide default action registry, keymap, command palette, chrome layout, sidebar tree, editor/content area, diff panel, markdown preview, and status bar integration.
- Keep the kit as composition glue over existing crates rather than moving core widget logic.
- Include positive and negative integration tests for startup, missing panels, disabled actions, and layout restore failures.

## Impact

- **Files**: new Subwayrat integration crate or showcase module, action/keymap defaults, docs, examples.
- **Testing**: integration smoke tests and replay fixtures for common IDE workflows.
