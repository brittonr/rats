# Interaction replay fixture adoption

Interaction replay fixtures use renderer-neutral logical events and model-state assertions before any renderer snapshot evidence. The first committed adoption baseline covers tree navigation and command palette selection.

| Widget family | Happy path | Failure path |
| --- | --- | --- |
| Tree navigation | expand `src`, move to `src/lib.rs`, select it, and verify visible rows plus BLAKE3 state evidence | stale focus, out-of-bounds movement, unknown command, malformed text input |
| Command palette | filter for `open`, select `action.open`, and verify query/selection plus BLAKE3 state evidence | disabled action activation, unknown command, malformed text input, out-of-bounds movement |
| Leader-key | future: open menu, enter submenu, activate command | future: disabled action and unsupported key event |
| Chrome menu | future: open menu, move selection, activate enabled item | future: disabled entry activation |
| Spreadsheet | future: edit a cell and assert final model value | future: invalid cell coordinate |
| Nodegraph | future: add edge and assert adjacency | future: missing node edge target |

Replay manifests may include optional renderer artifact hashes, but every behavioral claim should have a final state assertion. Snapshot bytes are identified with BLAKE3 hashes. Widget adapters stay pure: terminal and browser shells translate physical input into logical replay events and do not own the reducer logic.
