# Subwayrat Web Renderer Specification Delta

## Purpose

Adds web-renderer mouse smoke evidence for the full mouse support claim.

## Requirements

### Requirement: Mouse smoke evidence
r[subwayrat_web_renderer.mouse_smoke_evidence] The Subwayrat web renderer SHOULD publish maintained smoke evidence for representative mouse event sequences, including click, double-click, movement or hover, context or nonprimary action, wheel or unsupported-wheel diagnostic, drag or capture, release, cancel, and unsupported event diagnostics.

#### Scenario: Browser smoke proves shared route outcomes
r[subwayrat_web_renderer.mouse_smoke_evidence.scenario]
- GIVEN the Ratzilla web showcase is built with checked-in assets and a maintained browser or fallback smoke runner is available
- WHEN the smoke runner dispatches representative mouse events over known hit regions
- THEN it records shared route outcomes or deterministic diagnostics for each event class and does not mark unsupported backend capabilities as passed.
