## Context

The root workspace dependency sets `ratatui = { version = "0.30", default-features = false }`. Reusable Subwayrat crates typically import `ratatui::buffer`, `ratatui::layout`, `ratatui::style`, `ratatui::text`, and `ratatui::widgets`, while `rat-showcase` opts into `features = ["crossterm"]`. Ratatui's 0.30 module split creates a cleaner dependency boundary for widget libraries.

## Decisions

### 1. Audit before migrating manifests

**Choice:** Produce a crate-by-crate classification before changing dependency declarations.

**Rationale:** Some crates need top-level `ratatui` because they rely on re-exports, backends, or app-shell convenience. Others can move to `ratatui-core` without user-visible behavior changes.

### 2. Preserve public APIs while changing imports

**Choice:** Keep public widget/model types and method names stable unless a separate API Cairn approves a change.

**Rationale:** This is a dependency-boundary cleanup. Public behavior changes would make regressions harder to attribute.

### 3. Keep backend features shell-owned

**Choice:** Backend features such as `crossterm`, terminal initialization, and event reading remain in application shells or explicit backend adapter crates.

**Rationale:** Reusable widget crates should compile without pulling terminal backend behavior into web or test consumers.

### 4. Use focused checks per crate slice

**Choice:** Validate each migrated crate with package checks and wasm/web checks only where the crate participates in Ratzilla.

**Rationale:** The workspace is large and has pre-existing debt. Focused checks keep evidence tied to the dependency change.

## Risks / Trade-offs

- Direct `ratatui-core` and `ratatui-widgets` dependencies may require import churn even when behavior stays identical.
- Some Ratatui extension traits or re-exports may not be available from the narrower crates. Keep those crates on top-level `ratatui` and document why.
- Dependency-tree improvements can be hard to observe without a stable cargo-tree receipt. Add a deterministic summary to docs when possible.
