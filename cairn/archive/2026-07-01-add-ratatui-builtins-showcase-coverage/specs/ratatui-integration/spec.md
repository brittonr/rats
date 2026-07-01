# Ratatui Integration Specification Delta

## Purpose

Adds first-class coverage decisions and showcase evidence for Ratatui built-in widgets so Subwayrat avoids unnecessary reimplementation while documenting value-added wrapper opportunities.

## Requirements

### Requirement: Ratatui built-in widget coverage
r[ratatui_integration.builtin_widget_coverage] The system SHOULD classify and, where useful, demonstrate Ratatui built-in widget families including data visualization, canvas shapes, calendar display, block decoration, clear/fill primitives, scrollbars, gauges, sparklines, tables/lists/tabs as pass-through comparison points, and Ratatui branding widgets.

#### Scenario: Built-in widgets are discoverable in showcase evidence
r[ratatui_integration.builtin_widget_coverage.scenario]
- GIVEN selected Ratatui built-ins for charts, gauges, canvas, calendar, decoration, scrolling, progress, and branding
- WHEN the coverage matrix or showcase is opened
- THEN each selected family has deterministic evidence showing whether Rats uses it directly, wraps it with additional behavior, demonstrates it for comparison, or intentionally leaves it unsupported.

#### Scenario: Built-in widget edge states fail safely
r[ratatui_integration.builtin_widget_coverage.validation]
- GIVEN empty datasets, invalid chart ranges, tiny render areas, missing labels, unsupported widget features, or built-ins that should remain pass-through only
- WHEN showcase or wrapper validation runs
- THEN the system renders a safe fallback, records an unsupported reason, or emits a deterministic diagnostic without panicking or mutating application-owned state.
