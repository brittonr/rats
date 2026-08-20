## Context

The existing showcase fixture model and snapshot docs flow establish the raw pieces for parity, but they do not yet define a release-facing baseline. A small, explicit baseline lets Rats advertise cross-renderer coverage while still allowing renderer-specific examples and known gaps.

## Decisions

### 1. Treat the parity baseline as a product contract

**Choice:** The baseline names selected fixture IDs, component families, supported renderer labels, generated documentation targets, snapshot evidence status, and unsupported reasons.

**Rationale:** A release-facing matrix is easier to review than separate fixture, docs, and manifest outputs. It also makes intentional gaps distinguishable from silent regressions.

### 2. Keep renderers responsible for presentation

**Choice:** The parity layer checks fixture support and evidence presence, but `rat-showcase`, `met-showcase`, `rat-typst`, and web evidence adapters still own rendering details.

**Rationale:** Parity should prove comparable behavior and coverage without forcing the terminal and web renderers into identical layouts.

### 3. Reuse snapshot manifests for evidence binding

**Choice:** A supported parity row must point at generated documentation and snapshot manifest entries with BLAKE3 artifact hashes.

**Rationale:** The existing manifest model already captures artifact freshness. Reusing it avoids a second evidence format.

## Risks / Trade-offs

- The first baseline may feel smaller than the full component catalog. Mitigation: choose representative shared surfaces and make unsupported rows explicit.
- Generated parity docs can become noisy if every renderer detail is included. Mitigation: publish stable support/evidence fields and leave visual detail in component pages.
