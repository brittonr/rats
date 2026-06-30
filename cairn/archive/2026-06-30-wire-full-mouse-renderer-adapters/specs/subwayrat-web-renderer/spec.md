# Subwayrat Web Renderer Specification Delta

## Purpose

Expands the Ratzilla web showcase input boundary from minimal click mapping to full shared mouse adapter coverage.

## Requirements

### Requirement: Full mouse input adapters
r[subwayrat_web_renderer.full_mouse_input_adapters] The Ratzilla web renderer SHALL use shared mouse input adapter outcomes for supported click, double-click, movement, enter, exit, nonprimary button, context-like, and diagnostic paths, and SHALL keep backend-missing or unsupported mouse features visible in web-renderer evidence.

#### Scenario: Web mouse events update through shared outcomes
r[subwayrat_web_renderer.full_mouse_input_adapters.scenario]
- GIVEN the Ratzilla web showcase receives supported mouse events over rendered Subwayrat hit regions
- WHEN the web shell normalizes the events
- THEN state updates flow through shared pointer route outcomes rather than hard-coded primary-button-only action IDs.

#### Scenario: Missing web mouse event support is not marked complete
r[subwayrat_web_renderer.full_mouse_input_adapters.unsupported]
- GIVEN Ratzilla or the selected browser backend does not expose a mouse capability needed by the full support matrix
- WHEN web-renderer evidence is generated
- THEN the evidence names the unsupported capability, affected surface, and next action instead of marking the web renderer as fully supported.
