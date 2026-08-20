# Docking Layout Specification Delta

## Purpose

Extends `docking-layout` with reusable desktop window and panel shell primitives that frame caller-owned content.

## Requirements

### Requirement: Window and panel shell model
r[docking_layout.window_panel_shell_model] The system MUST provide a renderer-neutral shell model for framed panels and floating windows with stable panel IDs, title/header metadata, active state, z-order, visibility, declarative control buttons, client content slots, and deterministic diagnostics.

#### Scenario: Invalid shell state fails closed
r[docking_layout.window_panel_shell_model.scenario]
- GIVEN shell state contains duplicate panel IDs, a stale focused panel, an empty required title, a hidden active panel, or a control without an action target
- WHEN the shell model is validated
- THEN it reports deterministic diagnostics and preserves a safe renderable shell without panicking or mutating docking state.

### Requirement: Window and panel shell geometry
r[docking_layout.window_panel_shell_geometry] The system MUST compute header, border, control, resize-affordance, body, and client content regions through pure deterministic helpers using explicit container dimensions and shell options.

#### Scenario: Tiny frame exposes safe client region
r[docking_layout.window_panel_shell_geometry.scenario]
- GIVEN a viewport is too small for the preferred window frame, header controls, or border spacing
- WHEN shell geometry is computed
- THEN regions are clamped, elided, or marked unavailable with deterministic diagnostics and without underflow or overlapping client rectangles.

### Requirement: Window and panel shell adapters
r[docking_layout.window_panel_shell_adapters] The system SHALL provide Meteorite and Subwayrat adapters that render the shared shell model around caller-owned panel content while leaving pointer routing, application state mutation, and process ownership outside the shell renderer.

#### Scenario: Renderers share shell semantics
r[docking_layout.window_panel_shell_adapters.scenario]
- GIVEN equivalent shell models are projected into Meteorite and Subwayrat
- WHEN each renderer draws active, inactive, floating, disabled-control, and diagnostic panel states
- THEN both expose the same panel IDs, titles, active state, control action IDs, diagnostics, and caller-owned client content slots even though visual styling differs.
