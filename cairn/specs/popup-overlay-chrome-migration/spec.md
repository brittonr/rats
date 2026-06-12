# Popup Overlay Chrome Migration Specification

## Purpose

Defines the `popup-overlay-chrome-migration` capability.

## Requirements

### Requirement: Overlay inventory
r[popup_overlay_chrome_migration.inventory] The system MUST maintain an inventory of duplicated popup and overlay render paths before migration, including each surface's owning crate, visibility condition, anchor or centering strategy, size policy, clearing behavior, border/title style, and content ownership.

#### Scenario: Inventory names migration semantics
r[popup_overlay_chrome_migration.inventory.scenario]
- GIVEN a Subwayrat popup surface currently computes its own popup rectangle
- WHEN it is added to the migration inventory
- THEN the inventory records the current geometry, styling, visibility, and content responsibilities needed to preserve behavior.

### Requirement: Public API preservation
r[popup_overlay_chrome_migration.api_preservation] The system SHALL preserve existing public render method signatures and model ownership for migrated popup surfaces unless a separate versioned API change explicitly approves a breaking change.

#### Scenario: Existing showcase call sites still compile
r[popup_overlay_chrome_migration.api_preservation.scenario]
- GIVEN `rat-showcase` calls popup render methods from migrated crates
- WHEN those crates switch their popup shells to `rat-chrome`
- THEN `cargo check -p rat-showcase` succeeds without call-site changes.

### Requirement: Shared overlay shell behavior
r[popup_overlay_chrome_migration.overlay_behavior] The system SHALL use `rat-chrome` primitives for migrated popup shell geometry, clearing, border/title chrome, backdrop or toast placement when applicable, and returned content rectangles while leaving specialized content rendering in the owning crate.

#### Scenario: Owner renders content inside chrome rect
r[popup_overlay_chrome_migration.overlay_behavior.scenario]
- GIVEN a migrated popup surface renders list, tree, command, branch, notification, or search content
- WHEN the popup shell is computed by `rat-chrome`
- THEN the owning crate renders its specialized content inside the returned rect without duplicating popup centering or clearing logic.

### Requirement: Staged migration slices
r[popup_overlay_chrome_migration.staged_migration] The system SHOULD migrate popup overlays in independently testable slices grouped by owning crate or closely related behavior.

#### Scenario: One slice validates before the next
r[popup_overlay_chrome_migration.staged_migration.scenario]
- GIVEN a migration slice changes one crate's popup shell behavior
- WHEN the slice is implemented
- THEN focused tests for that crate pass before another popup crate is migrated.

### Requirement: Overlay migration regression tests
r[popup_overlay_chrome_migration.tests] The system MUST include positive and negative regression tests for migrated overlays, covering visible rendering, hidden no-op behavior, themed styles, empty content, constrained areas, overflow placement, and showcase integration.

#### Scenario: Tiny viewport stays safe
r[popup_overlay_chrome_migration.tests.scenario]
- GIVEN a migrated popup surface is rendered into a tiny viewport
- WHEN the render method runs
- THEN it does not panic, does not write outside the buffer, and produces a deterministic clipped or empty layout.
