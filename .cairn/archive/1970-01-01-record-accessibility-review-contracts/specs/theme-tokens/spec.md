# Theme Tokens Specification Delta

## ADDED Requirements

### Requirement: Large-text contrast tier

r[theme_tokens.large_text_floor] The contrast model SHALL expose a separate 3:1 large-text floor in addition to the 4.5:1 normal-text floor. A caller SHALL select the tier explicitly; body and muted body text SHALL keep the 4.5:1 floor. The large tier SHALL apply the same unrounded sRGB comparison as the existing floors.

#### Scenario: A ratio between the tiers is legal only as large text

r[theme_tokens.large_text_floor.scenario]
- GIVEN an authored authored pair whose unrounded ratio is at least 3:1 and below 4.5:1
- WHEN it is checked at the large-text tier
- THEN it MUST pass
- AND when the same pair is checked at the normal-text tier it MUST fail
- AND an ANSI, indexed, reset, or forced-platform source MUST stay `Unverified`

### Requirement: Density renderer units

r[theme_tokens.density_renderer_units] Density profiles SHALL project their logical minimum target into renderer units: eight CSS pixels per logical step for Meteorite and Iced, and the step count as terminal cells. The projection SHALL expose whether the WCAG 2.5.8 24x24 CSS-pixel floor is met and whether the spacing exception applies. The terminal renderer SHALL always use the spacing exception rather than claim a pixel measurement.

#### Scenario: Comfortable and touch meet the pixel floor

r[theme_tokens.density_renderer_units.scenario]
- GIVEN the compact, comfortable, and touch density profiles
- WHEN their minimum targets are projected for pointer renderers
- THEN comfortable (24 px) and touch (32 px) MUST meet the 24 px floor
- AND compact (16 px) MUST report the spacing exception
- AND every terminal projection MUST stay a cell count and report the spacing exception
- AND Apple's 44 pt phone target MUST NOT be claimed for the terminal
