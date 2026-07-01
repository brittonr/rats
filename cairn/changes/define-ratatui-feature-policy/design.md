## Context

The root workspace sets `ratatui` to version `0.30` with default features disabled. `rat-showcase` enables `crossterm`, and `rat-keymap` currently enables Ratatui's `crossterm` feature for key event types. Ratzilla and reusable widget crates are sensitive to backend feature leakage. Ratatui's docs also identify optional features and unstable APIs that need explicit opt-in.

## Decisions

### 1. Make reusable crates backend-free by default

**Choice:** Reusable Subwayrat widget crates should not enable terminal backend features unless they are explicitly backend adapters.

**Rationale:** This keeps crates usable in native tests and web/Ratzilla contexts without dragging in terminal setup behavior.

### 2. Keep app-shell backend opt-in explicit

**Choice:** App shells and backend adapters must name the backend feature they need and why.

**Rationale:** Terminal lifecycle, raw mode, and event handling are side effects that belong in imperative shells.

### 3. Treat optional data features as use-case driven

**Choice:** Enable `serde`, `palette`, `macros`, `widget-calendar`, `layout-cache`, `portable-atomic`, or `scrolling-regions` only when a crate has a documented consumer or performance/compatibility reason.

**Rationale:** Optional features should solve a visible problem rather than become transitive defaults.

### 4. Gate unstable Ratatui APIs separately

**Choice:** Unstable features such as widget references or backend writer access require an explicit row in the policy before use in public crates.

**Rationale:** Experimental APIs can change outside normal compatibility expectations. Callers need an owner decision and fallback plan.

## Risks / Trade-offs

- Some crates may currently rely on top-level re-exports that are convenient but not policy-aligned. Migrations should be staged through the dependency-boundary Cairn.
- Backend-free checks may need cargo metadata parsing or scripts to be stable across feature unification.
- Disallowing unstable APIs by default can slow experimentation. Keep experiments in private shells or behind clearly named feature gates.
