# Ratatui Integration Specification Delta

## Purpose

Aligns Subwayrat custom widgets with Ratatui's reference-based widget implementation pattern while preserving compatibility methods and renderer-neutral pure cores.

## Requirements

### Requirement: Reference-based Ratatui widget implementations
r[ratatui_integration.reference_widget_impls] The system SHOULD implement Ratatui `Widget` or `StatefulWidget` for references to new or refactored Subwayrat widget types when state ownership allows reuse without consuming the widget, while keeping existing public render methods as compatibility shells unless a separate API change removes them.

#### Scenario: Widget reference renders repeatedly
r[ratatui_integration.reference_widget_impls.scenario]
- GIVEN a Subwayrat widget with immutable configuration and external application state where applicable
- WHEN the same widget reference is rendered across multiple frames or buffers
- THEN rendering succeeds without consuming the widget, preserves external state, and produces the same output as the compatibility render path.

#### Scenario: Invalid reference render fails safely
r[ratatui_integration.reference_widget_impls.validation]
- GIVEN zero-area geometry, invalid model state, stale selection, hidden widget state, disabled interaction state, or unsupported overlay composition
- WHEN the reference-based render path is invoked
- THEN it returns a deterministic no-op, fallback, or diagnostic without panicking, mutating accepted model state incorrectly, or requiring terminal backend access.
