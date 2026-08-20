# Theme Tokens Specification Delta

## Purpose

Defines deterministic contrast validation for explicit authored RGB theme roles without assuming host-controlled terminal colors.

## ADDED Requirements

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
