## Context

The workspace already documents focused validation commands and quality-drain evidence. Modularity refactors need a repeatable evidence shape that answers: what was split, which pure cores were extracted, which shell owns side effects, which public APIs stayed stable, which negative paths were tested, and which focused checks passed or were blocked.

## Decisions

### 1. Start as documented evidence, automate only where useful

**Choice:** Add a named modularity boundary validation profile in documentation first, then wire it into `tools/check-workspace.sh` only if the commands are stable and cheap enough.

**Rationale:** A checklist can guide immediate refactors. Automation should not become brittle or slow before the evidence shape settles.

### 2. Validate boundaries by dependency direction

**Choice:** Pure modules should not import renderer, filesystem, process, clock, environment, or async runtime dependencies; shells should be the only modules that perform I/O or backend integration.

**Rationale:** Dependency direction is observable and easy to review. It directly supports functional-core / imperative-shell modularity.

### 3. Require negative tests for new seams

**Choice:** Every extracted reducer, layout helper, router, adapter, or shared contract gets invalid-input or boundary-condition tests alongside happy-path tests.

**Rationale:** New module seams often fail at boundaries. Negative tests prove invalid routes, impossible geometry, missing adapters, malformed models, and unsupported actions fail closed.

### 4. Maintain a hotspot inventory

**Choice:** Track large files and mixed-responsibility modules with owner, recommended seam, validation command, and next action.

**Rationale:** This turns future modularization into a ranked queue rather than a subjective cleanup discussion.

## Risks / Trade-offs

- A validation profile can become busywork if it requires too much documentation for tiny changes. Scope it to non-trivial modularity refactors.
- Static dependency checks may need curated allowlists for generated code or renderer-facing modules.
- Hotspot size alone is not a bug. The inventory must include responsibility mixing and testability, not just line count.
