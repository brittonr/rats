## Context

Graph ports participate in four coupled structures: the node port vectors, monotonic port allocator, private port-owner index, and edge list. Direct vector replacement can update only the first. The graph therefore needs one aggregate operation.

## Design

`Graph::reconcile_node_ports(node_id, direction, specs)` delegates to a pure planner over cloned existing ports, requested specs, direction, and next id. Labels are the stable reconciliation key.

The planner:

1. rejects duplicate existing or requested labels;
2. reuses the exact port id for a matching label;
3. preserves incident edges only when label and type are unchanged;
4. allocates monotonic fresh ids for new labels with checked exhaustion;
5. classifies deleted ids and type-changed ids whose incident edges must be removed;
6. returns the ordered replacement ports, next allocator value, and cleanup sets.

The shell applies the complete plan without further fallible work: update the selected port vector, remove stale owner entries, register replacement ownership, remove classified incident edges, and commit the allocator. A rename is remove-plus-add; the graph never guesses edge retargeting.

## Non-claims

This preserves graph structural ownership only. Callers retain configuration semantics, workflow validation, persistence, authorization, and external-effect claims.
