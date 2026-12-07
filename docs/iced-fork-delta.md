# Iced fork delta

The workspace pins `iced = 0.15.0-dev` from
`https://github.com/ibaryshnikov/iced` at
`12964902550c35bd984d7628d646cd8190a92af6` (short `1296490`). The pinned
upstream base is `74ac7fc6b9772dbf75d9c312b94daa25989db13a`
(`Bump dev version to 0.15.0`). The fork range `74ac7fc6..12964902` is the
complete delta the boundary rail audits; `tools/check-iced-boundaries.sh`
compares this page with the pinned range and fails when a fork commit is
omitted.

## Pinned range

| Item | Value |
| --- | --- |
| Fork source | `https://github.com/ibaryshnikov/iced` |
| Upstream base | `74ac7fc6b9772dbf75d9c312b94daa25989db13a` |
| Fork head | `12964902550c35bd984d7628d646cd8190a92af6` |
| Range | `74ac7fc6b9772dbf75d9c312b94daa25989db13a..12964902550c35bd984d7628d646cd8190a92af6` |
| Commit count | 1 |

## Fork commits

| Commit | Subject | Classification |
| `12964902550c35bd984d7628d646cd8190a92af6` | load fonts and add focus/blur events for android | mixed |

## Hunk disposition

| File | Change | Classification | Rationale |
| --- | --- | --- | --- |
| `core/src/text/editor.rs` | Adds `Action::Focus` and `Action::Blur`. | upstreamable | Platform-neutral editor events; no Android code. |
| `graphics/src/text/editor.rs` | Ignores the two new actions in the graphics editor. | upstreamable | Mechanical completion of the core action enum. |
| `widget/src/text_editor.rs` | Publishes focus/blur actions and adds touch press/move/release editing. | upstreamable | Generic touch and focus behavior; the same widget is used on Linux and Android. |
| `graphics/src/text.rs` | Adds `cfg(target_os = "android")` system-font loading from `/system/fonts` and family aliases. | android-only | Android system font fallback; the rest of the change only reshapes the existing binary-font construction. |
| `winit/src/conversion.rs` | Adds `cfg(target_os = "android")` key and text fallbacks. | android-only | Android IME text delivery; guarded from every other target. |

## Upstream action

No upstream pull request has been opened. Filing requires an upstream remote
and owner authorization that this environment does not have; the exact split
is one PR for the focus/blur and touch hunks and one Android-only patch for
the font and key-conversion hunks. The boundary rail still rejects an omitted
or unknown fork commit in this table, so a later upgrade cannot silently add
an unclassified fork change.
