# Terminal Ide Kit Specification Delta

## Purpose

Adds the first narrow Subwayrat showcase slice for the terminal IDE kit.

## Requirements

### Requirement: Thin terminal IDE showcase shell
r[terminal_ide_kit.showcase.thin_shell] The system SHOULD expose a `Terminal IDE` showcase tab that renders a deterministic sample shell from `ratcore::terminal_ide_kit`, including navigation, main content, auxiliary preview, command metadata, diagnostics, and status regions.

#### Scenario: Showcase tab displays integrated shell
r[terminal_ide_kit.showcase.thin_shell.scenario]
- GIVEN the Subwayrat showcase renders the `Terminal IDE` tab
- WHEN the sample shell model is built from complete adapters and shared actions
- THEN the tab displays the integrated terminal IDE shell using reusable Rats components without owning application data.
