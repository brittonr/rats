## Phase 1: Matrix scope and baseline

- [x] [serial] r[host_portability_evidence.scope] Define nominal exact-target, host-family, package-profile, evidence-grade, and support-status values for Linux GNU x86_64, Windows MSVC x86_64, macOS aarch64, and browser WASM32.
- [x] [serial] r[host_portability_evidence.scope] Generate ordered pure-core, reusable-Subwayrat, native-terminal, Ratzilla-web, Meteorite-web, experimental, and evidence-only package profiles from the accepted portability inventory.
- [x] [parallel] r[host_portability_evidence.scope.scenario] Test irrelevant/unsupported cells, one-architecture scope, browser/native separation, profile membership freshness, and no automatic Iced or all-workspace expansion.
- [x] [serial] r[host_portability_evidence.compile] Run and record a fail-closed baseline for every required compile cell, including current toolchain, dependency, feature, linker, and target blockers without converting unavailable work to success.

## Phase 2: Reproducible commands and direct-host compile/tests

- [x] [serial] r[host_portability_evidence.compile] Add repository-owned locked profile commands usable on matching Linux, Windows, macOS, and WASM toolchains without requiring Linux-only Nix behavior for native Windows/macOS selection.
- [x] [parallel] r[host_portability_evidence.compile.scenario] Test wrong target, cross-target-only, unresolved/private dependency, missing target/linker, changed defaults, skipped command, warning/error, and stale source/package-set outcomes.
- [x] [serial] r[host_portability_evidence.native_tests] Add direct matching-host CI jobs for Linux, Windows, and macOS compile/test profiles with exact package/feature selection and bounded normalized results.
- [x] [parallel] r[host_portability_evidence.native_tests.scenario] Add host-relevant path separator, insertion, line ending, case policy, permission, non-Unicode/unrepresentable-name, unsupported capability, deterministic order, and cleanup tests without cross-host receipt substitution.

## Phase 3: Native terminal and browser runtime evidence

- [x] [serial] r[host_portability_evidence.terminal_runtime] Implement a finite host-owned PTY/ConPTY terminal lifecycle harness covering setup, one frame, stable input or resize, normal restoration, injected runtime/setup failure, timeout, and cleanup.
- [x] [parallel] r[host_portability_evidence.terminal_runtime.scenario] Keep unavailable matching-host Windows/macOS lifecycle execution deferred to the direct-host workflow, retain those cells as missing, and prove missing terminal capability, regular-file redirection, TestBackend-only execution, timeout, leaked child, or cleanup failure is non-passing.
- [x] [serial] r[host_portability_evidence.browser_runtime] Run exact WASM typecheck/link plus maintained Ratzilla and Meteorite mounted-browser render/interaction profiles with the harness host recorded separately from browser target identity.
- [x] [parallel] r[host_portability_evidence.browser_runtime.scenario] Test missing bundler/browser, link failure, console/runtime failure, stale bundle, wrong host inference, and native-OS claim promotion remain explicit non-passing outcomes.

## Phase 4: Receipts, aggregation, and maintained gate

- [x] [serial] r[host_portability_evidence.receipts] Define and generate bounded normalized receipts containing exact target/profile/grade/status, source and package-set hashes, command/toolchain identity, freshness, and content-free diagnostics.
- [x] [parallel] r[host_portability_evidence.receipts.scenario] Reject wrong-target, copied/relabelled, stale, changed-profile, missing-field, duplicate, oversized/raw-log, absolute-path, environment/credential, and terminal-byte receipt seeds.
- [x] [serial] r[host_portability_evidence.claims] Implement fail-closed matrix aggregation requiring every role-specific evidence grade and preserving supported, partial, unsupported, blocked, missing, failed, stale, cross-only, and experimental statuses.
- [x] [parallel] r[host_portability_evidence.claims.scenario] Prove Iced experimental, browser, semantic, screenshot, cross-compile, simulated, TestBackend, and one-architecture evidence cannot satisfy unrelated maintained native cells.
- [x] [serial] r[host_portability_evidence.verification] Integrate direct-host workflow selection, profile commands, receipt/package-set freshness, malformed seeds, docs generation, and aggregate portability into `tools/check-workspace.sh` without downstream checkout requirements.
- [x] [parallel] r[host_portability_evidence.verification.scenario] Test missing CI capability, stale generated matrix, changed command, unavailable host, infrastructure failure, and broad all-OS claim all fail closed with bounded diagnostics.
- [x] [serial] r[host_portability_evidence.verification] Publish `docs/host-portability.md` matrix/evidence, exact target claims and non-claims, runner/toolchain prerequisites, remaining gaps, and links to renderer/application/downstream authority policies.
- [x] [serial] r[host_portability_evidence.verification] Run every locally available maintained host/browser profile, focused formatting/lints, metadata, portability/renderer/authority rails, workspace quality reporting, proposal/design/tasks gates, and strict Cairn validation; preserve unavailable Windows/macOS cells as non-passing, sync the evidence policy without a portability claim, and archive the implementation.
