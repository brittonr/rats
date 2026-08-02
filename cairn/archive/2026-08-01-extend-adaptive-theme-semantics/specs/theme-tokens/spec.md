# Theme Tokens Specification Delta

## Purpose

Adds bounded adaptive preference, density, contrast, surface, typography, interaction-state, and motion semantics with truthful renderer mappings.

## Requirements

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
