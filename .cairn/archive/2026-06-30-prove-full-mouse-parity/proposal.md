## Why

Full mouse support cannot be claimed from implementation alone. We need deterministic evidence that shared mouse events, renderer adapters, widget surfaces, docking interactions, and negative diagnostics behave consistently across Subwayrat terminal, Subwayrat Ratzilla web, and Meteorite DOM paths.

The existing docs record partial support and selected smoke coverage. This change adds the replay, parity, and validation evidence needed to make the support claim observable and regression-tested.

## What Changes

- Add renderer-neutral replay fixtures for mouse interactions: click, double-click, context/nonprimary, hover, wheel, drag/capture/release/cancel, selection modifiers, out-of-bounds, disabled, stale, and unsupported cases.
- Publish a full mouse support parity matrix covering shared event taxonomy, each renderer adapter, each high-interaction surface, diagnostics, smoke tests, and remaining unsupported capabilities.
- Extend browser and terminal smoke validation to dispatch representative mouse event sequences and assert shared route outcomes or documented diagnostics.
- Update desktop shell capability docs so “full mouse support” is tied to evidence rows instead of informal status.

## Impact

- **Files**: replay fixtures and generated snapshot evidence under `docs/` or existing fixture directories, renderer parity matrix docs/data, `docs/desktop-shell-capabilities.md`, workspace validation docs, smoke runners, and synced Cairn specs.
- **Testing**: deterministic replay positive/negative suites, adapter parity tests, headless browser smoke, terminal/native smoke where practical, ratcore pointer/docking tests, and validation gates.
