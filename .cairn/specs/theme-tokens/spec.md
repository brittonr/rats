# Theme Tokens Specification

## Purpose

Defines the `theme-tokens` capability.

## Requirements

### Requirement: Typed theme token source
r[theme_tokens.schema] The system MUST define shared Rats theme tokens with a typed Nickel contract covering semantic colors, emphasis, spacing, borders, component states, variants, and renderer mapping metadata.

#### Scenario: Preset themes satisfy the contract
r[theme_tokens.schema.scenario]
- GIVEN a built-in light, dark, or terminal-oriented theme preset
- WHEN the Nickel theme contract is evaluated
- THEN the preset validates with all required semantic roles and renderer mapping metadata present.

### Requirement: Renderer theme exports
r[theme_tokens.exports] The system SHALL export checked-in generated artifacts for ratatui style consumers and Meteorite CSS custom property consumers from the same theme token source.

#### Scenario: One theme source generates terminal and web artifacts
r[theme_tokens.exports.scenario]
- GIVEN a valid shared theme source
- WHEN the export step runs
- THEN it produces ratatui-compatible Rust data and Meteorite-compatible CSS custom properties that preserve semantic token names, variants, and state mappings.

### Requirement: Theme validation failures
r[theme_tokens.validation] The system MUST reject missing tokens, invalid color values, duplicate variant names, stale generated artifacts, and unsupported renderer mappings with deterministic diagnostics.

#### Scenario: Invalid theme fails before runtime
r[theme_tokens.validation.scenario]
- GIVEN a theme source with malformed colors, missing semantic roles, or renderer mappings that cannot be represented
- WHEN validation or export runs
- THEN the command reports deterministic issue details and does not update generated artifacts.

### Requirement: Theme showcase previews
r[theme_tokens.showcase] The system SHOULD include TUI and Meteorite showcase previews for built-in themes and custom theme examples.

#### Scenario: Showcase proves cross-renderer theme parity
r[theme_tokens.showcase.scenario]
- GIVEN a built-in or custom theme has generated artifacts
- WHEN showcase previews render representative widgets in both frontends
- THEN the previews demonstrate the same semantic roles and component states using renderer-appropriate styling.

### Requirement: Theme artifact drift guard
r[theme_tokens.drift_guard] The system MUST provide a deterministic freshness check that compares the typed theme token source, generator metadata, and checked-in renderer artifacts, failing before runtime when artifacts are missing, stale, invalid, or produced by an unsupported generator.

#### Scenario: Stale theme artifact fails validation
r[theme_tokens.drift_guard.scenario]
- GIVEN a renderer artifact was generated from an older theme token source
- WHEN theme token validation runs
- THEN validation fails with a deterministic diagnostic naming the stale artifact, renderer label, expected source identity, and actual artifact identity.

### Requirement: Theme preview matrix
r[theme_tokens.preview_matrix] The system SHOULD include fixture-backed TUI and Meteorite preview matrices for built-in themes and shared component states, including semantic colors, emphasis, variants, disabled state, focused state, and danger, warning, and success states.

#### Scenario: Preview demonstrates shared token semantics
r[theme_tokens.preview_matrix.scenario]
- GIVEN the built-in theme artifacts are fresh
- WHEN the TUI and Meteorite showcases render theme previews
- THEN each preview displays the same semantic state groups from shared fixtures while preserving renderer-owned visual presentation.

### Requirement: Adaptive source adoption
r[theme_tokens.adaptive_source_adoption] The system MUST record reviewed Material 3 and Fluent 2 source or documentation identities, terms/licenses, adapted token concepts, rejected branding/framework coupling, copied regions if any, and attribution obligations.

#### Scenario: Design-system concepts retain provenance
r[theme_tokens.adaptive_source_adoption.scenario]
- GIVEN a token name, state algorithm, table, or implementation is described as copied or adapted
- WHEN provenance is reviewed
- THEN immutable or dated source identity, applicable terms/license, copied regions and notices, and intentionally rejected platform assumptions MUST be recorded.

