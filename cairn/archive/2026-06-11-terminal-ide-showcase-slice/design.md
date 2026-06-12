## Context

`ratcore::terminal_ide_kit` already computes deterministic shell regions, validates adapter availability, and projects shared action metadata. `rat-showcase` already demonstrates individual widgets and `rat-chrome` primitives, but no tab ties those capabilities into the accepted terminal IDE workflow.

## Decisions

### 1. Showcase-only first slice

**Choice:** Add a static, deterministic `Terminal IDE` showcase tab instead of a new crate or full application shell.

**Rationale:** The accepted spec asks for an optional kit and showcase flow. A showcase tab validates composition and discoverability while keeping the imperative shell thin and avoiding premature application data ownership.

### 2. Pure model before rendering

**Choice:** Build a small pure `TerminalIdeShowcaseModel` from `ratcore::terminal_ide_kit::build_ide_shell`, then render that model in `rat-showcase`.

**Rationale:** This keeps layout/action/diagnostic decisions testable without a terminal. Rendering remains a boring ratatui shell over deterministic data.

### 3. Reuse existing widgets first

**Choice:** Use existing `rat-chrome`, `rat-tree`, `rat-diff`, `rat-markdown`, and paragraph/status primitives for the demonstration.

**Rationale:** The goal is integration evidence for reusable Rats components, not another bespoke widget crate.

## Risks / Trade-offs

- The first slice is illustrative rather than a fully interactive IDE. Mitigation: make the visible regions, command surfaces, adapters, diagnostics, diff, preview, and status explicit so future slices have stable expansion points.
- `rat-showcase` is a binary crate with limited direct unit-test coverage. Mitigation: keep sample data construction pure and add positive/negative assertions around the model plus a command/export-level discoverability check.
