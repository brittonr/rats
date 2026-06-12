# Terminal IDE kit showcase flow

The optional terminal IDE kit is integration glue over existing Rats primitives. Applications provide project tree, buffer, diagnostics, preview, and task adapters; the shell computes stable regions and projects shared action metadata into menus, leader-key entries, keymaps, command palette rows, and shortcut help.

## Default flow

1. Start with the default shell regions: navigation sidebar, main content, auxiliary preview, command surface, and status bar.
2. Navigate the project tree from the navigation region.
3. Invoke a command from the shared action registry and verify the same label/shortcut appears in keymap, menu, leader-key, palette, and help projections.
4. Open a diff or markdown preview in the auxiliary region.
5. Update status text from task output or diagnostics adapters.

Validation must report missing adapters, disabled actions, shortcut conflicts, and stale layout versions while still exposing a safe fallback shell layout.
