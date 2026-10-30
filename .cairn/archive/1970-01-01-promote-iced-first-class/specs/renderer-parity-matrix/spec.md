# Renderer Parity Matrix Specification Delta

## Purpose

Replaces the experimental pilot matrix with Iced cells in the default parity scope.

## MODIFIED Requirements

### Requirement: Iced parity cells

r[renderer_parity_matrix.iced_pilot_rows] The renderer parity evidence MUST publish an Iced cell for every general parity row after the Subwayrat and Meteorite cells, and an Iced capability matrix for the selected theme, chrome, dialog, workspace, input, replay, visual, and accessibility capabilities, including target and platform status, evidence roles, unsupported or untested reasons, diagnostics coverage, and next action.

#### Scenario: Iced evidence does not imply parity it lacks

r[renderer_parity_matrix.iced_pilot_rows.scenario]
- GIVEN an Iced capability has compile, replay, semantic projection, native-smoke, visual, partial, missing, or unsupported status
- WHEN renderer parity is published
- THEN each Iced status and evidence role MUST stay visible beside the Subwayrat and Meteorite cells, a Windows, macOS, or Wayland path without a direct receipt MUST stay missing, and no Iced status MAY change a Subwayrat or Meteorite cell or claim full Iced component parity.
