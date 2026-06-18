## Context

The accepted interaction replay spec already covers renderer-neutral scripts, deterministic runner behavior, snapshot hashes, and initial widget adoption. The next useful slice is adoption breadth: make fixture coverage visible, add high-interaction scripts, and keep invalid replay inputs failing closed.

## Decisions

### 1. Start with an adoption matrix

**Choice:** Document each target widget with fixture IDs, model adapter availability, positive scripts, negative scripts, state assertions, renderer snapshot status, and unsupported reasons.

**Rationale:** A matrix turns replay adoption into a drainable queue and prevents incomplete fixtures from looking like complete coverage.

### 2. Drive pure model adapters first

**Choice:** Replay scripts should target pure model adapters before terminal or browser renderers.

**Rationale:** Model-level replay is deterministic, fast, and does not require standing up the world. Renderer snapshots can then bind visual evidence to an already-proven state.

### 3. Pair happy-path and failure-path fixtures

**Choice:** Every newly adopted widget must include at least one valid multi-step interaction and one invalid or boundary case.

**Rationale:** Negative scripts prove stale focus, disabled actions, malformed text input, and out-of-bounds movement fail safely.

### 4. Use BLAKE3 for new evidence hashes

**Choice:** New replay and snapshot evidence should use BLAKE3 hashes unless an existing artifact contract requires another algorithm.

**Rationale:** BLAKE3 is the workspace default for deterministic content hashing and evidence binding.

## Risks / Trade-offs

- Some existing widgets may not expose pure model adapters yet. Those gaps should appear as explicit unsupported reasons in the matrix.
- Renderer snapshots can be brittle if they assert layout details too early. Prefer logical state assertions first and add visual hashes only when artifacts are deterministic.
