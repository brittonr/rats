# Theme Tokens Specification Delta

## Purpose

Names the Iced theme projection without the experimental pilot framing.

## MODIFIED Requirements

### Requirement: Iced semantic theme export

r[theme_tokens.iced_projection] The Iced projection SHALL project shared semantic color, emphasis, spacing, border, variant, focus, disabled, warning, danger, and success roles into Iced-owned style values without exposing Iced types from Ratcore.

#### Scenario: Iced theme preview preserves semantics

r[theme_tokens.iced_projection.scenario]
- GIVEN a fresh built-in theme token set
- WHEN the Iced `theme.tokens` preview is built
- THEN equivalent semantic role and component-state identities MUST be visible through renderer-appropriate styles, while malformed, missing, unsupported, or stale token input fails with deterministic diagnostics before rendering.
