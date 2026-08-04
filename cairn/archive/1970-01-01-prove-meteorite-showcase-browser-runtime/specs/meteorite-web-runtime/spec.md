# Meteorite Web Runtime Specification Delta

## Purpose

Defines exact mounted-browser build and interaction evidence for the production `met-showcase` application, separate from component-library compile and focused accessibility evidence.

## ADDED Requirements

### Requirement: Dedicated Meteorite showcase web profile

r[meteorite_web_runtime.profile] The system MUST define a `meteorite-showcase-web` profile naming exact WASM target, application package, feature graph, build command, browser identity, runner host, runtime scenarios, source/package/command hashes, freshness, and fixed non-claims.

#### Scenario: Narrow evidence cannot satisfy the application profile

r[meteorite_web_runtime.profile.scenario]
- GIVEN Meteorite component libraries compile and a focused accessibility fixture mounts
- WHEN showcase support is aggregated
- THEN those facts MUST remain separate and `met-showcase` MUST stay partial or missing until its own bundle and required runtime scenarios pass.

### Requirement: Bounded browser harness

r[meteorite_web_runtime.harness] The repository SHALL provide a finite harness that validates and serves only the generated showcase bundle over loopback, launches an exact browser with isolated state, waits for explicit readiness, records bounded facts, rejects unexpected console/runtime errors, and cleans up all owned resources.

#### Scenario: Browser infrastructure failure is non-passing

r[meteorite_web_runtime.harness.scenario]
- GIVEN the build tool, browser, asset, readiness marker, interaction result, or cleanup capability is missing, stale, malformed, or timed out
- WHEN the web profile runs
- THEN it MUST return a typed non-passing result, publish no success receipt, and MUST NOT substitute package tests, DOM text alone, screenshots, or stale artifacts.

### Requirement: Mounted production showcase

r[meteorite_web_runtime.mounted_showcase] The runtime profile MUST build and mount the actual `met-showcase` production component tree and MAY expose only finite observation markers that do not bypass component reducers, disabled state, contextual routing, or application authorization.

#### Scenario: Production showcase reaches readiness

r[meteorite_web_runtime.mounted_showcase.scenario]
- GIVEN a current generated Dioxus web bundle and supported browser
- WHEN the page mounts
- THEN the harness MUST observe current showcase identity and representative production-rendered component facts before any interaction evidence is accepted.

### Requirement: Representative browser interactions

r[meteorite_web_runtime.interactions] The mounted profile SHALL exercise representative theme, overlay lifecycle, keyboard, pointer, selection or tab, and rejected disabled/invalid interactions and SHALL observe accepted post-transition state rather than only event dispatch.

#### Scenario: Rejected interaction preserves state

r[meteorite_web_runtime.interactions.scenario]
- GIVEN a disabled, malformed, stale, unsupported, or invalid interaction target
- WHEN the browser scenario dispatches input
- THEN accepted application/component state MUST remain unchanged, a deterministic diagnostic or rejected fact MUST remain observable where supported, and no effect may be inferred from event delivery alone.

### Requirement: Exact bounded runtime receipts

r[meteorite_web_runtime.receipts] Showcase receipts MUST separate compile, bundle, mount, interaction, console/runtime, and cleanup grades and contain exact source, package-set, command, browser, adapter, runner, result, freshness, and bounded content-free diagnostic facts.

#### Scenario: Receipt kinds cannot be relabeled

r[meteorite_web_runtime.receipts.scenario]
- GIVEN a package check, semantic receipt, accessibility tree, screenshot, stale bundle, another browser, or incomplete interaction run passes
- WHEN the showcase matrix is evaluated
- THEN that evidence MUST NOT satisfy the missing mounted application grade.

### Requirement: Browser portal follows runtime evidence

r[meteorite_web_runtime.portal] The Meteorite browser showcase catalog and portal MAY mark application evidence complete only when every required current profile grade passes and evidence links name the maintained commands and limitations.

#### Scenario: Portal keeps gaps visible

r[meteorite_web_runtime.portal.scenario]
- GIVEN one required build, mount, interaction, console, cleanup, or freshness grade is non-passing
- WHEN portal Markdown and renderer evidence are generated
- THEN the entry MUST remain partial or non-passing with a next action and MUST NOT hide the gap behind the general Meteorite browser cell.

### Requirement: Meteorite showcase runtime verification

r[meteorite_web_runtime.verification] The workspace MUST run focused source/package checks, bundle validation, repeated mounted scenarios, negative infrastructure cases, receipt/profile freshness, portal generation, existing evidence-separation checks, and Cairn validation before publishing the profile.

#### Scenario: Exact browser support does not widen automatically

r[meteorite_web_runtime.verification.scenario]
- GIVEN all required scenarios pass in the named browser on the recorded runner
- WHEN closeout is documented
- THEN support MUST remain limited to that application, target, browser, scenario set, and evidence grade and MUST NOT imply all components, engines, operating systems, viewports, accessibility delivery, visual parity, security, release readiness, or downstream support.
