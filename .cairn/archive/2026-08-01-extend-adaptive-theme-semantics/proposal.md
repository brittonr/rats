## Why

The shared theme source already covers semantic colors, spacing, borders, component states, variants, and renderer mappings. It does not yet provide one checked vocabulary for density, contrast/forced-colors behavior, surface hierarchy/elevation, typography roles, interaction state layers, or explicit user motion preference. Those concerns are increasingly handled ad hoc by CSS, Ratatui styles, mobile primitives, and animation adapters, making compact desktop, touch-friendly, high-contrast, and reduced-motion behavior harder to compare.

Material 3 and Fluent 2 offer useful token concepts and state matrices, but Rats should not copy either visual identity or assume their pixel metrics fit terminal cells. The useful adaptation is a semantic preference-and-token taxonomy with renderer capability mappings and explicit fallback.

## What Changes

- Audit pinned or dated Material 3 and Fluent 2 token, accessibility, density, state, elevation, typography, contrast, and motion documentation/source plus licenses and attribution obligations.
- Extend the typed Nickel theme contract with semantic density profiles, contrast/forced-colors policy, surface hierarchy/elevation intent, typography roles, interaction states, focus visibility, control metrics, and motion preference mappings.
- Normalize renderer/OS/browser preference observations into explicit pure inputs; Ratcore and generators do not read media queries, environment variables, browser globals, terminal palette state, or native settings.
- Generate checked Ratatui, Meteorite CSS, and bounded Iced-pilot mappings with explicit supported, approximated, deferred-to-platform, or unsupported decisions per token family.
- Integrate motion preferences with the existing animation reduced-motion strategy rather than creating a second animation timeline policy.
- Define state-resolution precedence for disabled, invalid, pressed, selected, hovered, focused, and base states so command surfaces and form controls do not layer states inconsistently.
- Add compact, comfortable, touch-oriented, high-contrast, forced-colors, reduced-motion, and malformed-token fixtures with deterministic freshness metadata and parity evidence.
- Preserve existing default light/dark output unless an intentional migration is recorded and snapshots/hashes are updated with evidence.

## Out of Scope

- Copying Material or Fluent branding, exact component dimensions, iconography, typography assets, dynamic-color algorithms, or platform-specific visual effects.
- Treating terminal, web, and native renderers as capable of identical elevation, opacity, blur, font, hover, or forced-colors behavior.
- Reading ambient accessibility or platform preferences inside Ratcore or generated token validation.
- Replacing CSS cascade/media queries, Ratatui style composition, Iced style objects, renderer layout engines, or application theme selection.
- Building a general design-tool token interchange standard in this change.

## Impact

- **Files**: typed Nickel theme source/contract, generators, Ratcore theme validation, generated Ratatui/CSS artifacts, Iced pilot projection where available, animation preference bridge, theme fixtures/previews, drift guards, and theme-token specification deltas.
- **Dependencies**: no Material, Fluent, browser, native settings, CSS engine, Iced, Dioxus, or Ratatui dependency enters Ratcore token validation.
- **Coordination**: this change depends on validated finite/unit values and renderer target/evidence policy. The Iced pilot consumes generated mappings but does not block base Ratatui/Meteorite completion.
- **Testing**: schema and precedence validation, default-output compatibility, renderer capability/fallback tests, malformed tokens/preferences, high-contrast/forced-colors and motion cases, freshness hashes, showcase previews, dependency boundaries, and Cairn gates.
