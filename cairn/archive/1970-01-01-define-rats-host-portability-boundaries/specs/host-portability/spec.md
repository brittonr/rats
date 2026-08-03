# Rats Host Portability Boundary Specification

## Purpose

Defines host-portability vocabulary, package/effect ownership, capability boundaries, and evidence rules without claiming support for untested hosts or creating a universal runtime abstraction.

## ADDED Requirements

### Requirement: Host portability taxonomy is nominal and scoped

r[host_portability.taxonomy] The system MUST distinguish renderer family, renderer target, host family, exact Rust target triple, backend adapter, capability, and evidence grade, and equal labels in different domains MUST NOT make those identities interchangeable.

#### Scenario: Browser success is not native OS support

r[host_portability.taxonomy.scenario]
- GIVEN a component compiles and runs under `wasm32-unknown-unknown` in a browser
- WHEN portability status is projected
- THEN the browser target MAY receive its own evidence but Windows, macOS, Linux native, terminal, and graphical targets MUST remain unchanged unless their exact scopes have direct evidence.

### Requirement: Package and source roles are completely inventoried

r[host_portability.inventory] Every workspace package and relevant production, optional-feature, example, test, build-script, and evidence-harness slice MUST be classified as pure core, reusable library, backend adapter, application shell, or evidence harness with one owner, target scope, default-feature disposition, and migration status.

#### Scenario: Mixed package behavior remains visible

r[host_portability.inventory.scenario]
- GIVEN a package contains reusable in-memory logic and an ambient host convenience function
- WHEN the inventory is validated
- THEN both slices MUST be recorded, the package MUST NOT be summarized as fully portable, and the host edge MUST name an adapter owner or a blocking migration.

### Requirement: Ambient host coordinates are explicitly classified

r[host_portability.effects] Filesystem, environment, process, network, clipboard, terminal device, browser API, ambient clock, thread/executor, backend event, and OS-specific path access MUST be inventoried with canonical owner, effect direction, default-feature status, target scope, diagnostic policy, and dependent migration.

#### Scenario: Unclassified host access fails closed

r[host_portability.effects.scenario]
- GIVEN a reusable-default source acquires a new host resource or adds an unlisted target-specific branch
- WHEN the boundary rail runs
- THEN validation MUST fail rather than infer portability from successful compilation or silently add an exception.

### Requirement: Portability roles constrain dependencies and effects

r[host_portability.roles] Pure-core and reusable-library defaults MUST NOT acquire ambient host resources or depend on application-shell/backend runtime features; backend adapters and shells MAY own named effects only within their declared target and capability scope.

#### Scenario: Portable values remain distinct from ambient effects

r[host_portability.roles.scenario]
- GIVEN shared logic uses allocation, `std::time::Duration`, or caller-supplied plain data
- WHEN source is classified
- THEN those values MUST NOT be treated as ambient effects, while clock reads, filesystem access, environment discovery, process launch, terminal acquisition, and browser-global access MUST remain effect coordinates.

### Requirement: Host boundaries use narrow capabilities and typed outcomes

r[host_portability.capabilities] Reusable transitions MUST consume supplied snapshots or capability facts and emit feature-specific typed requests, intents, diagnostics, or outcomes; they MUST NOT store host callbacks, handles, executors, backend events, or a universal platform service object in authoritative state.

#### Scenario: Unsupported capability is observable without fallback execution

r[host_portability.capabilities.scenario]
- GIVEN a component requests a host operation that the current shell does not provide
- WHEN the shell evaluates current capabilities
- THEN it MUST return an explicit unsupported or rejected outcome and MUST NOT infer another mechanism from an OS label, environment variable, or backing-value coincidence.

### Requirement: Support claims require matching evidence grades

r[host_portability.claims] Portability status MUST distinguish at least compile, native host test, native runtime smoke, and browser runtime evidence, and missing, failed, blocked, skipped, cross-compiled, simulated, or stale evidence MUST NOT satisfy a stronger grade.

#### Scenario: Cross-compilation cannot satisfy runtime support

r[host_portability.claims.scenario]
- GIVEN a Linux runner successfully cross-compiles a Windows target
- WHEN Windows support is evaluated
- THEN the compile cell MAY pass but native Windows test and runtime cells MUST remain non-passing until evidence is produced on the declared Windows host scope.

### Requirement: Host portability policy is executable and documented

r[host_portability.verification] The checked policy, package/effect inventories, malformed seeds, documentation, and workspace profile MUST be deterministic, generated-artifact-checked, and runnable without launching a renderer, consulting a downstream checkout, or detecting host capabilities at policy-evaluation time.

#### Scenario: Boundary closeout does not overclaim support

r[host_portability.verification.scenario]
- GIVEN the taxonomy and inventory validation pass while migration blockers remain
- WHEN closeout evidence is published
- THEN it MAY claim complete classification and policy enforcement but MUST NOT claim whole-workspace, whole-OS, runtime, graphical, mobile, embedded, or downstream application support.
