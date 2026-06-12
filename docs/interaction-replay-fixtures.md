# Interaction replay fixture adoption

Interaction replay fixtures use renderer-neutral logical events and model-state assertions before any renderer snapshot evidence.

Recommended adoption targets:

| Widget family | Happy path | Failure path |
| --- | --- | --- |
| Tree navigation | move focus through visible rows and select an ID | stale focus target and out-of-bounds mouse input |
| Leader-key | open menu, enter submenu, activate command | disabled action and unsupported key event |
| Chrome menu | open menu, move selection, activate enabled item | disabled entry activation |
| Spreadsheet | edit a cell and assert final model value | invalid cell coordinate |
| Nodegraph | add edge and assert adjacency | missing node edge target |

Replay manifests may include optional renderer artifact hashes, but every behavioral claim should have a final state assertion. Snapshot bytes are identified with BLAKE3 hashes.
