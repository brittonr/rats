## Context

Theme validation checks schema shape, mapping coverage, and generated artifact freshness. Generated presets store authored colors as `#RRGGBB` values.

The current validator does not calculate relative luminance or contrast ratios. Artifact hashes can therefore preserve a low-contrast combination.

## Reference Source

The design review used `kristoferlund/ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`. The reviewed file was `theme.rs` and its contrast tests.

Ratcn uses the MIT license. Rats will implement its own role pairs, parser, diagnostics, and evidence. No source region is approved for copying.

## Decisions

### 1. Validate authored RGB only

**Choice:** Numeric contrast applies to explicit six-digit sRGB tokens.

ANSI names, indexed colors, `Color::Reset`, forced platform colors, and unknown host colors receive an unverified classification.

**Rationale:** The application cannot read the user's terminal palette from a theme token.

### 2. Use standard sRGB relative luminance

**Choice:** The validator linearizes sRGB channels and computes `(lighter + 0.05) / (darker + 0.05)`.

The implementation uses deterministic numeric behavior and stable rounding only for display. Acceptance uses the unrounded value.

**Rationale:** A standard formula gives repeatable evidence across generated artifacts.

### 3. Define checked semantic pairs

**Choice:** Normal text against background and surface uses a 4.5:1 floor.

Muted text against background and surface also uses a 4.5:1 floor because it remains normal-sized text.

The focus role against background and surface uses a 3:1 non-text floor. Status indicator roles use a 3:1 non-text floor.

Background and surface must not use equal RGB values. No unsupported surface-distance claim is added.

**Rationale:** The contract checks authored uses that have defined role relationships.

### 4. Fail before artifact acceptance

**Choice:** A built-in preset with malformed or insufficient contrast fails validation before changed generated files are accepted.

The previous generated files remain unchanged on failure.

**Rationale:** Fresh output is not valid output when the source violates the contrast contract.

### 5. Keep compatibility changes explicit

**Choice:** The first implementation checks current presets before source edits.

If a current preset fails, the change records the pair, old ratio, selected token change, affected renderers, and new artifact hashes.

**Rationale:** The validator cannot silently redefine the established visual baseline.

### 6. Do not infer platform usability

**Choice:** Contrast evidence remains numeric token evidence.

It does not prove font rendering, terminal palette behavior, forced colors, screen-reader behavior, or accessibility certification.

**Rationale:** Renderer and platform evidence has separate owners.

## Validation Strategy

- Add positive checks for every built-in RGB preset.
- Add malformed hex, missing role, equal surface, and below-floor fixtures.
- Add exact-threshold and near-threshold cases.
- Prove that unknown terminal colors remain unverified and do not pass.
- Prove that failed validation does not update generated artifacts.
- Run Nickel export, Ratcore theme tests, generated-file freshness, previews, and Cairn checks.

## Risks

- A current token pair can fail the new floor. The migration must remain visible.
- Floating-point implementations can differ at boundaries. Golden rational or fixed vectors must bind behavior.
- A role can be used differently by a component. Component recipes remain renderer-owned and need separate evidence.