### Requirement: Adaptive compatibility baseline
r[theme_tokens.adaptive_baseline] The system MUST inventory existing token, density, contrast, motion, and renderer override behavior and MUST capture accepted default generated artifacts and hashes before adaptive schema migration.

#### Scenario: New schema cannot silently restyle defaults
r[theme_tokens.adaptive_baseline.scenario]
- GIVEN adaptive fields are added to the token contract
- WHEN default light/dark artifacts are regenerated
- THEN existing accepted bytes and hashes MUST remain stable through compatibility defaults or every changed output MUST be recorded as an intentional migration with fresh evidence.

### Requirement: Explicit theme preference model
r[theme_tokens.preference_model] The system MUST accept explicit bounded theme preferences for existing color-scheme selection, compact/comfortable/touch density, standard/increased/forced-platform contrast, and full/reduced motion without reading ambient renderer or operating-system state in Ratcore.

#### Scenario: Platform preference is normalized at the boundary
r[theme_tokens.preference_model.scenario]
- GIVEN a browser, terminal, or native shell observes contrast, forced-colors, density, or motion preference
- WHEN shared theme resolution is requested
- THEN the shell MUST normalize the observation into explicit validated input, and unknown, contradictory, or unsupported combinations MUST return deterministic diagnostics or declared fallback.

### Requirement: Adaptive semantic token schema
r[theme_tokens.adaptive_schema] The typed theme contract SHALL define semantic surface hierarchy/elevation intent, typography roles, density-aware control metrics, focus indicators, interaction states, unit metadata, required profile coverage, and compatibility defaults without prescribing one renderer's component recipes.

#### Scenario: Invalid adaptive theme fails before generation
r[theme_tokens.adaptive_schema.scenario]
- GIVEN a theme has missing profiles, malformed colors or units, contradictory state definitions, incomplete required mappings, cycles, or unsupported values without fallback
- WHEN validation runs
- THEN deterministic diagnostics MUST reject the theme and generated artifacts MUST remain unchanged.

### Requirement: Deterministic interaction-state precedence
r[theme_tokens.state_precedence] The system MUST define deterministic resolution or composition for base, hovered, pressed, selected, focused, invalid, and disabled semantic states.

#### Scenario: Safety and focus states are not erased
r[theme_tokens.state_precedence.scenario]
- GIVEN a component is disabled or invalid while also hovered, pressed, selected, or focused
- WHEN state tokens resolve
- THEN disabled and invalid semantics MUST remain represented according to policy, focus visibility MUST remain independently projectable where supported, and CSS/order-specific accidents MUST NOT determine the shared result.

### Requirement: Adaptive renderer exports
r[theme_tokens.adaptive_exports] The system SHALL generate checked Ratatui, Meteorite CSS, and scope-appropriate Iced mappings that classify each adaptive token family as supported, approximated with named fallback, deferred to platform, or unsupported with reason.

#### Scenario: Renderer limitation remains truthful
r[theme_tokens.adaptive_exports.scenario]
- GIVEN a terminal cannot express web elevation or a browser forced-colors mode should override authored color
- WHEN exports are built
- THEN the terminal mapping MAY use a documented emphasis/border approximation and the browser mapping MAY defer to platform values, while neither is marked as exact unsupported visual capability.

### Requirement: Existing reduced-motion bridge
r[theme_tokens.motion_bridge] Theme motion preference MUST map into the existing shared animation reduced-motion policy and MUST NOT create a second timeline, easing, completion, or effect-family decision system.

#### Scenario: Motion preference has one logical outcome
r[theme_tokens.motion_bridge.scenario]
- GIVEN reduced motion is selected through theme preferences
- WHEN an animation projection is requested
- THEN snap, shorten, simplify, or no-op behavior and logical completion MUST come from the accepted animation policy, with renderer mapping diagnostics preserved.

