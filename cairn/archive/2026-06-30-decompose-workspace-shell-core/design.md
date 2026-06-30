## Context

The workspace shell is a shared core for terminal IDE and workspace-control behavior. It already follows the renderer-neutral direction, but the single-file shape makes it difficult to maintain and test by responsibility. The extraction should keep the accepted `terminal_ide_kit` API stable while making each invariant easier to locate.

## Decisions

### 1. Split pure implementation behind the existing public module

**Choice:** Introduce `ratcore/src/workspace_shell/` modules and re-export the same public items through `ratcore::terminal_ide_kit`.

**Rationale:** Consumers should not need to know whether the implementation lives in one file or several. The modularity benefit is internal clarity and smaller tests.

### 2. Put commands and reducers in separate modules

**Choice:** Keep command/action definitions separate from reducer application and effect-request projection.

**Rationale:** Command shape is an API contract; reducer behavior is the deterministic state transition. Separating them reduces churn when either evolves.

### 3. Keep validation independent from projection

**Choice:** Put duplicate ID checks, stale live ID detection, unsupported restore shapes, and diagnostic assembly in validation-focused modules, while view/projection helpers remain separate.

**Rationale:** Validation invariants are the safety boundary. Projection code should consume accepted state and diagnostics rather than recompute them ad hoc.

### 4. Preserve purity with targeted smoke checks

**Choice:** Add focused grep/static checks or review evidence that the workspace shell modules do not import renderer or I/O dependencies.

**Rationale:** Splitting files can accidentally introduce convenience imports. The core must remain testable without standing up terminal, browser, filesystem, or process state.

## Risks / Trade-offs

- Public re-export stability may require temporary aliases. Keep aliases until downstream consumers are updated under a separate API cleanup.
- Splitting tests too aggressively can hide cross-module behavior. Keep reducer integration tests alongside smaller module tests.
- The extraction should not rename requirement IDs or accepted diagnostic variants unless a behavior change is explicitly approved.
