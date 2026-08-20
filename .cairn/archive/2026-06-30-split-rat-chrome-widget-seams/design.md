## Context

`rat-chrome` provides reusable structural TUI chrome. Its models are intentionally application-owned and renderer-adjacent, but large files currently make the pure/renderer boundary less visible. The extraction should improve local modularity without changing visible rendering or requiring downstream callers to rewrite imports.

## Decisions

### 1. Split by responsibility, not by type count

**Choice:** Use module boundaries such as `model`, `nav`, `reducer`, `layout`, `style`, and `render` when a primitive owns multiple responsibilities.

**Rationale:** This mirrors the functional-core / imperative-shell boundary: pure state and geometry can be tested directly, while ratatui drawing remains isolated.

### 2. Start with `MenuBar`

**Choice:** Treat `MenuBarModel`, dropdown navigation, width/truncation calculation, and rendering as the first extraction target.

**Rationale:** The menu bar is large, interactive, and used by showcase chrome. It provides enough surface area to prove the seam before applying the pattern to other primitives.

### 3. Preserve caller-facing imports

**Choice:** Re-export moved types/functions from the existing module path unless a name is intentionally deprecated in a separate behavior change.

**Rationale:** Modularity should reduce maintenance risk, not force churn across showcase and downstream crates.

### 4. Use constrained geometry as the negative-test anchor

**Choice:** Add negative tests for empty menus, disabled items, tiny rectangles, overflow labels, submenu edge placement, and impossible dropdown dimensions.

**Rationale:** These cases prove the extracted pure layout/reducer code fails safely before render code draws anything.

## Risks / Trade-offs

- Fine-grained modules can become noisy if applied to very small primitives. Use the split only where a file combines multiple responsibilities.
- Preserving re-exports may temporarily hide the new structure from callers. That is acceptable while the extraction is behavior-preserving.
- Some helper functions may need visibility changes. Prefer `pub(crate)` over public API expansion unless a caller needs the seam.
