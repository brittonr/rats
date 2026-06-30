## ADDED Requirements

### Requirement: Ratzilla mouse modifier extraction
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction] The Ratzilla web shell SHALL extract every mouse modifier field exposed by the selected Ratzilla backend into shared `PointerModifiers`, and SHALL record unavailable modifier fields as explicit backend limitations in web-renderer evidence.

#### Scenario: Exposed mouse modifiers reach Ratcore
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction.scenario]
- GIVEN a Ratzilla mouse event reports control, alt, or shift as active
- WHEN the web shell adapts the event into a shared pointer input
- THEN the normalized pointer event and web input outcome preserve those active modifiers without hard-coding a primary-button-only action.

#### Scenario: Missing meta modifier remains visible
r[subwayrat_web_renderer.ratzilla_mouse_modifier_extraction.meta_unavailable]
- GIVEN the selected Ratzilla event type does not expose mouse meta-key state
- WHEN web-renderer evidence is recorded
- THEN the evidence names meta-key extraction as a backend limitation instead of marking meta selection parity as complete.
