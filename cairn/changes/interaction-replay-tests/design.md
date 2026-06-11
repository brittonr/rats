## Context

Rats already favors functional core plus imperative shell. Interaction replay should exercise pure model transitions first, then optionally verify renderer output when drawing behavior matters.

## Decisions

### 1. Use logical events instead of backend event structs

**Choice:** Define a small renderer-neutral event script model with key, mouse, resize, text-input, and command-event variants.

**Rationale:** Logical events can replay across ratatui and Dioxus adapters without depending on crossterm or browser event details.

### 2. Snapshot model state before render state

**Choice:** Every replay case asserts final model state and may also assert terminal buffer, DOM-like output, or visual snapshot hashes.

**Rationale:** Model assertions are stable and precise. Render snapshots are valuable but should not be the only oracle.

### 3. Hash replay artifacts with BLAKE3

**Choice:** Persist snapshot hashes and fixture manifests using BLAKE3.

**Rationale:** BLAKE3 is the default content-hash choice and keeps replay evidence cheap to verify.

## Risks / Trade-offs

- Full browser event replay can be much larger than needed. Start with logical events and adapters.
- Snapshot churn can hide regressions. Require explicit expected-state assertions in addition to hashes for behavioral claims.
