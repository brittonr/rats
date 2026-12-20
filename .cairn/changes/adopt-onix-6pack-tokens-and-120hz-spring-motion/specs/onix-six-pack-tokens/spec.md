# Onix Six-Pack Tokens Specification Delta

## Purpose

Unifies `ratcore::theme_tokens`, `themes/rats-theme-tokens.ncl`, and renderer theme projections with Tile's canonical 6-pack WCAG 2.1 Onix hardware theme catalog, ANSI-16 terminal palettes, Canario host-space accents, `Berkeley Mono` + humanist sans typography scale, and `compact`/`studio`/`zen` density modes.

## ADDED Requirements

### Requirement: Canonical 6-pack Onix catalog with byte-for-byte hex parity

r[onix_six_pack_tokens.catalog_parity] `themes/rats-theme-tokens.ncl`, `ratcore::generated_theme_tokens`, and `ratcore::theme_tokens` MUST provide all six canonical Onix hardware theme packs (`op-xy` default, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`) with byte-for-byte `#RRGGBB` hex parity against Tile's `config/themes/onix-packs.ncl` across `surface` (`canvas`, `panel`, `elevated`, `hairline`, `selection`, `shadow`), `ink` (`primary`, `muted`, `subtle`, `inverse`), `accent` (`primary`, `secondary`, `tertiary`, `ok`, `warn`, `err`, `hover`), and opposite-mode pair metadata (`op-xy` <-> `op-1-field`, `braun-tp1` -> `op-1-field`, `e-ink-focus` -> `op-xy`, `kanagawa` -> `op-1-field`, `tokyo-night` -> `op-1-field`), while preserving lossless mapping to the existing nine required semantic roles.

#### Scenario: Single-hex drift from Tile's 6-pack catalog fails parity

r[onix_six_pack_tokens.catalog_parity.scenario]
- GIVEN a probe altering `op-xy`'s `accent.primary` from `#FF4500` to `#FF4501` in `themes/rats-theme-tokens.ncl`
- WHEN the cross-catalog hex parity check runs
- THEN it MUST fail naming pack `op-xy`, token `accent.primary`, and both expected and observed hex values.

### Requirement: WCAG 2.1 contrast floors enforced closed

r[onix_six_pack_tokens.wcag_contrast] Every Onix pack in `themes/rats-theme-tokens.ncl` and `ratcore::theme_tokens::contrast` MUST satisfy WCAG 2.1 relative-luminance contrast floors: `ink.primary` on `surface.canvas >= 7.0` (AAA), `ink.muted` on `surface.canvas >= 4.5` (AA), `accent.primary` on `surface.canvas >= 3.5`, and every Canario `host_spaces.*` accent on `surface.panel >= 3.0`; any violating pack MUST fail validation with `ThemeIssueCode::InsufficientContrast`.

#### Scenario: A low-contrast host-space accent is rejected

r[onix_six_pack_tokens.wcag_contrast.scenario]
- GIVEN a candidate pack whose `host_spaces.aspen2` on `surface.panel` measures contrast `2.4`
- WHEN `ratcore::theme_tokens::validate_authored_contrast` validates the pack
- THEN validation MUST fail with `ThemeIssueCode::InsufficientContrast` naming `host_spaces.aspen2`, the measured ratio, and the `3.0` floor.

### Requirement: ANSI-16 palettes and Canario host-space accents

r[onix_six_pack_tokens.ansi_and_host_spaces] Each of the six Onix packs MUST expose full ANSI-16 terminal colors (`terminal` 8 base colors, `terminal_bright` 8 bright colors, `cursor`, and `cursor_text`) and all seven Canario host-space accents (`britton-desktop`, `aspen3`, `aspen1`, `aspen2`, `britton-air`, `instantfill-vm`, `cproof-brittonr`), with deterministic lookup by host-space identifier and typed fallback diagnostic for unknown hosts.

#### Scenario: Unknown host-space lookup returns a deterministic fallback diagnostic

r[onix_six_pack_tokens.ansi_and_host_spaces.scenario]
- GIVEN the `op-xy` pack in `ratcore::theme_tokens`
- WHEN a caller resolves host-space `"britton-desktop"` and then unknown host-space `"unknown-box"`
- THEN `"britton-desktop"` MUST return `#FF4500` with zero diagnostics, and `"unknown-box"` MUST return the pack's `accent.secondary` (`#7890A8`) alongside a stable unknown-host diagnostic.

### Requirement: Typography scale and Onix density modes

r[onix_six_pack_tokens.typography_and_density] `ratcore::theme_tokens` MUST define the canonical Onix typography scale (`Berkeley Mono` monospace primary with fallback stack and humanist sans UI primary with fallback stack, typed `display`, `heading`, `body`, `label`, and `code` logical pixel sizes, line heights, and tabular-numeral metadata) and the three Onix density modes (`compact`, `studio`, `zen`) with bounded logical-pixel spacing, padding, radius, and minimum target metrics, projected deterministically into `iced-widgets::theme`, Subwayrat, and Meteorite CSS custom properties.

#### Scenario: Switching density mode updates projected metrics without changing semantic colors

r[onix_six_pack_tokens.typography_and_density.scenario]
- GIVEN an `iced-widgets::theme` projection for pack `braun-tp1` in `studio` density
- WHEN the caller switches density to `compact` and then `zen`
- THEN projected gap, padding, and control-height metrics MUST strictly increase from `compact` < `studio` < `zen` while every projected `Color` value remains byte-identical.

### Requirement: Generated theme artifact freshness across stacks

r[onix_six_pack_tokens.generated_freshness] Checked-in generated Rust and CSS theme projections in `ratcore/src/generated/theme/` and renderer theme outputs MUST be verified by `ratcore::theme_tokens::validate_theme_artifact_freshness` and `cargo xtask` so stale generated tokens fail closed.

#### Scenario: Stale generated Rust tokens fail freshness validation

r[onix_six_pack_tokens.generated_freshness.scenario]
- GIVEN a probe modifying `themes/rats-theme-tokens.ncl` without regenerating `ratcore/src/generated/theme/tokens.rs`
- WHEN `validate_theme_artifact_freshness` runs
- THEN it MUST fail with `ThemeIssueCode::StaleGeneratedOutput` naming the stale artifact path.
