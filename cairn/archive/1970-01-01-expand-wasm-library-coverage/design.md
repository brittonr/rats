## Context

The current matrix requires WASM compile evidence for Ratcore, `rat-ratzilla`, and the narrow `meteorite-web` profile. It does not require the 27-package reusable Subwayrat profile on WASM. The observed blocker is `rat-layers` enabling `uuid/v4`; `met-docking` already enables `uuid/js`, which compiles but acquires identity through a browser-specific mechanism from a package classified as host-independent values.

## Decisions

### 1. Compile profiles and runtime profiles remain separate

The change adds compile-only library coverage without pretending that each crate owns a browser application. The reusable Subwayrat profile receives an exact WASM compile requirement. Meteorite receives a generated component-library profile containing conforming reusable packages and the umbrella crate, while `met-showcase` and focused browser harnesses remain application/evidence profiles.

Package membership comes from the checked portability inventory, not a handwritten command that can omit a newly added crate. Default features, requested web features, target, lock policy, source hash, command identity, and package-set hash are receipt inputs.

### 2. Identity generation belongs to an owner edge

`rat-layers` should expose constructors such as a checked stack constructor with an explicit default `LayerId`, layer creation with an explicit `LayerId`, and parsing/conversion for already supplied UUID values. It should not retain a callback, RNG, Web Crypto handle, or generator service. Tests may use deterministic fixed IDs.

Meteorite docking generation receives the same audit. Any operation that creates a canonical node takes a supplied typed ID or an application-prepared creation intent. A Dioxus/browser shell may use Web Crypto and a native shell may use a native RNG, but the reusable model sees only the resulting typed value plus current model generation. Equal UUID bytes do not merge Rats, renderer, or downstream identity domains.

A deprecated ambient constructor may remain only behind an explicitly non-default adapter feature with truthful target scope and a removal plan; it cannot participate in the maintained reusable profile.

### 3. Fail closed on package and feature drift

The profile generator must reject missing, duplicate, reordered, role-incompatible, native-scoped, or stale package rows. The WASM command must fail on Crossterm/native terminal dependencies, unresolved randomness backends, target-only compile diagnostics, and stale extern paths. Excluding a blocker requires an explicit non-passing inventory row and dependent Cairn, not command-line omission.

### 4. Keep exact scope language

A passing cell proves locked compilation for `wasm32-unknown-unknown` and the recorded feature graph. It does not prove browser mounting, JavaScript glue, browser APIs, runtime interaction, WASI, atomics/threads, networking, storage, clipboard, files, accessibility, or downstream support.

## Validation Strategy

- Reproduce the baseline all-package failure and identify the exact `uuid` feature path.
- Compile every generated reusable Subwayrat package after the identity migration.
- Compile every generated Meteorite component package with the accepted web feature selection.
- Inspect direct and transitive feature graphs for Crossterm, native terminal backends, unclassified browser globals, and ambient identity generation.
- Test supplied-ID success, duplicate/stale ID rejection, deterministic serialization, and no mutation on invalid creation.
- Regenerate and validate portability profiles, requirements, package hashes, docs, CI selection, and fresh receipts.
- Run native package tests to prove the source-breaking migration did not replace native behavior with a WASM-only path.
