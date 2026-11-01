# Focus Accessibility Specification Delta

## ADDED Requirements

### Requirement: Tooltip contract

r[focus_accessibility.tooltip_contract] A tooltip SHALL expose `role="tooltip"` on its content and SHALL describe its trigger with `aria-describedby`. Escape SHALL dismiss it while focus stays on the trigger. A tooltip SHALL NOT be the only accessible name of a control: an icon-only trigger SHALL carry its own label or accessible name, and the tooltip SHALL add description only.

#### Scenario: Trigger keeps its name and references the tooltip

r[focus_accessibility.tooltip_contract.scenario]
- GIVEN an icon trigger with an accessible name and a tooltip
- WHEN the tooltip renders open
- THEN the trigger MUST publish `aria-describedby` for the tooltip content
- AND the trigger's own accessible name MUST remain present
- AND Escape MUST dismiss the tooltip without moving focus
- AND pointer movement onto tooltip content remains owned by the pinned primitive and is not claimed as a hover bridge
