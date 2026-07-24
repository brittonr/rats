## Why

`rat-nodegraph::Graph` owns node/port identities, the port-owner index, incident edges, and monotonic allocation, but consumers can currently mutate `Node::input_ports` and `Node::output_ports` directly through `node_mut`. Adding or removing ports that way leaves the private owner index and edges stale. Lattice condition-branch editing needs label-stable port reconciliation without bypassing those invariants.

## What Changes

- Add a graph-owned port reconciliation operation for either input or output ports.
- Preserve ids and edges for unchanged label/type pairs, allocate fresh ids for new labels, remove deleted ports and incident edges, and remove incident edges when a retained label changes type.
- Reject missing nodes, duplicate requested labels, ambiguous duplicate existing labels, and identifier exhaustion before mutation.
- Split pure reconciliation planning from the thin in-memory graph mutation shell.
- Add positive and negative tests for identity/edge preservation, additions, removals, type changes, owner-index correctness, duplicate rejection, and atomic failure.

## Out of Scope

- Inferring semantic renames, retargeting removed-port edges, editing node configuration, or owning product-specific branch policy.
- Claiming graph reconciliation proves workflow correctness or application-level compatibility.
