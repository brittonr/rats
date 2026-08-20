# Reusable WASM library coverage

This profile proves compile-only portability for generated reusable package sets on exact target `wasm32-unknown-unknown`. It does not prove browser mounting, JavaScript glue, interaction, host effects, WASI, threads, accessibility, release readiness, or downstream support.

Accepted requirements are in `.cairn/specs/wasm-library-coverage/spec.md`. The generated source of truth is [`generated/wasm-library-coverage/profiles.tsv`](generated/wasm-library-coverage/profiles.tsv), derived from the host-portability package inventory rather than a handwritten allowlist.

## Generated inventories

r[wasm_library_coverage.inventory]

| Profile | Members | Feature policy | Exact target | Claim |
| --- | ---: | --- | --- | --- |
| `reusable-subwayrat` | 27 | each package's checked default-feature row (`serde` only where recorded) | `wasm32-unknown-unknown` | direct locked compile only |
| `meteorite-components-wasm` | 13 | checked defaults plus explicit `meteorite/web`, `met-overlay/web`, and `met-widgets/web` | `wasm32-unknown-unknown` | direct locked compile only |

`rat-inline`, `rat-showcase`, `met-showcase`, browser harnesses, experimental Iced, and evidence-only packages are not library-profile members. Profile validation rejects omitted, duplicate, reordered, role-incompatible, native-scoped, feature-changed, and stale rows. A changed inventory invalidates the package-set hash and matching receipt.

r[wasm_library_coverage.inventory.scenario]

The Ratcore malformed-profile suite removes, duplicates, reorders, and native-reclassifies members and requires `PackageSetMismatch`. `tools/check-wasm-library-coverage.sh` independently derives the checked subset and requires exactly 27 Subwayrat and 13 Meteorite rows in strict package order.

## Caller-owned identity generation

r[wasm_library_coverage.identity_generation]

`rat-layers` no longer enables UUID v4 or offers ambient `new`/`Default` identity creation. `LayerId::from_uuid` validates supplied non-nil bytes. `LayerStack::new` receives the default ID and generation, while `LayerCreation` receives the next ID and observed generation. Duplicate, nil, stale, and generation-overflow requests reject without changing layer state.

Meteorite docking no longer depends on `uuid` or Web Crypto. Dynamic splits and containers receive `SplitNodeCreation` or `ContainerNodeCreation`; structural requests carry the current `LayoutGeneration` and all new node IDs. Duplicate/colliding or stale requests reject before tree mutation. Static preset builders name their deterministic nodes explicitly. Neither model retains an RNG, Web Crypto handle, generator callback, browser global, or downstream identity.

r[wasm_library_coverage.identity_generation.scenario]

Native tests cover fixed supplied IDs, duplicate/nil IDs, stale generations, atomic rejection, generation overflow, UUID serialization compatibility, docking split identity separation, and persisted layout compatibility. Equal UUID/string bytes remain values in their declared Rats domain and do not attach application or downstream authority.

## Exact compile profiles

r[wasm_library_coverage.subwayrat_profile]

The Subwayrat profile command is generated from all conforming package rows:

```bash
tools/run-host-portability-profile.sh reusable-subwayrat wasm32-unknown-unknown compile <receipt.tsv>
```

All 27 members compile with the locked dependency graph. The former 26-of-27 baseline blocker was `rat-layers`' default `uuid/v4`; removing ambient identity acquisition closes that exact compile cell. Successful compilation remains independent of Ratzilla mounting and terminal lifecycle.

r[wasm_library_coverage.subwayrat_profile.scenario]

The gate refuses command-line omission, scans reusable identity code/manifests for UUID v4, Crossterm, browser globals, native host acquisition, and retained generators, and runs the generated package command as one failing aggregate.

r[wasm_library_coverage.meteorite_profile]

The distinct `meteorite-components-wasm` profile includes 12 reusable `met-*` packages plus the `meteorite` umbrella package. It excludes `met-hooks` as a target-gated adapter and excludes the `met-showcase` application. Explicit web feature selection is part of its repository command; this compile receipt cannot satisfy the separate `meteorite-web` mounted runtime or `meteorite-showcase-web` application profiles.

r[wasm_library_coverage.meteorite_profile.scenario]

Every generated member passes the exact-target check. The profile's source/dependency rail prevents an application shell or evidence fixture from entering through successful transitive compilation or profile relabeling.

## Boundary and verification

r[wasm_library_coverage.boundary]

Ratcore and the reusable identity slices retain only typed IDs, generations, finite values, validation, reducers, projections, and content-free errors. Browser globals, Dioxus/Ratzilla runtime handles, Crossterm, filesystem/process access, and identity acquisition terminate at application or backend adapter edges.

r[wasm_library_coverage.boundary.scenario]

A browser-capable dependency is not sufficient evidence: UUID v4/Web Crypto in reusable defaults, native terminal dependencies, or a role-incompatible profile row fails even if Cargo can compile it.

r[wasm_library_coverage.verification]

Repository command:

```bash
./tools/check-workspace.sh wasm-library-coverage
```

It checks generated profile/requirement freshness, malformed inventory behavior, identity source/dependency boundaries, `rat-layers` and `met-docking` native tests, Ratcore profile tests, and both exact WASM package sweeps. The workflow runs `reusable-subwayrat` and `meteorite-components-wasm` compile grades alongside existing browser cells.

Closeout evidence: 27/27 generated reusable Subwayrat packages and 13/13 generated Meteorite component packages compiled directly for `wasm32-unknown-unknown`; `rat-layers` passed 14 native tests; `met-docking` passed its unit and integration suites; Ratcore's eight matrix tests passed. No mounted runtime or host-effect claim is inferred.

r[wasm_library_coverage.verification.scenario]

Passing status is bounded to the exact target, package rows, features, lock graph, command identity, and compile grade. Browser mounting, host effects, WASI, threads, other targets, native UI, accessibility delivery, security, release, and downstream support remain separate evidence.
