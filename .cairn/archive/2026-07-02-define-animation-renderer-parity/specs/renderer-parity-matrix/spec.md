# Renderer Parity Matrix Specification Delta

## Purpose

Adds animation and effects parity rows so terminal-only TachyonFX adoption remains visible as a Subwayrat implementation detail while the long-term roadmap tracks shared logical animation semantics for Meteorite parity.

## Requirements

### Requirement: Animation parity matrix rows
r[renderer_parity_matrix.animation_rows] The system MUST publish renderer parity matrix rows for animation and effects capabilities, including stable feature ID, feature family, shared core owner, Subwayrat status, Meteorite status, TachyonFX or CSS/Dioxus adapter evidence, divergence reason, diagnostics coverage, and next action.

#### Scenario: Animation gap has an explicit next action
r[renderer_parity_matrix.animation_rows.scenario]
- GIVEN a terminal animation exists through TachyonFX, a web animation exists through Meteorite CSS/Dioxus, or shared animation semantics are missing
- WHEN the renderer parity matrix is authored
- THEN the animation row names the shared-core owner, renderer statuses, evidence, divergence reason, diagnostics coverage, and next action instead of implying pixel-identical behavior or hiding a renderer-only implementation.

#### Scenario: Incomplete animation row fails validation
r[renderer_parity_matrix.animation_rows.validation]
- GIVEN an animation parity row marks a renderer complete without evidence, marks a renderer divergent without a reason, omits the shared-core owner, or lacks a next action for a gap
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID, renderer label, missing field, and invalid status relationship.
