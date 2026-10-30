# Backend-neutral reusable input

Reusable Rats key behavior consumes Ratcore's validated `LogicalKey`, `KeyModifier`, `LogicalKeystroke`, and `KeySequence` identities. Physical events, key locations, composition/repeat state, modifier availability, and display conventions remain at named renderer/application adapters.

This boundary does not claim universal keyboard layouts, IME correctness, global shortcuts, equal physical-key locations, accessibility delivery, mobile keyboards, or OS-reserved shortcut support.

Accepted requirements are in `.cairn/specs/backend-neutral-input/spec.md`; completed proposal/design/tasks are archived at `.cairn/archive/1970-01-01-make-reusable-input-backend-neutral/`.

## Ownership and authority

The checked inventory is generated at:

- `docs/generated/backend-neutral-input/inventory.tsv`
- `docs/generated/backend-neutral-input/inventory.md`

`rat-keymap::Map` is a one-stroke component-local compatibility map. Its output may update local widget navigation only. Multi-stroke input returns `LayeredResolutionRequired`; application actions remain authoritative only after the accepted `BindingCatalogSnapshot`, sequence reducer, contextual route generation, capability checks, and current application/downstream authorization accept them.

No reusable reducer reads `target_os`, `TERM`, keyboard-layout labels, or process environment to rewrite Control, Meta, or Super. Applications supply those sequences through explicit catalogs/profiles. `Control+s` and `Meta+s` remain different logical identities with different labels and equal action provenance only when the application binds both explicitly.

## Canonical APIs and migration

| Previous terminal-shaped API | Backend-neutral API |
| --- | --- |
| `KeyCombo::new(KeyCode, ctrl, alt, shift)` | explicit adapter conversion followed by `LogicalKeystroke::try_new`, or `rat_keymap::try_chord` for already-logical key facts |
| `Map::resolve(mode, &KeyEvent)` | `Map::resolve(mode, &LogicalKeystroke)` |
| tree defaults built from Crossterm codes | `default_keymap()` built from `LogicalKey` and `KeyModifier` |
| `LeaderMenu::handle_key(&KeyEvent)` | `handle_input(MenuInput)` or `handle_stroke(&LogicalKeystroke)` |
| backend shortcut strings as equality | deterministic labels projected from accepted logical identities/catalogs |

Compatibility parsing preserves bounded one-stroke names and deterministic `Ctrl`, `Alt`, `Shift`, `Meta`, and `Super` order. Unknown or duplicate modifiers, unsupported keys, composition, malformed characters, and unavailable capabilities fail closed.

## Adapter capability matrix

| Adapter | Accepted input | Modifier capability | Repeat/release | Composition | Location | Scope/non-claim |
| --- | --- | --- | --- | --- | --- | --- |
| `rat-showcase::terminal::input` | Crossterm press normalized through Ratcore | Control, Alt, Shift | release and repeat produce typed non-passing diagnostics | unavailable | unavailable | native terminal shell edge only |
| Ratzilla browser adapter | plain Ratzilla key facts normalized through Ratcore | Control, Alt, Shift | repeat rejected; release kind unavailable in current facts | composing facts rejected | retained only in adapter facts, unavailable by capability | browser terminal surface; not native OS proof |
| Meteorite DOM/Dioxus adapter | key/modifier/composition/repeat/location facts | Control, Alt, Shift, Meta, Super | repeat rejected | uncommitted composition rejected | reported but excluded from logical equality | no global shortcut, IME-delivery, or browser-engine parity claim |
| Iced adapter | actual Iced key/location/modifier facts | Control, Alt, Shift | repeat rejected | unavailable | reported but excluded from logical equality | native evidence is Linux x86_64 only; composition is rejected, so the parity cell stays partial |
| leader-menu feature adapters | `MenuInput` or accepted logical stroke | unmodified/Shift character and unmodified Escape only | adapter-owned | never guessed as character | ignored | feature-specific menu behavior, not application dispatch |

`Hyper`, unknown modifiers, unknown/function keys outside accepted capability, uncommitted composition, and rejected repeat never become guessed shortcuts. Unsupported reducer input preserves pending sequence state according to the accepted key-sequence contract.

## Verification

Run:

```bash
./tools/check-workspace.sh backend-neutral-input
```

Direct boundary command:

```bash
nix develop ./ratcore -c bash tools/check-backend-neutral-input.sh
```

The gate checks inventory freshness, reusable source/dependency purity, default and WASM feature graphs, malformed seeds, logical map/tree/leader behavior, Crossterm and Ratzilla adapter diagnostics, DOM/Iced focused normalization, layered replay, showcase compilation/tests, Ratatui feature policy, host portability, metadata, and documentation markers.

Closeout evidence:

- `rat-keymap` passed 8 unit and 1 documentation test; `rat-tree` passed 21 unit tests; `rat-leaderkey` passed 6 unit and 1 documentation test.
- Full Ratcore passed 459 unit, 11 integration, 6 documentation, and 9 compile-fail documentation tests. Focused key-sequence replay ran 25 tests and Ratzilla input ran 6 tests.
- `rat-showcase` passed 49 unit and 3 export tests. Focused Meteorite logical normalization passed, and 5 focused experimental Iced input tests passed without promoting that adapter.
- Strict no-dependency Clippy for the three reusable packages, reusable WASM compilation, renderer-target/Ratatui policy, host-portability freshness, and the full mounted `subwayrat-web` browser profile passed.
- No default feature, lint exception, or quality baseline was added.
- Cairn proposal/design/19-task gates and strict validation passed; the accepted specification was synced and the change archived.

Remaining gaps are explicit: physical layout, compose/dead-key delivery, native graphical parity, terminal Meta/Super/Hyper reporting, OS reservation/recovery policy, assistive-technology key delivery, and maintained runtime evidence for exact native targets belong to adapters, applications, or the host-portability matrix rather than reusable input state.
