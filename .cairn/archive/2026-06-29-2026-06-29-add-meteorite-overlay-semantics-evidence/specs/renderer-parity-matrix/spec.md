# Renderer Parity Matrix Specification Delta

## Purpose

Extends renderer parity evidence for the `chrome.overlay.shell` row with explicit Meteorite overlay semantics classification.

## Requirements

### Requirement: Overlay semantics parity evidence
r[renderer_parity_matrix.overlay_semantics_evidence] The system SHALL back the `chrome.overlay.shell` renderer parity row with Meteorite overlay semantics evidence that distinguishes shared chrome-frame coverage from intentional web-native or renderer-owned overlay behavior.

#### Scenario: Overlay row cites semantic evidence
r[renderer_parity_matrix.overlay_semantics_evidence.scenario]
- GIVEN Meteorite has both shared desktop chrome frames and browser-native overlay primitives
- WHEN the renderer parity matrix describes `chrome.overlay.shell`
- THEN the Meteorite status and evidence cite the overlay semantics matrix instead of implying pixel-identical rendering or forced migration of every overlay primitive.
