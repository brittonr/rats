## Context

Ratatui's docs recommend `run` for normal applications, `init`/`restore` or `try_*` helpers for manual control, and `init_with_options` / `TerminalOptions { viewport: Viewport::Inline(..) }` for inline UIs. The current showcase manually enables raw mode, enters alternate screen, enables mouse capture, constructs a `CrosstermBackend`, and restores state at the end.

## Decisions

### 1. Preserve observable terminal behavior first

**Choice:** Capture current showcase behavior and mouse-capture expectations before changing lifecycle code.

**Rationale:** Ratatui helpers do not automatically cover every custom shell concern, such as mouse capture. Migration must not regress interaction support.

### 2. Prefer `try_*` helpers when shell-owned error handling matters

**Choice:** Use Ratatui's fallible helpers where the shell needs explicit restoration errors, but keep manual setup when a helper cannot express required behavior.

**Rationale:** Terminal restoration is a side-effect boundary. Explicit errors are easier to validate than panics in application shells.

### 3. Treat inline rendering as an architecture decision

**Choice:** Evaluate `rat-inline` against Ratatui's native inline viewport and either integrate with it or record a divergence reason with tests.

**Rationale:** Two inline renderers can be valid if they solve different problems, but the difference must be intentional and visible.

### 4. Keep terminal I/O out of Ratcore

**Choice:** Lifecycle and inline terminal mutation stay in Subwayrat app/backend crates; Ratcore only owns pure view-tree, commit, and projection logic.

**Rationale:** This preserves the existing functional-core / imperative-shell boundary.

## Risks / Trade-offs

- `ratatui::run` may not cover mouse capture or custom terminal setup without additional shell code.
- Terminal lifecycle behavior is hard to unit test without real terminals. Use pure helper tests plus smoke evidence where direct tests are impractical.
- Native inline viewport integration may require API changes in `rat-inline`; keep compatibility adapters until callers can migrate.