### Requirement: Adaptive artifact compatibility
r[theme_tokens.adaptive_compatibility] Adaptive schema and generator changes MUST preserve accepted default theme artifacts and hashes through compatibility defaults or record each intentional semantic or visual migration with regenerated evidence.

#### Scenario: Compatibility drift fails visibly
r[theme_tokens.adaptive_compatibility.scenario]
- GIVEN default Ratatui or Meteorite generated bytes differ after adaptive token work
- WHEN freshness and compatibility validation run
- THEN unexplained drift MUST fail validation, while approved changes MUST identify affected tokens, renderer output, migration reason, and new artifact hashes.

### Requirement: Adaptive preview evidence
r[theme_tokens.adaptive_previews] The system SHOULD provide fixture-backed compact, comfortable, touch, increased-contrast, forced-platform, reduced-motion, interaction-state, and malformed-profile previews with token identity, resolved preference, mapping status, diagnostics, and artifact hashes.

#### Scenario: Semantic profile parity differs from pixel parity
r[theme_tokens.adaptive_previews.scenario]
- GIVEN multiple renderers resolve the same adaptive preference
- WHEN previews are compared
- THEN semantic profile, state precedence, mapping status, and diagnostics MUST agree, while exact fonts, shadows, dimensions, colors, and effects MAY differ according to documented renderer mappings.

### Requirement: Adaptive theme boundary
r[theme_tokens.adaptive_boundary] Theme preference validation, semantic resolution, mapping metadata, and freshness checks MUST remain deterministic without reading DOM/media queries, browser globals, terminal palette state, native settings, environment variables, clocks, or renderer style objects.

#### Scenario: Adaptive resolution runs from explicit inputs
r[theme_tokens.adaptive_boundary.scenario]
- GIVEN a valid theme and explicit preference value
- WHEN Ratcore validation and semantic resolution run
- THEN output MUST be deterministic without mounting a renderer or consulting ambient platform state.

### Requirement: Adaptive theme verification
r[theme_tokens.adaptive_verification] Adaptive theming MUST have paired schema, preference, state-precedence, renderer-mapping, motion-bridge, preview, compatibility, freshness, framework-boundary, source-adoption, and focused package evidence before acceptance.

#### Scenario: Verification keeps approximation explicit
r[theme_tokens.adaptive_verification.scenario]
- GIVEN generated artifacts are fresh but a renderer approximates, defers, or cannot represent an adaptive token family
- WHEN closeout evidence is reviewed
- THEN the mapping status and reason MUST remain visible and freshness MUST NOT be treated as exact visual support.

### Requirement: Iced semantic theme export

r[theme_tokens.iced_projection] The Iced projection SHALL project shared semantic color, emphasis, spacing, border, variant, focus, disabled, warning, danger, and success roles into Iced-owned style values without exposing Iced types from Ratcore.

#### Scenario: Iced theme preview preserves semantics

r[theme_tokens.iced_projection.scenario]
- GIVEN a fresh built-in theme token set
- WHEN the Iced `theme.tokens` preview is built
- THEN equivalent semantic role and component-state identities MUST be visible through renderer-appropriate styles, while malformed, missing, unsupported, or stale token input fails with deterministic diagnostics before rendering.

### Requirement: Theme contrast role inventory

r[theme_tokens.contrast_inventory] The system MUST inventory authored RGB role pairs used for normal text, muted text, focus indicators, status indicators, backgrounds, and surfaces.

#### Scenario: Each numeric check has a declared use

r[theme_tokens.contrast_inventory.scenario]
- GIVEN a preset contains semantic color roles
- WHEN contrast pairs are selected
- THEN each pair MUST name its visual use, minimum ratio, renderer scope, evidence meaning, and unsupported host-color cases.

### Requirement: Deterministic RGB contrast model

r[theme_tokens.contrast_model] Theme validation MUST parse explicit `#RRGGBB` values, compute sRGB relative luminance, and compare unrounded contrast ratios with deterministic diagnostics.

#### Scenario: Threshold behavior is stable

