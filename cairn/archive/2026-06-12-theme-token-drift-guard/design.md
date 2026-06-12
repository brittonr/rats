## Context

Theme tokens are a cross-renderer contract. The safest workflow is editable typed source plus checked-in generated artifacts, with runtime crates consuming generated Rust and CSS instead of evaluating Nickel dynamically.

## Decisions

### 1. Make source freshness a validation gate

**Choice:** A check compares the typed theme token source, generator metadata, and checked-in renderer artifacts, then fails when outputs are stale, missing, or produced by an unsupported generator.

**Rationale:** Theme drift is otherwise easy to miss because each renderer can compile while showing different semantics.

### 2. Keep runtime crates free of Nickel execution

**Choice:** Nickel remains the authoring and validation format. Runtime Rust consumes generated artifacts only.

**Rationale:** This preserves typed configuration benefits without adding runtime toolchain or filesystem requirements to UI crates.

### 3. Preview state groups through fixtures

**Choice:** Theme previews use fixture-backed component state groups shared by Subwayrat and Meteorite where possible, with explicit renderer-specific gaps.

**Rationale:** Theme validation proves artifacts are fresh; previews prove the semantic tokens are visible in real components.

## Risks / Trade-offs

- Freshness hashes can be brittle if generator metadata includes environment-specific fields. Mitigation: hash canonical source and artifact content, not host paths or clocks.
- Theme previews can expand quickly. Mitigation: preview semantic state groups first and leave exhaustive visual catalogs to snapshot docs.
