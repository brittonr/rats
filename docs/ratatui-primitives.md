# Ratatui primitive coverage

This document is evidence for `r[ratatui_integration.primitive_coverage]`. It classifies Ratatui layout, style, text, and symbol primitives as authoring guidance first. Shared Rats helpers are only appropriate when the behavior can stay pure: explicit inputs in, deterministic projection or geometry data out, and no Ratatui buffer, terminal, browser, filesystem, process, clock, or async ownership in Ratcore.

## Inventory

| Primitive family | Decision | Rats owner | Positive example | Edge / negative behavior | Next action |
| --- | --- | --- | --- | --- | --- |
| Flexible layout (`Layout`, `Constraint`, `Flex`) | pass-through | Subwayrat render shells | Split a tab area into deterministic header/body/status regions with explicit constraints. | Zero-sized input area produces zero-sized child regions or a documented no-op render path. | Keep examples explicit; extract Ratcore geometry only when multiple widgets need the same pure split. |
| Spacing and margins (`Margin`, spacing helpers) | pass-through | Subwayrat render shells | Apply an inner content margin while preserving the caller-owned outer frame. | Impossible or oversized margins clamp to an empty content region instead of panicking. | Prefer local render-shell helpers unless a pure projection is reused. |
| Row/column/position iteration | showcased | rat-showcase docs | Iterate visible grid positions for table/spreadsheet demos with stable row-major ordering. | Empty dimensions return no positions; out-of-bounds positions are skipped or diagnosed. | Use `ratcore` only for renderer-neutral selection or hit-test projections. |
| Text conversion (`Text`, `Line`, `Span`, conversion traits) | pass-through | Subwayrat widget crates | Convert static labels and dynamic status strings into explicit `Line`/`Span` values. | Empty text renders as an empty line or documented placeholder; missing labels are diagnostics in higher-level projections. | Keep public widget models string/data based; convert in render shells. |
| Masked text (`Masked`) | showcased | input widgets and docs | Password or secret examples display fixed mask glyphs while preserving accepted model text outside rendering. | Empty masked text renders empty output; unsupported mask glyphs fall back to a documented safe symbol. | Keep accepted secret text out of snapshot docs unless a fixture redacts it. |
| Style shorthands (`Stylize`, `Styled`) | pass-through | Subwayrat render shells | Use shorthands for short examples where they improve readability without hiding theme ownership. | Missing style input falls back to explicit theme defaults. | Use explicit `Style` values in shared docs when status/evidence rows need stable diffs. |
| Color and palette parsing | needs-evidence | theme docs | Document named/RGB color decisions near theme-token previews. | Invalid color strings report deterministic diagnostics and do not mutate accepted theme tokens. | Keep palette feature use governed by `docs/ratatui-feature-policy.md`. |
| Symbol sets (`symbols`) | showcased | rat-showcase docs | Use known border, line, marker, and scrollbar symbols in examples with labels. | Missing or unsupported symbols fall back to ASCII-safe labels or record an unsupported reason. | Add showcase rows only when symbols clarify a widget family. |
| Unstable primitive APIs | unsupported | workspace policy | Private experiments may be recorded only under the feature policy. | Public crates treat unapproved unstable usage as a policy diagnostic. | Approve through a focused Cairn before exposing unstable behavior. |

## Deterministic example contract

Primitive examples should be deterministic enough to compare in docs or fixtures. Use this contract before extracting any helper:

| Example | Input shape | Expected output shape | Failure mode |
| --- | --- | --- | --- |
| Header/body/status layout | outer rectangle plus named height constraints | ordered region labels with non-negative widths/heights | zero area returns empty/no-op regions |
| Grid position iteration | row count, column count, visible window | row-major `(row, col)` positions within bounds | empty dimensions return an empty list |
| Masked text display | accepted string and mask symbol | display string with one mask per visible grapheme | empty input renders empty display; invalid symbol falls back |
| Color decision | color token string and allowed palette | resolved color token plus source label | invalid token returns diagnostic without changing theme state |
| Symbol fallback | requested symbol family and fallback label | chosen symbol plus evidence label | missing family returns fallback and unsupported reason |

## Boundary rules

- Ratcore may own pure geometry, selection, validation, projection, and diagnostics that take explicit values and return data.
- Subwayrat owns Ratatui `Frame`, `Buffer`, `Widget`, `StatefulWidget`, `Style`, `Text`, and symbol rendering.
- Meteorite owns DOM/Dioxus rendering and can use the same pure projections only when they do not mention Ratatui types.
- Ratzilla/web paths must follow `docs/ratatui-feature-policy.md` and avoid native terminal backend features.

## Validation evidence

Positive evidence: the inventory includes pass-through, showcased, needs-evidence, and unsupported decisions for the requested primitive families, with deterministic example inputs and outputs.

Negative evidence: zero-sized areas, oversized margins, empty dimensions, empty/masked text, invalid color strings, missing symbols, and unapproved unstable APIs all name no-op, clamp, fallback, or diagnostic behavior.

Focused checks for this docs-only slice:

```bash
nix run path:/home/brittonr/git/cairn#cairn -- gate proposal expose-ratatui-layout-style-text-symbol-coverage --root /home/brittonr/git/rats --policy /home/brittonr/git/cairn/cairn-policy/generated/cairn-policy.json
nix run path:/home/brittonr/git/cairn#cairn -- gate design expose-ratatui-layout-style-text-symbol-coverage --root /home/brittonr/git/rats --policy /home/brittonr/git/cairn/cairn-policy/generated/cairn-policy.json
nix run path:/home/brittonr/git/cairn#cairn -- gate tasks expose-ratatui-layout-style-text-symbol-coverage --root /home/brittonr/git/rats --policy /home/brittonr/git/cairn/cairn-policy/generated/cairn-policy.json
nix run path:/home/brittonr/git/cairn#cairn -- validate --root /home/brittonr/git/rats --policy /home/brittonr/git/cairn/cairn-policy/generated/cairn-policy.json
```