r[theme_tokens.contrast_model.scenario]
- GIVEN valid, malformed, exact-threshold, and near-threshold color pairs
- WHEN validation runs repeatedly
- THEN accepted and rejected results MUST remain stable and displayed rounding MUST NOT change acceptance.

### Requirement: Semantic contrast floors

r[theme_tokens.contrast_floors] Authored RGB presets MUST meet 4.5:1 for normal or muted text on background and surface, plus 3:1 for focus and status indicators.

#### Scenario: Low-contrast token fails before generation

r[theme_tokens.contrast_floors.scenario]
- GIVEN a required role pair has contrast below its declared floor or background equals surface
- WHEN the preset is validated
- THEN validation MUST fail with the preset, roles, measured ratio, required floor, and no accepted artifact update.

### Requirement: Unknown terminal palette classification

r[theme_tokens.contrast_unknown_palette] ANSI names, indexed colors, reset colors, forced platform colors, and other host-controlled values MUST remain unverified without explicit RGB observations.

#### Scenario: Fixed VGA assumptions cannot create passing evidence

r[theme_tokens.contrast_unknown_palette.scenario]
- GIVEN a terminal theme uses named or reset colors
- WHEN contrast evidence is built
- THEN the result MUST identify the unknown palette and MUST NOT substitute fixed RGB channels to claim a passing ratio.

### Requirement: Contrast validation before artifact acceptance

r[theme_tokens.contrast_gate] Built-in authored RGB presets MUST pass schema, contrast, generation, and freshness checks before changed Rust or CSS artifacts are accepted.

#### Scenario: Failure preserves previous generated files

r[theme_tokens.contrast_gate.scenario]
- GIVEN a source edit is schema-valid but fails contrast
- WHEN the generation command runs
- THEN it MUST report deterministic diagnostics and MUST NOT replace the accepted generated artifacts.

### Requirement: Explicit theme contrast migration

r[theme_tokens.contrast_compatibility] If a current preset fails, the change MUST record old roles, old ratio, selected token change, affected renderers, visible impact, and new hashes.

#### Scenario: New validation cannot silently restyle defaults

r[theme_tokens.contrast_compatibility.scenario]
- GIVEN the first contrast run rejects an accepted preset
- WHEN the preset is corrected
- THEN compatibility evidence MUST identify every changed generated artifact and MUST NOT classify the change as freshness-only maintenance.

### Requirement: Contrast source and claim boundary

r[theme_tokens.contrast_boundary] The change MUST record the pinned external source and license, keep platform colors explicit, and limit results to numeric token evidence.

#### Scenario: Numeric contrast is not platform usability proof

r[theme_tokens.contrast_boundary.scenario]
- GIVEN all authored RGB pairs pass
- WHEN evidence is reported
- THEN it MUST NOT claim terminal-palette behavior, font rendering, forced-color behavior, screen-reader usability, or accessibility certification.

### Requirement: Theme contrast verification

r[theme_tokens.contrast_verification] The change MUST provide role-pair, parser, threshold, malformed, unknown-palette, compatibility, freshness, source-adoption, and focused-package evidence.

#### Scenario: Passing built-in presets are not sufficient

r[theme_tokens.contrast_verification.scenario]
- GIVEN current dark and light presets pass
- WHEN completion is evaluated
- THEN malformed, below-floor, unknown-palette, artifact-preservation, and near-threshold fixtures MUST also pass their expected checks.

### Requirement: Large-text contrast tier

r[theme_tokens.large_text_floor] The contrast model SHALL expose a separate 3:1 large-text floor in addition to the 4.5:1 normal-text floor. A caller SHALL select the tier explicitly; body and muted body text SHALL keep the 4.5:1 floor. The large tier SHALL apply the same unrounded sRGB comparison as the existing floors.

#### Scenario: A ratio between the tiers is legal only as large text

r[theme_tokens.large_text_floor.scenario]
- GIVEN an authored pair whose unrounded ratio is at least 3:1 and below 4.5:1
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
