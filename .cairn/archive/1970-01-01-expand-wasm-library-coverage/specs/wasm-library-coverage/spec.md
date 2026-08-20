# WASM Library Coverage Specification Delta

## Purpose

Defines exact compile-only WASM coverage for reusable Rats package profiles while keeping identity generation and browser mechanisms at named owner edges.

## ADDED Requirements

### Requirement: Generated WASM library inventory

r[wasm_library_coverage.inventory] The system MUST derive ordered reusable Subwayrat and Meteorite component-library WASM package profiles from the accepted portability inventory and MUST record exact target, package role, default/requested features, exclusions, package-set hash, and current blocker state.

#### Scenario: Profile drift fails closed

r[wasm_library_coverage.inventory.scenario]
- GIVEN a reusable package is added, removed, reordered, reclassified, feature-changed, or replaced by a native-scoped package
- WHEN the WASM library inventory is validated
- THEN the generated profile and prior receipts MUST become stale or invalid, and the package MUST NOT be silently omitted from the compile command.

### Requirement: Caller-owned reusable identity generation

r[wasm_library_coverage.identity_generation] Reusable library state included in a maintained WASM profile MUST consume caller-supplied typed identities for new authoritative objects and MUST NOT acquire native randomness, Web Crypto, browser globals, RNG handles, or retained generator callbacks as a default creation mechanism.

#### Scenario: Layer and docking creation preserve identity authority

r[wasm_library_coverage.identity_generation.scenario]
- GIVEN an application requests a new layer or docking node with a current model generation and a supplied typed identity
- WHEN the reusable model validates the creation
- THEN it MUST accept a unique valid identity or reject duplicate, malformed, stale, or wrong-domain input atomically, and equal backing UUID bytes MUST NOT attach another authority domain implicitly.

### Requirement: Reusable Subwayrat WASM compile profile

r[wasm_library_coverage.subwayrat_profile] Every conforming reusable Subwayrat package in the generated profile MUST compile with the recorded feature graph for exact target `wasm32-unknown-unknown` without Crossterm, native terminal lifecycle, unresolved randomness, or browser-global acquisition entering reusable defaults.

#### Scenario: Complete generated Subwayrat profile compiles

r[wasm_library_coverage.subwayrat_profile.scenario]
- GIVEN the accepted portability inventory and locked dependency graph
- WHEN the repository-owned reusable Subwayrat WASM profile runs
- THEN every generated member MUST be checked, any member failure MUST fail the profile, and success MUST remain compile-only evidence.

### Requirement: Meteorite component WASM compile profile

r[wasm_library_coverage.meteorite_profile] The system SHALL maintain a distinct exact-target compile profile for conforming Meteorite component libraries and the umbrella package with explicit web/default feature selection, separate from `met-showcase` and browser runtime harness profiles.

#### Scenario: Component profile excludes application evidence

r[wasm_library_coverage.meteorite_profile.scenario]
- GIVEN Meteorite component libraries, application shells, and evidence harnesses share a workspace
- WHEN component profile membership is generated
- THEN all conforming reusable members MUST be included, while shells and harnesses MUST remain in their own roles and MUST NOT use a library compile receipt as mounted runtime evidence.

### Requirement: WASM library dependency boundary

r[wasm_library_coverage.boundary] Ratcore and reusable WASM profile APIs MUST contain only plain values, typed intents, validation, reducers, projections, and content-free diagnostics; concrete browser, renderer, RNG, terminal, executor, process, filesystem, and host handles MUST terminate at named adapters or application shells.

#### Scenario: Browser mechanism cannot leak through a green build

r[wasm_library_coverage.boundary.scenario]
- GIVEN a dependency feature makes a package compile by introducing browser-global or native host acquisition into a reusable default
- WHEN source, metadata, and feature boundaries are checked
- THEN the profile MUST reject or reclassify the path rather than treating successful compilation as reusable portability.

### Requirement: WASM library verification

r[wasm_library_coverage.verification] The workspace MUST provide locked exact-target commands, generated package/requirement freshness, native regression checks, dependency negatives, direct compile receipts, CI selection, and bounded documentation for maintained WASM library profiles.

#### Scenario: Compile evidence remains bounded

r[wasm_library_coverage.verification.scenario]
- GIVEN every library package compiles for `wasm32-unknown-unknown`
- WHEN support status is published
- THEN the evidence MAY claim only the exact recorded compile cells and MUST NOT claim mounting, interaction, host effects, WASI, threads, other browsers, native UI, accessibility delivery, security, release readiness, or downstream support.
