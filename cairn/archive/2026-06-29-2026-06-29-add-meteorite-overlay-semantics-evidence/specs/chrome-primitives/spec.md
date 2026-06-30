# Chrome Primitives Specification Delta

## Purpose

Extends `chrome-primitives` with deterministic Meteorite overlay semantics evidence so shared frame parity is explicit without forcing every web overlay into the same shell.

## Requirements

### Requirement: Meteorite overlay semantics evidence
r[chrome_primitives.meteorite_overlay_semantics] The system MUST maintain deterministic evidence that classifies Meteorite overlay surfaces as shared chrome frame, web-native primitive, or renderer-owned adapter, including each surface's owner, evidence source, reason for non-shared ownership when applicable, next action, and shared chrome kind where applicable.

#### Scenario: Shared and web-native overlays are distinguished
r[chrome_primitives.meteorite_overlay_semantics.scenario]
- GIVEN a Meteorite overlay surface renders through a shared desktop chrome frame and another Meteorite overlay surface relies on browser-native overlay behavior
- WHEN overlay semantics evidence is validated
- THEN the shared surface names `OverlayFrame` or `DialogFrame` as its shared chrome kind, while the browser-native surface names its renderer-owned reason and evidence source.

### Requirement: Meteorite overlay semantics validation
r[chrome_primitives.meteorite_overlay_semantics.validation] The system MUST reject Meteorite overlay semantics evidence entries with empty surface IDs, duplicate surface IDs, empty owners, missing evidence, missing next actions, shared rows without `OverlayFrame` or `DialogFrame`, web-native or renderer-owned rows without reasons, or non-shared rows that incorrectly claim a shared chrome kind.

#### Scenario: Malformed overlay evidence fails deterministically
r[chrome_primitives.meteorite_overlay_semantics.validation.scenario]
- GIVEN a Meteorite overlay evidence entry omits its evidence source, marks a web-native primitive without a reason, or marks a shared surface with a title-bar chrome kind
- WHEN the evidence validator runs
- THEN it returns deterministic diagnostics naming the affected surface and invalid field.
