## Context

A semantic token says what a value means; a renderer mapping says how that meaning is represented. Adaptive theming additionally needs explicit preference input. For example, “high contrast” may choose stronger border/text roles in a terminal, CSS system colors under browser forced-colors mode, or native platform behavior. Those projections need not have identical values, but they must be checked, documented, and derived from the same preference intent.

Existing animation semantics already own reduced-motion outcomes. Existing theme generation and drift guards own token freshness. This change extends those contracts rather than creating a second runtime theme or animation framework.

## Source adoption decision

Before implementation, record immutable/datetime source identities, terms/licenses, and copied-versus-adapted status.

| Source | Adapt | Reject |
| --- | --- | --- |
| Material 3 | Semantic token layers, state emphasis, density/accessibility considerations, motion preference discipline, surface hierarchy | Material branding, exact component recipes, dynamic color/HCT requirements, Android/Compose types, or pixel metrics as universal values |
| Fluent 2 | Compact desktop density, high-contrast/forced-color awareness, focus visibility, semantic status/surface roles, command-surface state treatment | Fluent branding/assets, WinUI/React types, acrylic/mica assumptions, exact control dimensions, or Windows-only behavior as shared policy |

Generated or copied source material must preserve applicable notices. Token names and algorithms should be original Rats semantics unless provenance explicitly permits reuse.

## Decisions

### 1. Separate preference input from theme definition

**Choice:** Theme presets define semantic values for supported profile axes. A pure `ThemePreference` input selects color scheme where offered, density, contrast policy, and motion preference. Renderer adapters normalize browser/native/terminal observations into this input and may expose application overrides.

**Rationale:** Ratcore must not read ambient platform state, and a preset should not silently mutate because a renderer queried a global.

### 2. Use bounded profile axes

**Choice:** Initial axes are:

- density: compact, comfortable, touch;
- contrast: standard, increased, forced-platform;
- motion: full, reduced;
- color scheme selection through existing light/dark/theme preset identity.

Unsupported combinations and missing profiles fail validation or use an explicitly declared fallback. Arbitrary named axes require a future schema extension.

**Rationale:** A small cross-renderer matrix is testable and avoids a combinatorial style language.

### 3. Add semantic token families, not component recipes

**Choice:** Extend tokens for surface hierarchy/elevation intent, typography role/emphasis, control target metrics by density, focus indicator, and interaction state roles. Component-specific recipes may consume these tokens but remain in renderer/component crates unless repeated behavior justifies a focused shared projection.

**Rationale:** Theme semantics are reusable; exact layout and drawing differ.

### 4. Define deterministic state precedence

**Choice:** The contract defines how base, hovered, pressed, selected, focused, invalid, and disabled states resolve or compose. Disabled and invalid safety states cannot be erased by hover/press; focus visibility remains independently projectable where supported. Invalid contradictory definitions fail generation.

**Rationale:** Ad hoc CSS class order or Ratatui style overlays should not decide semantic state.

### 5. Make renderer mapping capability explicit

**Choice:** Every adaptive token family maps per renderer as supported, approximated with a named fallback, deferred to platform, or unsupported with reason. Browser forced-colors commonly defers colors to system values while preserving structure; terminal elevation may approximate through border/emphasis; Iced mappings remain pilot-scoped until evidenced.

**Rationale:** Honest approximation is better than fake visual parity.

### 6. Bridge motion to the existing animation contract

**Choice:** Theme preference normalization yields the existing reduced-motion decision input. Animation timelines and effects continue to own snap/shorten/simplify/no-op policy. Theme code does not advance animations or create effect families.

**Rationale:** One motion policy avoids contradictory CSS, TachyonFX, and shared timeline behavior.

### 7. Keep control metrics semantic and unit-aware

**Choice:** Control target, spacing, border, and typography metrics use validated unit-specific values and renderer mappings. A touch target intent does not imply the same terminal cell count and CSS/native pixels; each mapping records its representation and approximation.

**Rationale:** Shared raw numbers would falsely equate units.

### 8. Preserve default artifacts through compatibility fixtures

**Choice:** Capture existing default theme generated bytes/hashes before schema migration. New adaptive fields provide compatibility defaults. Any changed default output requires an intentional migration note, visual/semantic fixture update, and fresh hashes.

**Rationale:** Adding optional profiles should not silently restyle existing applications.

### 9. Keep fixture evidence semantic

**Choice:** Preview matrices cover token identities, resolved profile, component states, mapping status, diagnostics, and generated artifact hashes. Visual snapshots demonstrate renderer results but exact colors, fonts, shadows, and dimensions are not cross-renderer equality requirements.

**Rationale:** Adaptive parity concerns semantic decisions and truthful capability mappings.

## Validation strategy

- Validate all profile axes, required token families, unit/range values, state precedence, mappings, fallbacks, and unsupported reasons.
- Reject missing profiles, cycles/contradictions, malformed colors/metrics, unknown state precedence, unsupported mapping claims, and stale artifacts.
- Compare pre/post default Ratatui and CSS artifact bytes/hashes or document intentional migration.
- Test compact/comfortable/touch, standard/increased/forced-platform contrast, full/reduced motion, and relevant combinations.
- Verify browser/native/terminal observations are explicit adapter inputs and are not read by Ratcore.
- Verify reduced motion delegates to existing animation policy.
- Keep Iced status experimental and mapping evidence separate from global maintained parity.

## Risks / Trade-offs

- Profile combinations can multiply quickly. Keep axes bounded and previews representative, with schema validation for complete required mappings.
- Terminal approximations may be coarse. Record approximation and do not force colors/effects a terminal cannot support.
- Browser forced-colors should often override authored colors. “Deferred to platform” must be a first-class success state, not missing implementation.
- Theme token expansion can cause large generated diffs. Compatibility defaults and freshness checks must make intentional changes obvious.
