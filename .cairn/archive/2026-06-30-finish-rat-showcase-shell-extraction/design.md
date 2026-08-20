## Context

The accepted `showcase-shell` spec already requires a modular tab shell and behavioral parity. This change narrows that broad requirement into a completion slice for the remaining large entrypoint and tab bodies. The goal is maintainability only: users should not observe different CLI behavior, tab labels, key handling, or exported evidence.

## Decisions

### 1. Make `main.rs` a thin imperative shell

**Choice:** Keep `main.rs` responsible for argument collection, calling the CLI parser, and delegating to the application runner.

**Rationale:** The entrypoint should be boring and hard to break. CLI parsing, terminal lifecycle, app state, and tab logic become independently testable modules.

### 2. Use tab modules instead of a generic plugin framework

**Choice:** Extract concrete tab modules under `tabs/*` with a small shared contract for identity, state construction, input action handling, rendering, help metadata, and optional export contribution.

**Rationale:** The current showcase is a single binary, not a dynamic plugin host. Concrete modules keep type checking strong and avoid premature abstraction while still isolating tab-local logic.

### 3. Treat export order as a stable registry concern

**Choice:** Move Typst export assembly behind a deterministic registry that preserves the existing tab/export ordering and fixture IDs.

**Rationale:** Export output is release evidence. Extraction must not reorder generated sections accidentally.

### 4. Test failure routes before moving more code

**Choice:** Add route tests for unknown tab IDs, unsupported actions, disabled actions, and missing export contributors before large tab extractions.

**Rationale:** Negative tests make the new module boundaries safer and keep invalid state from panicking or mutating the selected tab.

## Risks / Trade-offs

- Temporary duplication may exist while tab bodies move. Prefer a short-lived adapter over a risky big-bang rewrite.
- A module contract that is too abstract could obscure simple demo code. Keep the contract small and based on current behavior.
- Export snapshot comparison must allow intentional whitespace-only formatting only when evidence records the difference.
