# Ratcore Kernel Boundary Specification Delta

## Purpose

Defines Ratcore as a lean renderer-neutral headless UI logic kernel with no workspace-governance surface, and fixes the dependency direction between Ratcore, the internal `rats-verify` governance library, and the `rats-xtask` CLI.

## ADDED Requirements

### Requirement: Governance modules live outside Ratcore

r[ratcore_kernel_boundary.governance_eviction] Ratcore MUST NOT export `host_portability`, `renderer_parity`, `renderer_target_policy`, `ratatui_integration`, or `snapshot_docs`, nor the evidence-classified items of `interaction_replay`; that governance policy MUST live in the unpublished `rats-verify` crate and MUST NOT be re-exported or aliased from Ratcore under an old module name. Ratcore MAY retain the renderer-neutral `showcase_fixtures` fixture schema and built-in catalog, the `showcase_renderers` identity and scope vocabulary, and the `arlan_vault` port catalog only as classified runtime contracts consumed by `public-library` packages, and MUST NOT gain a dependency on `rats-verify`. `subwayrat_web_renderer` stays wholly in Ratcore because it has no evidence-classified item.

#### Scenario: The kernel API has no governance path

r[ratcore_kernel_boundary.governance_eviction.scenario]
- GIVEN the workspace after the move
- WHEN the checked `ratcore/public-api.tsv` baseline and `ratcore/src/lib.rs` are scanned for the evicted module names
- THEN none MUST appear, a probe that re-adds any evicted `pub mod` to Ratcore MUST fail the hygiene rail, and the retained fixture, vocabulary, and Vault modules MUST pass the same rail.

### Requirement: Moved policy is behavior-preserving

r[ratcore_kernel_boundary.behavior_preserved] Every generated view and receipt-validation result produced from a moved module MUST be byte-identical before and after the move, and the moved tests MUST keep their names and assertions.

#### Scenario: Generated views do not drift during the move

r[ratcore_kernel_boundary.behavior_preserved.scenario]
- GIVEN generated views under `docs/generated/host-portability/`, `docs/generated/host-portability-matrix/`, and the snapshot manifest captured before the move
- WHEN `cargo xtask bless --check` runs after the move
- THEN it MUST report no drift, and a deliberate one-byte policy change MUST make it fail naming the view.

### Requirement: Runtime contracts stay with their consumers

r[ratcore_kernel_boundary.runtime_contracts] Items of `subwayrat_web_renderer` and `interaction_replay` used at runtime by a package whose inventory role is `public-library` MUST remain in Ratcore or move into that library, and MUST NOT move into `rats-verify`.

#### Scenario: Ratzilla and Iced libraries build without the governance crate

r[ratcore_kernel_boundary.runtime_contracts.scenario]
- GIVEN `rat-ratzilla` and `iced-widgets` after the move
- WHEN their dependency trees are resolved
- THEN neither MUST contain `rats-verify` or `rats-xtask`, and both MUST compile for their declared targets.

### Requirement: Dependency direction is graph-enforced

r[ratcore_kernel_boundary.dependency_direction] Ratcore MUST NOT depend on `rats-verify`, `rats-xtask`, Ratatui, Crossterm, Dioxus, Iced, or any `rat-*`, `met-*`, or `iced-*` package; `rats-verify` MUST NOT depend on a renderer, terminal, browser, or Iced crate; and no `public-library` package MUST depend on `rats-verify` or `rats-xtask`.

#### Scenario: A forbidden edge fails the hygiene rail

r[ratcore_kernel_boundary.dependency_direction.scenario]
- GIVEN a probe manifest that adds `rats-verify` to `rat-widgets` or `ratatui` to `ratcore`
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail with a stable diagnostic naming the package, the forbidden dependency, and the rule.

### Requirement: Ratcore has no ambient effects

r[ratcore_kernel_boundary.ambient_effects] Ratcore sources MUST NOT use `std::fs`, `std::env`, `std::process`, `std::net`, `std::time::Instant`, or `std::time::SystemTime`, and the hygiene rail MUST publish a `no_std` + `alloc` readiness report listing every remaining `std`-only item without claiming `no_std` support.

#### Scenario: An ambient clock in Ratcore is rejected

r[ratcore_kernel_boundary.ambient_effects.scenario]
- GIVEN a probe that adds `std::time::Instant::now()` to a Ratcore reducer
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming the file and the forbidden path, and the readiness report MUST NOT state that Ratcore is `no_std`.
