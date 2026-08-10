## Why

Subwayrat and Meteorite provide menus, context menus, leader menus, and dialogs. Their renderers own separate navigation, visibility, dismissal, focus, and activation behavior.

Some Meteorite menu items store executable closures. Some Subwayrat menu paths return labels as action identity. Dialog close and button behavior also use renderer-local callbacks or mutable models. These paths cannot prove shared disabled-item, submenu, dismissal, focus-return, stale-catalog, or activation behavior.

## What Changes

- Inventory maintained menu, context-menu, leader-menu, and dialog behavior across Ratcore, Subwayrat, and Meteorite.
- Define a pure menu interaction model with stable item and action identities, hierarchy, eligibility, focus, open path, generation, and policy.
- Define a separate dialog interaction model with stable control identities, caller-controlled open state, focus, dismissal reason, and activation proposals.
- Add typed messages, intents, diagnostics, invalidation, and immutable semantic projections for both families.
- Add explicit overlay lifecycle facts for open, dismiss, focus request, and focus return without sharing renderer focus execution.
- Adapt bounded production slices in `rat-chrome`, `rat-widgets`, `met-widgets`, `met-overlay`, and `met-leaderkey`.
- Replace callback-bearing shared item data and label-based action identity with caller-owned payload lookup by stable identity.
- Add keyboard, pointer, stale-replacement, disabled, nested, dismissal, focus, and cross-renderer evidence.

## Out of Scope

- Popup geometry, collision detection, DOM portals, Ratatui buffers, CSS, animation, and native focus-trap implementation.
- Arbitrary callback storage, command execution, authorization, persistence, and downstream effects.
- Command-palette query behavior, listbox behavior, operating-system menu integration, and mobile navigation.
- A universal overlay, widget, runtime, or renderer trait.
- Visual parity between terminal cells and browser markup.

## Impact

- **Files**: Ratcore menu and dialog interaction modules, named renderer adapters, semantic fixtures, inventory, and evidence documentation.
- **Dependencies**: no Dioxus, Ratatui, DOM, terminal, executor, clock, callback, or I/O dependency enters Ratcore.
- **Compatibility**: public renderer components can keep wrappers, but callback-bearing menu items need typed identity adapters and migration notes.
- **Coordination**: use action registry, leader-key, focus, semantic-tree, popup chrome, and application-authority contracts.
- **Testing**: nested catalogs, stale updates, disabled entries, focus movement, activation, dismissal, focus return, adapters, lint, and Cairn gates.
