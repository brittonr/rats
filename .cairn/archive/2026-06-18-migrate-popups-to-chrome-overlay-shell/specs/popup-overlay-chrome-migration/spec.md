# Popup Overlay Chrome Migration Specification Delta

## Purpose

Extends popup overlay migration with an inventory-driven rollout and explicit regression matrix for migrated surfaces.

## Requirements

### Requirement: Shared shell rollout
r[popup_overlay_chrome_migration.shared_shell_rollout] The system SHALL migrate popup and overlay surfaces to the `rat-chrome` overlay shell through inventory-driven, independently testable crate slices that preserve public render APIs, model ownership, visibility behavior, anchoring or centering semantics, size policy, clearing behavior, themed chrome, and owner-rendered content.

#### Scenario: Inventory drives one popup migration slice
r[popup_overlay_chrome_migration.shared_shell_rollout.scenario]
- GIVEN the popup inventory records a surface's owner crate, visibility condition, anchor or centering strategy, size policy, clearing behavior, border/title style, and content ownership
- WHEN that surface is migrated to the shared `rat-chrome` overlay shell
- THEN existing public call sites still compile, shell geometry and chrome come from `rat-chrome`, and the owning crate renders specialized content inside the returned content rectangle.

### Requirement: Overlay regression matrix
r[popup_overlay_chrome_migration.regression_matrix] The system MUST maintain a regression matrix for each migrated popup surface covering visible rendering, hidden no-op behavior, themed styles, empty content, constrained areas, tiny viewports, overflow placement, and showcase integration where applicable.

#### Scenario: Migration cannot complete without required rows
r[popup_overlay_chrome_migration.regression_matrix.scenario]
- GIVEN a popup surface has been migrated to the shared overlay shell
- WHEN the migration evidence is reviewed
- THEN completion is blocked unless the regression matrix names the surface, required cases, passing checks, unsupported case reasons, and showcase integration evidence.
