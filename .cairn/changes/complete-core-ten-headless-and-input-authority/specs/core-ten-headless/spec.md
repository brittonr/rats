# Core Ten Headless Specification Delta

## Purpose

Completes the shared headless component set: ten families declared against the headless contract checklist, each with a byte-identical cross-stack conformance kit and thin TEA adapters.

## ADDED Requirements

### Requirement: Core 10 family declarations

r[core_ten_headless.family_registry] `ratcore::headless_components` MUST declare exactly the Core 10 families (Tabs; Dialog/Sheet; Menu/ContextMenu/Popover; Listbox/Select/Combobox; CommandPalette; Tree; Virtualized Table/DataGrid; Docking/SplitPane; Notifications/ActivityCenter; Date/Time/Validated Inputs), each passing the eight-point contract checklist and naming its owner module, without moving `command_palette`, `docking`, `notification_activity_center`, `viewport`, or `validated_values`.

#### Scenario: An incomplete declaration fails closed

r[core_ten_headless.family_registry.scenario]
- GIVEN a Docking/SplitPane declaration missing its diagnostics or capability list
- WHEN checklist validation runs
- THEN it MUST fail naming the family and the missing checklist item.

### Requirement: Cross-stack conformance kit

r[core_ten_headless.conformance_kit] Every Core 10 family MUST have a canonical keyboard, pointer, and invalid-input script, a checked adapter receipt, and Subwayrat, Meteorite, and Iced adapters that reproduce that receipt byte for byte; malformed, stale, hidden, and disabled input MUST return the shared diagnostic and preserve accepted state.

#### Scenario: Command palette receipts match across stacks

r[core_ten_headless.conformance_kit.scenario]
- GIVEN the canonical CommandPalette script
- WHEN the Subwayrat, Meteorite, and Iced adapters run it
- THEN all three receipts MUST equal the checked receipt byte for byte, and a disabled-action activation MUST return `DisabledAction` with state unchanged.

### Requirement: Thin family-specific adapters

r[core_ten_headless.thin_adapters] Each adapter MUST delegate construction, reduction, projection, semantics, and diagnostics to its Ratcore family, MUST convert only normalized input to the family message and only the shared projection to framework output, MUST keep caller-owned commits and generations, and no universal widget, component, reducer, or runtime trait MUST be introduced.

#### Scenario: An adapter that recomputes selection is rejected

r[core_ten_headless.thin_adapters.scenario]
- GIVEN a probe adapter that computes the next Listbox selection itself
- WHEN `cargo xtask check headless-components` runs
- THEN it MUST fail naming the adapter and the recomputed behavior.

### Requirement: Mounted conformance where runtimes exist

r[core_ten_headless.mounted] Each Core 10 family MUST have mounted receipts for the Subwayrat PTY runtime, the Meteorite exact-Chromium runtime, and Iced offscreen capture, bound to exact target, and a family without a mounted receipt on a stack MUST stay non-complete on that stack.

#### Scenario: Semantic receipts do not stand in for mounted ones

r[core_ten_headless.mounted.scenario]
- GIVEN a Tree family with adapter receipts but no Meteorite mounted receipt
- WHEN renderer parity is published
- THEN the Meteorite Tree cell MUST be `partial` with a next action and MUST NOT be `complete`.

### Requirement: Iced virtualized projection

r[core_ten_headless.iced_virtualized] Iced MUST materialize virtualized table rows through `ratcore::viewport` using Iced-owned row measurements and MUST produce an Iced scroll receipt for an `iced-showcase` table fixture, and the Iced `collections.virtualized-projection` cell MUST cite that receipt without claiming exact-window parity with other renderers.

#### Scenario: Iced scrolls a large table by materialized window

r[core_ten_headless.iced_virtualized.scenario]
- GIVEN a 100,000-row table fixture in `iced-showcase`
- WHEN the offscreen harness scrolls by measured pages to the end and back
- THEN only rows in the materialized window MUST be built, stable row IDs MUST be preserved, and the receipt MUST record collection and measurement generations.
