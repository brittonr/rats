## Why

Rats already separates pure Ratcore behavior from Ratatui, Ratzilla, Dioxus, and Iced renderers, but it does not define what an "OS-agnostic" claim means or which packages are expected to satisfy it. Compile portability, native host tests, browser execution, terminal runtime behavior, and renderer parity are currently different evidence classes. Treating them as one claim would let a Linux compile or a WASM bundle imply unsupported Windows or macOS behavior.

Several reusable Subwayrat surfaces also contain ambient host behavior: `rat-selection` inspects Wayland and launches `wl-copy`, `rat-image` reads terminal environment and opens `/dev/tty`, path completion and diffing read the filesystem, command history persists through default-enabled filesystem code, and reusable key paths expose Crossterm types. These coordinates need one reviewed classification before dependent changes move them, otherwise ad hoc `cfg` branches can replace one form of coupling with another.

## What Changes

- Define precise vocabulary for pure host-independent logic, reusable renderer libraries, backend adapters, application shells, exact Rust target triples, host families, browser targets, capabilities, and compile/test/runtime evidence.
- Inventory every workspace package and relevant source slice by owner and portability role, including production, optional feature, example, test, build-script, and evidence-harness surfaces.
- Inventory filesystem, environment, process, network, clipboard, terminal device, browser API, ambient clock, thread/executor, and backend-event access, recording current blockers and the dependent Cairn that owns each migration.
- Add a pure, executable policy and validation rail that rejects unclassified host effects, backend dependencies in reusable defaults, hidden target-specific fallbacks, duplicate ownership, and unsupported portability claims.
- Require narrow capability facts and typed requests/outcomes at host boundaries rather than one universal platform trait or direct OS-name branching in shared reducers.
- Define evidence grades and fail-closed support status so exact target compile, native tests, native runtime smoke, and browser runtime evidence cannot substitute for one another.
- Publish the package/effect inventory and host-portability policy without claiming that the current workspace already supports every native OS.

## Out of Scope

- Removing the inventoried effects; `isolate-reusable-host-effects` owns that migration.
- Migrating Crossterm-facing widget APIs; `make-reusable-input-backend-neutral` owns that migration.
- Producing Windows, macOS, Linux, or browser support receipts; `prove-rats-host-portability-matrix` owns that evidence.
- Making every renderer or application shell build for every target, promoting Iced, adding mobile targets, or defining a runtime plugin ABI.
- `no_std`, embedded support, allocator removal, or claiming portability across every architecture supported by Rust.
- Moving downstream filesystem, persistence, clipboard, process, authorization, or protocol authority into Rats.

## Impact

- **Files**: Ratcore portability policy values/validators, checked package and effect inventories under `docs/generated/host-portability/`, `docs/host-portability.md`, a focused boundary checker, workspace validation profiles, and related policy documentation.
- **Dependencies**: no operating-system API, renderer framework, backend, executor, filesystem loader, or runtime availability detector enters Ratcore.
- **Compatibility**: this change classifies existing surfaces and records blockers; it does not remove public APIs or reinterpret current renderer-target support.
- **Coordination**: the effect and input migrations depend on this classification; the final evidence matrix depends on both migrations.
- **Testing**: pure policy validation, malformed inventory seeds, dependency/source boundary checks, generated artifact freshness, package metadata, Ratcore tests, and Cairn gates.
