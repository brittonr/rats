# Renderer Parity Matrix Specification Delta

## Purpose

Adds truthful experimental Iced native pilot rows without changing maintained Subwayrat/Meteorite completion claims.

## ADDED Requirements

### Requirement: Iced pilot parity rows

r[renderer_parity_matrix.iced_pilot_rows] The renderer parity evidence MUST publish an experimental `iced-native` pilot matrix for the selected theme, chrome, workspace, input, and replay capabilities, including target/platform status, evidence roles, unsupported or untested reasons, diagnostics coverage, and next action.

#### Scenario: Pilot evidence does not imply global parity

r[renderer_parity_matrix.iced_pilot_rows.scenario]
- GIVEN an Iced pilot capability has compile, replay, semantic projection, native-smoke, partial, or unsupported status
- WHEN renderer parity is published
- THEN the Iced status and evidence role MUST remain visible in the experimental scope and MUST NOT change a maintained global row or claim full Iced component parity.