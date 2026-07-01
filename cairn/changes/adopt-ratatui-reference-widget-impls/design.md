## Context

Ratatui 0.30 documents reference-based widget impls as the preferred pattern for new widgets. Subwayrat has a mix of consuming `StatefulWidget` implementations, manual frame-render methods, and pure helper functions. The workspace should converge without breaking existing call sites.

## Decisions

### 1. Add reference impls without removing compatibility methods

**Choice:** Introduce `Widget for &Type`, `Widget for &mut Type`, or `StatefulWidget for &Type` where appropriate, while keeping existing public render methods during the migration.

**Rationale:** Consumers can adopt idiomatic Ratatui composition gradually, and existing showcase/application code keeps compiling.

### 2. Choose state ownership deliberately

**Choice:** Use `StatefulWidget` with external state when selection, scroll, or edit state must persist independently of widget reconstruction. Use `Widget for &mut Type` only when the widget intrinsically owns mutable render state.

**Rationale:** Recreating a widget should not accidentally reset application-owned cursor, selection, or scroll state.

### 3. Keep the functional core renderer-free

**Choice:** Extract projection and validation helpers before or alongside trait impls so the trait body remains a thin rendering shell.

**Rationale:** Reference-based rendering should not hide business logic inside buffer mutation code.

### 4. Migrate by widget family

**Choice:** Start with low-risk `rat-widgets` components, then migrate domain widgets such as tables, trees, date inputs, agenda, and node graph as separate slices.

**Rationale:** The workspace contains many widgets with different state models. Family-sized changes are easier to validate and review.

## Risks / Trade-offs

- Adding both compatibility methods and trait impls can duplicate render paths. Prefer compatibility methods delegating to the trait implementation where borrow rules allow it.
- Some widgets currently take `Frame` because they compose overlays. These may need a small adapter before direct `Buffer` rendering is practical.
- `WidgetRef` remains unstable in Ratatui. Prepare for it via reference impls without requiring unstable feature flags.
