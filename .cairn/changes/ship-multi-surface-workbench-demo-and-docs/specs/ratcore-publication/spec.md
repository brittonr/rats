# Ratcore Publication Specification Delta

## Purpose

Defines evidence-gated crates.io readiness for `ratcore 0.1` and separates readiness from the owner's publication decision.

## ADDED Requirements

### Requirement: Package contents and metadata

r[ratcore_publication.package] `cargo package -p ratcore` MUST include only Ratcore sources, generated theme sources under `ratcore/src/generated/`, `README.md`, `CHANGELOG.md`, and license text, MUST exclude tests' large fixtures and any governance module, and `ratcore/Cargo.toml` MUST declare `rust-version`, `readme`, `documentation`, `keywords`, and `categories`, with `cargo publish --dry-run -p ratcore` passing.

#### Scenario: A governance file in the package fails readiness

r[ratcore_publication.package.scenario]
- GIVEN a probe that restores `ratcore/src/host_portability.rs`
- WHEN `cargo xtask check ratcore-publication` inspects `cargo package --list -p ratcore`
- THEN it MUST fail naming the file.

### Requirement: Semver baseline and changelog

r[ratcore_publication.semver] Ratcore MUST check in a public-API inventory as the `0.1` semver baseline, a written semver policy, and `ratcore/CHANGELOG.md`, and the readiness check MUST fail when the public API changes without a matching inventory and changelog update.

#### Scenario: An unrecorded API removal fails

r[ratcore_publication.semver.scenario]
- GIVEN removal of a public function from `ratcore::query` with no inventory or changelog change
- WHEN `cargo xtask check ratcore-publication` runs
- THEN it MUST fail naming the removed item.

### Requirement: Declared targets have fresh evidence

r[ratcore_publication.fresh_targets] Ratcore MUST declare in its README only exact targets whose `pure-core` cells are `Supported` at the release source hash, and readiness MUST require `cargo xtask matrix check --require-fresh pure-core` to pass for those targets.

#### Scenario: A stale target blocks readiness

r[ratcore_publication.fresh_targets.scenario]
- GIVEN `wasm32-unknown-unknown` declared and its `pure-core` cell stale
- WHEN readiness is evaluated
- THEN it MUST fail naming the target and cell.

### Requirement: Publication is an owner decision

r[ratcore_publication.owner_decision] `docs/package-inventory.tsv` MUST NOT mark Ratcore `published` until the owner's decision and the published version are recorded, and no automated job MUST run `cargo publish` for Ratcore.

#### Scenario: Readiness alone does not publish

r[ratcore_publication.owner_decision.scenario]
- GIVEN every readiness check passing and no recorded owner decision
- WHEN the inventory rail runs
- THEN Ratcore MUST remain `approved` and a `published` row MUST fail the rail.
