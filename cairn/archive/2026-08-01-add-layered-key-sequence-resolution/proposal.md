## Why

Rats has a shared action registry, a keybinding editor, leader-key menus, command palettes, and a modal `rat-keymap`, but shortcut behavior still assumes one chord attached to one action descriptor. `rat-keymap` resolves one Crossterm chord inside one mode, while action projections flatten one optional shortcut into menu/help text. This cannot represent multi-key sequences, transient maps, focused-widget overrides, or an inspectable answer to why one binding won or was shadowed.

GNU Emacs demonstrates the value of key sequences, prefix maps, ordered active keymaps, transient maps, and self-documenting commands. Rats should adapt those semantics as bounded pure data and deterministic resolution, not copy Emacs key syntax, default bindings, Lisp objects, dynamic variables, or GPL implementation code. Contextual action routing remains responsible for selecting the current command handler; this change resolves logical key input to an `ActionId` before that route is chosen.

## What Changes

- Audit a pinned GNU Emacs source/documentation revision, license, key-sequence/keymap behavior, adopted concepts, rejected runtime coupling, and attribution obligations before source-specific implementation claims.
- Inventory current shortcut storage, parsing, capture, projection, and dispatch paths across Ratcore, `rat-keymap`, leader-key, command palettes, menus, shortcut help, Subwayrat shells, Meteorite adapters, and replay.
- Define renderer-neutral logical keystrokes and bounded non-empty key sequences without Crossterm, DOM, Iced, keyboard-layout, or platform display types in Ratcore.
- Separate action descriptors from a validated binding catalog so one action can have zero, one, or several bindings from defaults, applications, components, transient surfaces, and user overrides.
- Resolve bindings through explicit active layers and generations, consuming accepted contextual-action/focus facts rather than creating a competing mode or predicate system.
- Add a pure pending-sequence reducer with resolved, pending-prefix, cancelled, expired, unbound, stale, blocked, and ambiguous outcomes; clocks remain shell-owned and expiry is an explicit input.
- Project inspectable binding provenance: active layers, winning binding, shadowed bindings, pending continuations, conflicts, and all current bindings for an action.
- Extend keybinding editing, menus, palettes, leader-key, and shortcut help to display and edit sequences and multiple bindings without losing one-chord compatibility accidentally.
- Normalize terminal, DOM, and applicable native renderer events into logical keystrokes locally, then pass resolved action identity through contextual action routing and the typed application runtime.
- Add positive and negative replay fixtures for prefixes, layer precedence, transient maps, context changes, stale generations, cancellation, unsupported keys, and introspection parity.

## Out of Scope

- Replacing contextual action routing or choosing executable handlers inside the key-sequence resolver.
- Storing callbacks, commands as closures, renderer events, focus handles, timers, terminal handles, or application state in Ratcore.
- Emacs prefix arguments, universal arguments, keyboard macros, recursive editing, major/minor mode runtimes, Lisp evaluation, package loading, or Emacs-compatible default keybindings.
- Processing ordinary text/IME composition as shortcuts, inferring physical keyboard layout, or requiring every renderer to expose unavailable Meta/Super/location information.
- Silently choosing between an exact binding and a longer prefix, equal-precedence duplicates, stale transient layers, or unsupported platform keys.
- Removing current one-chord APIs without a compatibility inventory and documented migration.

## Impact

- **Files**: Ratcore action/key-sequence modules and projections, `rat-keymap` adapters, action/keybinding editor models, leader/palette/menu/help adapters, workspace-shell command surfaces, replay fixtures, invariant/parity documentation, and action-registry specification deltas.
- **Dependencies**: no Emacs, GPL source, Crossterm, Ratatui, Dioxus, DOM, Iced, keyboard-layout, clock, or executor dependency enters Ratcore.
- **Coordination**: this change depends on semantic action identities and contextual action routing. It consumes the typed application-runtime boundary for accepted dispatch and must not duplicate context predicates or handler selection.
- **Testing**: catalog validation, prefix-trie/resolver properties, precedence and generation tests, capture/edit migration, renderer normalization, introspection snapshots, replay parity, dependency-direction checks, focused package checks, and Cairn gates.
