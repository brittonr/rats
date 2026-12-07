# Theme token contrast validation

Ratcore theme validation now computes deterministic numeric contrast between authored RGB roles before generated artifacts stay accepted. `ratcore::theme_tokens::contrast` parses explicit six-digit sRGB tokens, linearizes channels with the published sRGB transfer curve, and compares unrounded `(lighter + 0.05) / (darker + 0.05)` ratios against declared floors. Rounding renders a ratio for display only; acceptance never rounds.

Accepted requirements are in `.cairn/specs/theme-tokens/spec.md`; implementation history is archived with `validate-theme-contrast`.

## Source and dependency record

Revision `ff399f23dda05751c4774d1d13a8421473db0fdc` of `kristoferlund/ratcn` was reviewed as an MIT-licensed behavioral reference for `theme.rs` contrast tests. Rats implements its own role pairs, parser, diagnostics, and evidence. No source region was copied, so no MIT notice distribution obligation was triggered; `ratcn` presets, fixed VGA color assumptions, and component color recipes remain unadopted.

No dependency changed. The model is plain `f64` arithmetic inside Ratcore.

## Checked pairs and floors

| Foreground role | Use | Surfaces | Floor | Evidence meaning |
| --- | --- | --- | --- | --- |
| `text` | normal-sized text | `background`, `surface` | 4.5:1 | authored token pair meets the WCAG AA text floor |
| `text-muted` | muted normal-sized text | `background`, `surface` | 4.5:1 | muted text remains normal-sized text |
| `text`, `text-muted` | large text (24 px regular or 19 px semibold) | `background`, `surface` | 3:1 | the same roles may use the large-text tier when rendered large |
| `primary` | focus indicator (adaptive `focus.role`) | `background`, `surface` | 3:1 | non-text focus boundary meets the WCAG non-text floor |
| `success`, `warning`, `error` | status indicators | `background`, `surface` | 3:1 | non-text status boundary meets the WCAG non-text floor |
| `background` vs `surface` | distinct layers | — | not equal RGB | the two layer roles are distinguishable authored values |

`secondary` is a decorative accent with no declared checked use, so it stays out of the numeric floor set and is never a control boundary. `LARGE_TEXT_CONTRAST_FLOOR` (3:1) is a separate tier: body text keeps 4.5:1, and nothing lowers the normal-text check. Renderer scope: both roles and both surfaces are authored once in `themes/rats-theme-tokens.ncl` and projected unchanged into Ratatui Rust and Meteorite CSS, so the numeric evidence covers every renderer mapping. ANSI names, indexed terminal colors, and forced-colors remain `Unverified`.

## Unknown palette classification

`ContrastColorSource` separates explicit authored `#rrggbb` tokens from `TerminalPalette` (ANSI names), `IndexedTerminalColor`, `Reset`, and `ForcedPlatform` sources. `contrast_evidence` returns `Unverified` with a reason that names the unknown palette for every non-authored combination and for malformed authored tokens; no fixed RGB value is ever substituted, so an unknown palette cannot produce passing evidence. Tests cover all five unknown combinations.

## Gate before artifact acceptance

`validate_theme_presets` extends each preset report with contrast issues, and `validate_theme_artifact_freshness` starts from that report, so a schema-valid but below-floor preset fails before its generated Rust or CSS artifacts are accepted. The gate is read-only: the report is a value and no accepted file is rewritten, which the preservation test proves by asserting the accepted CSS projection stays byte-identical through a contrast failure.

New issue codes: `InsufficientContrast` (subject `preset/role-on-surface`; message names both roles, the measured ratio, and the required floor) and `EqualBackgroundSurface`.

## Compatibility run against current presets

The first run against the accepted presets found **no failing pair**, so no token migration was required and every generated artifact stays byte-identical. Recorded unrounded ratios:

| Pair | rats-terminal-dark | rats-light |
| --- | --- | --- |
| text on background / surface | 17.0563 / 15.0212 | 17.7397 / 16.9551 |
| text-muted on background / surface | 7.3843 / 6.5033 | 4.8345 / 4.6207 |
| primary on background / surface | 7.1579 / 6.3039 | 5.1686 / 4.9400 |
| success on background / surface | 8.2277 / 7.2460 | 3.2957 / 3.1500 |
| warning on background / surface | 12.2420 / 10.7814 | 3.1858 / 3.0449 |
| error on background / surface | 4.9819 / 4.3875 | 4.8294 / 4.6158 |

The tightest accepted margins are `rats-light` `warning` on `surface` (3.0449 vs 3.0) and `text-muted` on `surface` (4.6207 vs 4.5). The golden-vector test binds all 24 recorded values at 5e-5 tolerance, so any later token change that moves a ratio must update the table deliberately.

## Validation

Repository commands:

```bash
./subwayrat/.cargo-check.sh test -p ratcore
./tools/check-workspace.sh ratcore
nix shell nixpkgs#nickel -c nickel export themes/rats-theme-tokens.ncl
```

- Pre-change failures: `schema_valid_low_contrast_preset_fails_validation` and `equal_background_and_surface_rgb_fails_validation` both failed — schema-valid low-contrast and flat-surface presets passed the old validation.
- Post-change: 597 unit + 28 integration ratcore tests pass (38 palette tests, 8 new contrast-module tests, 5 new palette-gate tests).
- Model tests: parser (valid, malformed, case), published golden vectors (white/black 21:1, `#767676` on white 4.54:1 passing, `#777777` 4.48:1 failing), order-independence, equal colors, exact-floor acceptance with `nextafter` rejection, display-rounding not rescuing a below-floor ratio, unknown-palette unverified for all five non-authored combinations, malformed authored tokens.
- Clippy: no findings in the new module or tests; `cargo fmt --check -p ratcore` clean; `tools/check-workspace.sh ratcore` passes; Nickel export succeeds.

## Claim boundary

Numeric contrast is authored-token evidence only. It does not prove terminal-palette rendering, font rendering or weight, forced-color behavior, screen-reader usability, screen calibration, or accessibility certification. Host-controlled colors stay unverified.

## Capability degradation and NO_COLOR

`rat-widgets::theme` now exposes a pure capability projection. The application
shell supplies `ColorCapabilitySnapshot::from_terminal_facts(no_color,
colorterm, term)`; reusable code never reads `NO_COLOR`, `COLORTERM`, or
`TERM`.

| Tier | Authored RGB handling | Contrast evidence |
| --- | --- | --- |
| `truecolor` | unchanged | measured for authored RGB pairs; ANSI names are `Unverified` |
| `256` | nearest xterm-256 cube/grayscale index | measured against the published xterm palette |
| `16` | nearest ANSI name (dark and bright) | `Unverified`: the host owns the 16-colour palette |
| `none` / `NO_COLOR` | every role becomes `Color::Reset` | not applicable |

A measured pair below its declared floor is reported as failing, never
silently substituted. Projected roles retain non-colour cues:

| Role | Cue | Marker |
| --- | --- | --- |
| focus / focused border | bold + underlined | `[*]` |
| error / warning | bold | `[!]` |
| success | bold | `[+]` |
| selection | reverse video + bold | `[>]` |
| disabled | dim | `[-]` |

`rat-starter` observes the environment once, projects the default theme, and
always prints the cue legend plus the effective colour tier. With `NO_COLOR`
set to a non-empty value the status line reads `colour: none (NO_COLOR)` and
the focus, error, and selection cues remain visible. These are text-cue
guarantees only; they do not establish screen-reader or terminal-native
accessibility support.
