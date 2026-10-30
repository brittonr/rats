# Rats Host Portability Evidence Specification

## Purpose

Defines exact target/package profiles and direct evidence required before Rats makes bounded native or browser portability claims.

## Requirements

### Requirement: Maintained portability scope names exact targets and package profiles

r[host_portability_evidence.scope] The initial maintained matrix MUST name exact Rust target triples for Linux, Windows, macOS, and browser WASM and MUST derive ordered package profiles from the accepted portability inventory, with irrelevant, unsupported, experimental, and evidence-only cells explicitly classified.

#### Scenario: One architecture does not prove an OS family

r[host_portability_evidence.scope.scenario]
- GIVEN `aarch64-apple-darwin` passes every required cell
- WHEN macOS support is summarized
- THEN the exact target/profile MAY be supported but `x86_64-apple-darwin`, every macOS version, and all Apple platforms MUST remain unclaimed without their own policy and evidence.

### Requirement: Portable compile evidence is direct and reproducible

r[host_portability_evidence.compile] Each required compile cell MUST record the exact target, package profile, default/all-feature choice, locked dependency policy, toolchain identity, source revision, command identity, result, and freshness, and MUST reject unresolved dependencies, skipped work, stale package sets, or diagnostics reclassified as success.

#### Scenario: Cross-target compile remains compile-only evidence

r[host_portability_evidence.compile.scenario]
- GIVEN a target is checked from a different host or through a cross toolchain
- WHEN the receipt is admitted
- THEN it MAY satisfy only a compile cell explicitly allowing cross compilation and MUST NOT satisfy native test, terminal runtime, browser runtime, or whole-profile support.

### Requirement: Native tests execute on the matching host scope

r[host_portability_evidence.native_tests] Required Linux, Windows, and macOS test cells MUST execute the selected package tests on runners matching the declared native host/target and MUST include path, newline, case-policy, non-Unicode-or-unrepresentable-name, unsupported-capability, cleanup, and deterministic ordering cases relevant to that host.

#### Scenario: Host-specific impossible fixture is explicit

r[host_portability_evidence.native_tests.scenario]
- GIVEN a filesystem or terminal edge case cannot be represented on one host
- WHEN the native suite runs
- THEN the matrix MUST record an equivalent host-relevant negative case or an explicit unsupported reason and MUST NOT silently skip the requirement or copy another host's receipt.

### Requirement: Native terminal support requires real lifecycle smoke

r[host_portability_evidence.terminal_runtime] A maintained native terminal-shell claim MUST include bounded execution through an actual host terminal, PTY, or ConPTY boundary covering setup, one rendered frame, normalized input or resize, normal cleanup, and injected failure cleanup; pure recorder tests remain required but cannot replace this runtime grade.

#### Scenario: Non-interactive runner cannot fabricate terminal success

r[host_portability_evidence.terminal_runtime.scenario]
- GIVEN a CI runner has no usable terminal/PTY/ConPTY capability
- WHEN terminal smoke is requested
- THEN the cell MUST be blocked or missing with a setup diagnostic and MUST NOT pass by redirecting bytes to a regular file, running only `TestBackend`, or ignoring lifecycle operations.

### Requirement: Browser evidence remains a distinct WASM runtime scope

r[host_portability_evidence.browser_runtime] Browser-profile claims MUST include exact WASM typecheck/link evidence and maintained mounted-browser render/interaction evidence where required, while native host OS cells MUST not be inferred from the operating system that happened to run the browser harness.

#### Scenario: Linux-hosted Chromium does not prove Linux native UI

r[host_portability_evidence.browser_runtime.scenario]
- GIVEN the Ratzilla or Meteorite WASM bundle passes in Chromium on Linux
- WHEN matrix status is computed
- THEN the browser runtime cell MAY pass but Linux native terminal, Linux native DOM, Windows browser, and macOS browser cells MUST remain governed by their own declared scopes.

### Requirement: Portability receipts are typed, bounded, and fresh

r[host_portability_evidence.receipts] Checked receipts MUST contain normalized target/profile/evidence identities, package-set and source hashes, command/result/freshness facts, bounded content-free diagnostics, and required non-claims; raw stdout/stderr, absolute host paths, credentials, environment dumps, terminal bytes, and copied receipts from another target MUST NOT be admitted.

#### Scenario: Changed package inventory invalidates old evidence

r[host_portability_evidence.receipts.scenario]
- GIVEN a package, default feature, target role, command, or required test changes after a passing receipt
- WHEN freshness is validated
- THEN the affected receipt and aggregate support cell MUST become stale and non-passing until matching evidence is regenerated.

### Requirement: Aggregate support fails closed by evidence grade

r[host_portability_evidence.claims] A package-profile/target cell MAY be supported only when every evidence grade required by its role passes; failed, partial, unsupported, blocked, missing, skipped, simulated, cross-compiled-only, experimental, or stale facts MUST remain visible and MUST NOT be collapsed into support.

#### Scenario: Iced evidence cannot satisfy another native path

r[host_portability_evidence.claims.scenario]
- GIVEN the Linux Iced compile, replay, semantic, visual, and native-smoke evidence passes
- WHEN native portability is evaluated per exact target and windowing path
- THEN those receipts MUST remain attached only to the Iced Linux x86_64 cells they were produced on and MUST NOT satisfy Ratcore, Subwayrat terminal, Meteorite native DOM, an Iced Wayland, Windows, or macOS cell, or any global support cell.

### Requirement: Host portability matrix is a maintained workspace gate

r[host_portability_evidence.verification] The workspace MUST provide deterministic profile commands, direct-host CI selection, package-set and receipt freshness checks, malformed receipt/matrix seeds, documentation generation, and a fail-closed aggregate gate that can run ordinary metadata and pure checks without requiring a downstream checkout.

#### Scenario: Matrix closeout remains a bounded claim

r[host_portability_evidence.verification.scenario]
- GIVEN every maintained required cell passes
- WHEN closeout is published
- THEN Rats MAY claim the exact listed target/package/evidence scope but MUST NOT claim all operating systems, architectures, renderers, terminals, browsers, downstream products, distribution readiness, security, accessibility action delivery, or release eligibility.
