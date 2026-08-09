## Why

Meteorite searchable select stores open and query state in separate Dioxus signals. Event closures own focus, blur, filtering, Enter, Escape, and pointer selection order. Its pure core only filters strings and selects the first result. It has no stable active option, complete keyboard traversal, catalog repair, or typed diagnostics.

Subwayrat provides separate selection-list models with index-based navigation. The accepted headless contract identifies listbox and select authority as the most plausible follow-up to tabs. A shared listbox model can remove duplicated selection behavior without moving overlay geometry or text control ownership into Ratcore.

## What Changes

- Define stable option identities, validated catalogs, disabled and hidden state, selection ownership, and explicit listbox policy.
- Define a pure listbox reducer for open, close, query, traversal, focus, activation, cancellation, controlled selection commit, and catalog replacement.
- Reuse accepted prompt, fuzzy, tabs-selection, viewport, and semantic-tree contracts where their policies match.
- Keep listbox-specific behavior in domain-specific types when an existing contract does not match.
- Adapt Meteorite `SearchableSelect` and one Subwayrat `SelectList` path to the same reducer and projection.
- Preserve Dioxus input control, browser focus and blur, terminal overlay geometry, scrolling, callbacks, and caller-owned option payloads.
- Add mounted and plain-data evidence for keyboard, pointer, focus, filtering, replacement, disabled options, and stale input.

## Out of Scope

- A universal collection, form, input, component, or reducer trait.
- Replacing the command palette, prompt session, tabs, native HTML select, or all list widgets.
- Async option providers, filesystem completion, network search, history persistence, or application authorization.
- Shared overlay placement, DOM focus execution, terminal hit testing, or text-editor ownership.
- Migrating tooltip, popover, tree, table, or date-picker state.

## Impact

- **Files**: Ratcore headless listbox modules, `met-widgets` searchable select, one `rat-widgets` select-list adapter, headless inventory, semantic fixtures, and evidence documents.
- **Dependencies**: no Dioxus, Ratatui, browser, terminal, async, channel, provider, or I/O dependency enters Ratcore.
- **Compatibility**: current string options and index selection need adapters. New stable IDs and callback ordering require a documented migration path.
- **Coordination**: use the accepted Dioxus binding and prompt contracts. Do not create a second fuzzy matcher or selected-state authority.
- **Testing**: catalog validation, query and active repair, keyboard and pointer activation, controlled selection, disabled options, blur ordering, replacement, adapter parity, semantics, focused packages, lint, and Cairn gates.
