## Context

The kit should prove that the individual Rats components compose into a coherent app shell. It should not become a monolithic app framework that owns all widget internals.

## Decisions

### 1. Compose existing crates instead of forking behavior

**Choice:** Build the IDE shell from `rat-chrome`, `rat-keymap`, `rat-leaderkey`, `rat-fuzzy`, `rat-tree`, `rat-diff`, `rat-markdown`, `rat-scrolltile`, and other existing crates.

**Rationale:** The kit demonstrates integration and fills glue gaps while preserving specialized crate ownership.

### 2. Use shared actions as the command backbone

**Choice:** Drive default keymaps, command palette entries, menus, toolbars, and shortcuts help from the shared action registry when available.

**Rationale:** An IDE shell needs consistent command behavior across all command surfaces.

### 3. Keep application data pluggable

**Choice:** Define traits or adapters for project tree, editor buffers, diagnostics, tasks, and preview content.

**Rationale:** The kit should be reusable for multiple terminal applications, not tied to one project format.

## Risks / Trade-offs

- The kit could hide lower-level crates. Document it as optional integration glue.
- Too many default panels can increase maintenance cost. Start with a small shell and add panels incrementally.
