## Context

The first migration target is intentionally limited to `rat-widgets` dialogs. This follow-up covers the broader popup family after that dependency and rendering pattern is proven. The target surfaces differ: some are centered modal overlays, some are anchored menus, some are notification toasts, and some are large compare/search popups. A single mechanical replacement would risk behavior drift, so the migration must be staged and tested per surface.

## Decisions

### 1. Inventory before refactoring

**Choice:** Start with an overlay inventory documenting each current popup's anchor strategy, dimensions, visibility flag, clear/backdrop behavior, title/border styling, and content ownership.

**Rationale:** The crates use similar duplicated code with different semantics. An inventory prevents accidentally forcing all overlays into one dialog shape.

### 2. Preserve local content models

**Choice:** Use `rat-chrome` only for shell structure and geometry. List rendering, leader-key item rendering, branch comparison content, search mode labels, selection state, and notification messages remain in their owning crates.

**Rationale:** `rat-chrome` should not become a monolithic widget framework. It supplies reusable chrome; specialized crates keep specialized behavior.

### 3. Migrate in independently testable slices

**Choice:** Migrate one crate or closely related group at a time with positive and negative buffer tests before moving to the next target.

**Rationale:** Overlay rendering is visual and easy to regress. Small slices keep failures attributable and avoid changing multiple popup styles at once.

### 4. Keep public APIs stable

**Choice:** Existing render method signatures stay stable unless a crate already needs a breaking versioned API change for another reason.

**Rationale:** This is an internal deduplication and dogfooding effort. Downstream applications should benefit without rewiring call sites.

## Risks / Trade-offs

- Some existing overlays may rely on bespoke dimensions that do not map exactly to `rat-chrome` defaults. Mitigation: configure `OverlayModel` explicitly and add tests for known viewport sizes.
- Notifications may need toast-specific placement not currently exposed by `rat-chrome`. Mitigation: use `OverlayAnchor` and offsets first; add narrowly scoped `rat-chrome` helpers only if real duplication remains.
- Broad migration touches many crates. Mitigation: land multiple small commits and run focused tests after each surface.
