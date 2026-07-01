## Why

Ratatui provides built-in widgets for data visualization, gauges, canvas drawing, calendar display, block decoration, filling/clearing areas, scrollbars, and Ratatui branding. The Rats workspace has many higher-level domain widgets, but it does not clearly show which Ratatui built-ins should be used directly, which ones deserve Subwayrat wrappers, and which ones need showcase evidence only.

Without coverage, consumers may miss useful built-ins or ask Subwayrat to reimplement primitives that Ratatui already owns. A showcase and decision matrix can make the existing Ratatui surface discoverable while keeping wrapper work focused on value-added behavior.

## What Changes

- Add Ratatui built-in widget coverage to the Ratatui coverage matrix and `rat-showcase` where useful.
- Demonstrate or classify `BarChart`, `Chart`, `Sparkline`, `Gauge`, `LineGauge`, `Canvas`, calendar `Monthly`, `Block` decoration, `Clear`, `Fill`, `Scrollbar`, `RatatuiLogo`, and `RatatuiMascot` families.
- Add wrapper decisions for built-ins that Subwayrat should extend with shared state, theme, or domain behavior.
- Add positive and negative tests or documented evidence for tiny areas, empty data, invalid ranges, and unsupported built-ins.

## Impact

- **Files**: `subwayrat/crates/rat-showcase/*`, optional new `rat-widgets` examples or wrappers, `docs/ratatui-coverage.md`, `docs/showcase-fixture-coverage.md` if fixture rows are added, and this Cairn delta under `ratatui-integration`.
- **Testing**: focused `rat-showcase` check, render/snapshot tests for any new wrappers, positive/negative built-in demo state tests, docs evidence checks, and Cairn validation/gates when available.
