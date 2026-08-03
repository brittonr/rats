## Why

Ratcore already contains a bounded logical key-sequence model and renderer-neutral normalization contracts, but several reusable Subwayrat APIs still expose Crossterm as their key identity. `rat-keymap::Chord` stores Crossterm `KeyCode`, `Map::resolve` accepts a Crossterm `KeyEvent`, `rat-tree::default_keymap` constructs Crossterm values, and `rat-leaderkey::LeaderMenu::handle_key` performs Crossterm conversion inside the renderer crate.

Crossterm supports multiple native operating systems, but these public types still bind reusable behavior to one terminal backend and prevent the same widget key policy from being consumed directly by Ratzilla, DOM, native graphical, accessibility, replay, or future host adapters. OS-name branches for Ctrl versus Meta would not solve keyboard layout, composition, repeat, location, capability, or application-policy differences.

## What Changes

- Inventory every reusable key event, chord, keymap, default binding, leader-menu conversion, tree action, help label, and shell normalization path.
- Make Ratcore's validated `LogicalKey`, `KeyModifier`, `LogicalKeystroke`, `KeySequence`, and binding provenance the canonical reusable identity instead of defining another backend-neutral key vocabulary.
- Convert `rat-keymap` storage/resolution and default maps to logical strokes; keep layered action resolution authoritative where a consumer uses the shared binding catalog.
- Move Crossterm event conversion to `rat-showcase` or a narrowly named Crossterm adapter that reusable crates do not depend on.
- Make `rat-tree` default bindings and `rat-leaderkey` input handling consume logical strokes or `MenuInput` without importing Crossterm.
- Preserve renderer adapters for Crossterm, Ratzilla, DOM/Dioxus, and experimental Iced as independent normalization edges with explicit unsupported composition/repeat/modifier diagnostics.
- Make platform conventions application-supplied binding policy; shared reducers do not branch on Windows, macOS, Linux, browser, keyboard layout, or displayed modifier spelling.
- Provide compatibility migration for existing one-chord callers and help text without allowing backend events to remain the source of truth.

## Out of Scope

- Replacing the layered key-sequence resolver, contextual action routing, or downstream action authorization.
- Defining keyboard layout, IME, global hotkey, OS accessibility shortcut, focus-steal, or reserved-recovery policy for applications.
- Guaranteeing equal physical key location or modifier availability across terminal, browser, native graphical, and mobile renderers.
- Moving event loops, timers, callbacks, focus handles, renderer events, or command execution into Ratcore.
- Requiring every widget to adopt multi-stroke application dispatch in one change; compatibility one-stroke widget maps remain bounded and explicitly non-authoritative.

## Impact

- **Files**: `rat-keymap`, `rat-tree`, `rat-leaderkey`, `rat-showcase` input adapters, relevant Ratzilla/Meteorite adapters, Cargo feature/dependency policy, examples, docs, and focused tests.
- **Dependencies**: reusable tree/leader/keymap profiles no longer enable or expose Crossterm; terminal shells retain explicit Crossterm ownership.
- **Compatibility**: terminal defaults and formatted labels remain stable where logical capability permits; legacy Crossterm constructors/resolvers receive a documented adapter migration rather than silent semantic conversion.
- **Authority**: logical key resolution remains a proposal until current contextual route, capability, revision, and authorization checks accept it.
- **Testing**: logical map behavior, adapter equivalence, repeat/release/composition rejection, modifier capability gaps, tree/leader navigation, browser compilation, transitive feature checks, replay parity, and Cairn gates.
