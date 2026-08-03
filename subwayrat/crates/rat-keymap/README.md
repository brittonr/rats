# rat-keymap

Backend-neutral, component-local one-stroke keymaps over Ratcore logical key identities.

```rust
use rat_keymap::{Keymap, LogicalKey, LogicalKeystroke};
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Mode { Normal }
#[derive(Clone, Debug, Eq, PartialEq)]
enum Action { Quit }

let quit = LogicalKeystroke::try_new(LogicalKey::Character('q'), Vec::new())?;
let map = Keymap::build(
    vec![(Mode::Normal, HashMap::from([(quit.clone(), Action::Quit)]))],
    &[],
    |_| None,
);
assert_eq!(map.resolve(&Mode::Normal, &quit), Some(Action::Quit));
# Ok::<(), Vec<rat_keymap::KeySequenceDiagnostic>>(())
```

## Boundary

`rat-keymap` does not depend on Ratatui or Crossterm. Terminal, Ratzilla, DOM/Dioxus, and graphical adapters normalize their physical events into `ratcore::action_registry::LogicalKeystroke` before local resolution.

The map is intentionally one-stroke and component-local. `resolve_local_sequence` returns `LayeredResolutionRequired` for multi-stroke sequences; application actions remain generation-bound to Ratcore's `BindingCatalogSnapshot`, key-sequence reducer, contextual routing, capability checks, and application/downstream authorization.

## Migration from Crossterm APIs

| Previous API | Replacement |
| --- | --- |
| `KeyCombo::new(KeyCode::Char('q'), false, false, false)` | `LogicalKeystroke::try_new(LogicalKey::Character('q'), Vec::new())` |
| `KeyCombo::new(code, ctrl, alt, shift)` | `try_chord(logical_key, ctrl, alt, shift)` after explicit adapter conversion |
| `Map::resolve(&mode, &KeyEvent)` | normalize in the backend adapter, then `Map::resolve(&mode, &logical_stroke)` |
| Crossterm parser/formatter aliases | `parse_key_string` / `format_key_combo` over validated logical identities |

Accepted compatibility labels include `Ctrl`, `Alt`, `Shift`, `Meta`, `Super`, arrows, navigation keys, `Esc`, `Space`, and `F1` through `F12`. Unknown/duplicate modifiers, composition, malformed characters, and unsupported keys are rejected rather than guessed.
