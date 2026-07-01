# Showcase Fixtures Specification Delta

## Purpose

Adds a browser showcase catalog and portal surface so the existing Meteorite and Subwayrat web showcases are discoverable from shared, validated fixture metadata.

## Requirements

### Requirement: Browser showcase catalog
r[showcase_fixtures.browser_showcase_catalog] The system SHALL define a renderer-neutral browser showcase catalog that lists web-capable showcase entries with stable entry IDs, renderer labels, package names, crate paths, launch commands, bundle commands, validation profile labels, supported fixture IDs, evidence links, and unsupported reasons where applicable.

#### Scenario: Catalog names available browser showcases
r[showcase_fixtures.browser_showcase_catalog.scenario]
- GIVEN the repository contains Meteorite and Subwayrat browser showcase shells
- WHEN the built-in browser showcase catalog is built
- THEN it lists entries for `met-showcase` and `rat-ratzilla`, names their renderer labels, includes supported fixture IDs from shared showcase data, and points to validation or evidence documentation.

#### Scenario: Invalid catalog fails deterministically
r[showcase_fixtures.browser_showcase_catalog.validation]
- GIVEN a browser showcase catalog has duplicate entry IDs, a missing renderer label, a missing launch or bundle command, a complete evidence status without validation links, or an unsupported row without a reason
- WHEN catalog validation runs
- THEN it returns deterministic diagnostics naming the entry ID, field, and missing or inconsistent evidence instead of silently dropping the row.

### Requirement: Browser showcase surface
r[showcase_fixtures.browser_showcase_surface] The system SHOULD expose a repo-owned browser showcase landing surface backed by the browser showcase catalog, allowing users to discover Meteorite web and Subwayrat Ratzilla web showcase targets without knowing internal crate paths.

#### Scenario: Landing surface displays catalog facts
r[showcase_fixtures.browser_showcase_surface.scenario]
- GIVEN the browser showcase catalog validates
- WHEN the browser showcase landing surface is rendered or generated
- THEN it displays each catalog entry's title, renderer label, package path, supported fixture IDs, launch command, validation profile, evidence status, and unsupported reasons using the shared catalog data.

#### Scenario: Landing surface keeps gaps visible
r[showcase_fixtures.browser_showcase_surface.validation]
- GIVEN a catalog entry has missing browser tooling, unsupported native-only behavior, incomplete smoke evidence, or a fixture unsupported by a renderer
- WHEN the landing surface renders the catalog
- THEN the row remains visible with a deterministic diagnostic or unsupported reason rather than being omitted or marked complete.
