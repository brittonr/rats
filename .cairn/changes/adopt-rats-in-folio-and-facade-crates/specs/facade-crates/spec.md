# Facade Crates Specification Delta

## Purpose

Defines curated per-stack facade crates over the internal packages and the maturity and publication graduation path.

## ADDED Requirements

### Requirement: Curated facade set

r[facade_crates.set] The workspace MUST provide exactly the facades `ratcore`, `subwayrat` (`subwayrat/crates/subwayrat`), `meteorite` (`meteorite/crates/meteorite`), `rats-iced` (`iced/crates/rats-iced`), and `rats-sim`, each listed in `docs/package-inventory.tsv`; `subwayrat`, `meteorite`, and `rats-iced` MUST carry role `facade`.

#### Scenario: An unlisted facade fails the inventory rail

r[facade_crates.set.scenario]
- GIVEN a new package with only `pub use` items and no inventory row
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming the package as missing from the inventory.

### Requirement: Facades only re-export

r[facade_crates.reexport_only] A `facade` package MUST contain only `pub use` of `public-library` packages of its own stack and feature declarations, and MUST NOT define types, functions, traits, or macros or re-export `evidence-fixture`, `application`, `rats-verify`, or `rats-xtask` packages.

#### Scenario: A facade-defined type is rejected

r[facade_crates.reexport_only.scenario]
- GIVEN a probe adding `pub struct App;` to `subwayrat/crates/subwayrat/src/lib.rs`
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming the facade and the item.

### Requirement: Graduation path

r[facade_crates.graduation] Maturity MUST advance only `experimental → preview → maintained` and publication only `not-approved → approved → published`; `maintained` MUST require a named owner, documented public API, package-scoped rails, supported host-portability cells for each declared target, and two consumers at least one outside its own showcase; `approved` MUST additionally require a recorded owner decision, semver policy, MSRV, license and notice audit, and a passing `cargo package`; a facade MUST NOT exceed the minimum maturity or publication of its members.

#### Scenario: An under-evidenced promotion is refused

r[facade_crates.graduation.scenario]
- GIVEN `rat-table` marked `maintained` with one consumer and stale `reusable-subwayrat` cells
- WHEN `cargo xtask hygiene` validates the inventory
- THEN it MUST fail listing each unmet criterion, and `subwayrat` MUST NOT be allowed above `preview` while any member is `preview`.
