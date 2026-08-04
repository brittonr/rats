# Browser Persistence Runtime Specification Delta

## Purpose

Strengthens truthful standalone browser storage with mounted Dioxus/Web Storage evidence while keeping direct, simulated, unsupported, and untested failure classes separate.

## ADDED Requirements

### Requirement: Browser storage runtime capability matrix

r[application_persistence.browser_runtime_matrix] The system MUST classify missing, valid initial read, changed write, reload, clear, malformed data, denied/security failure, quota failure, unavailable storage, and origin mismatch as direct, simulated, unsupported, or untested for the exact browser adapter and MUST include reasons and next actions for non-direct rows.

#### Scenario: Simulated failure remains simulated

r[application_persistence.browser_runtime_matrix.scenario]
- GIVEN codec/unit tests simulate denial or quota failure or the package only compiles for WASM
- WHEN browser runtime support is summarized
- THEN those results MUST NOT be labeled direct mounted evidence and unresolved browser behavior MUST remain partial, unsupported, or untested.

### Requirement: Production-linked storage runtime fixture

r[application_persistence.browser_runtime_fixture] A focused evidence fixture SHALL mount the production `use_local_storage_checked` hook for one bounded frontend-local preference and SHALL NOT hand-author another storage implementation, persist externally authoritative state, or expose unrestricted stored content.

#### Scenario: Malformed storage is preserved on mount

r[application_persistence.browser_runtime_fixture.scenario]
- GIVEN the fixed fixture key contains malformed JSON before the production hook mounts
- WHEN Dioxus initializes and runs its first effects
- THEN in-memory fallback and decode-failed status MUST be observable, the malformed source MUST remain unchanged, and no write may occur until an explicit accepted local change.

### Requirement: Direct mounted browser storage behavior

r[application_persistence.browser_runtime_behavior] Direct runtime support MUST exercise the real selected Web Storage backend through a mounted Dioxus lifecycle for valid preseed, explicit changed-value write, same-origin reload, clear/missing, malformed preservation, and every failure case marked direct.

#### Scenario: Changed value survives same-origin reload

r[application_persistence.browser_runtime_behavior.scenario]
- GIVEN a fresh isolated browser origin and mounted production hook
- WHEN the fixture performs an explicit accepted value change and the page reloads on the same origin
- THEN the browser backend MUST contain the encoded value, the remounted hook MUST read it, and status MUST reflect availability without a second implementation supplying the value.

### Requirement: Bounded browser storage receipts

r[application_persistence.browser_runtime_receipts] Runtime receipts MUST contain exact target, browser, adapter, source/fixture hash, origin class, scenario, bounded value/status class, result, freshness, and non-claims while excluding raw arbitrary storage, exception text, browser profiles, paths, timestamps, credentials, and user content.

#### Scenario: Wrong context invalidates receipt

r[application_persistence.browser_runtime_receipts.scenario]
- GIVEN a receipt is stale, copied, from another origin/key/browser/adapter, missing a required scenario, or follows unexpected mutation, timeout, console/runtime failure, or cleanup failure
- WHEN it is validated
- THEN it MUST be non-passing and MUST NOT update the browser storage capability matrix.

### Requirement: Browser storage runtime boundary

r[application_persistence.browser_runtime_boundary] Web Storage handles, browser exceptions, automation clients, DOM/Dioxus runtime handles, and fixture lifecycle MUST remain in the target adapter/evidence shell and MUST NOT enter Ratcore, durable DTOs, reusable component state, or downstream authority domains.

#### Scenario: Storage success grants no external authority

r[application_persistence.browser_runtime_boundary.scenario]
- GIVEN a frontend-local preference reads and writes successfully
- WHEN application/downstream state is restored or mutated
- THEN the result MUST NOT create, repair, authorize, or recover an externally authoritative object and restart MUST still obtain fresh canonical downstream snapshots.

### Requirement: Browser storage runtime verification

r[application_persistence.browser_runtime_verification] Validation MUST include native hook tests, exact WASM compile/build, repeated isolated mounted scenarios, malformed/no-overwrite checks, direct-versus-simulated capability validation, artifact privacy/freshness, dependency/authority boundaries, and missing-infrastructure negatives.

#### Scenario: Browser storage claim remains narrow

r[application_persistence.browser_runtime_verification.scenario]
- GIVEN all direct scenarios pass in one exact browser
- WHEN closeout is published
- THEN support MUST remain limited to the selected Web Storage adapter, origin/lifecycle, DTO, and scenarios and MUST NOT imply Amethystate browser support, database durability, secrets, sync, every quota/private-mode policy, all engines, downstream recovery, or release readiness.
