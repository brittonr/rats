# Rats host-portability boundary

Ratcore exposes the pure policy as `ratcore::host_portability`. This document defines classification and evidence vocabulary. It does **not** claim whole-workspace, whole-OS, all-architecture, graphical-runtime, mobile, embedded, release, or downstream application support. Classification and exact evidence are separate; missing direct-host cells remain intentionally non-passing.

Accepted requirements are in `.cairn/specs/host-portability/spec.md`; completed proposal/design/tasks are archived at `.cairn/archive/1970-01-01-define-rats-host-portability-boundaries/`.

Generated source-of-truth views:

- [`generated/host-portability/packages.tsv`](generated/host-portability/packages.tsv) and [`packages.md`](generated/host-portability/packages.md)
- [`generated/host-portability/effects.tsv`](generated/host-portability/effects.tsv) and [`effects.md`](generated/host-portability/effects.md)
- [`generated/host-portability-matrix/profiles.tsv`](generated/host-portability-matrix/profiles.tsv), [`requirements.tsv`](generated/host-portability-matrix/requirements.tsv), [`receipts.tsv`](generated/host-portability-matrix/receipts.tsv), and [`matrix.md`](generated/host-portability-matrix/matrix.md)

## Nominal taxonomy and scope

r[host_portability.taxonomy]

The policy keeps these domains distinct:

| Domain | Examples | Meaning |
| --- | --- | --- |
| renderer family / target | `subwayrat`; `subwayrat-terminal` | Existing nominal identities from `renderer_target_policy`; rendering identity is not host identity. |
| host family | `host-independent`, `native-os`, `browser` | Broad classification only, never enough for support. A browser is not an OS receipt. |
| exact Rust target | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `wasm32-unknown-unknown` | Exact compile/execution coordinate; architecture is part of identity. |
| target scope | `scope.native-unclaimed`, `scope.browser-wasm-implementation` | Inventory implementation scope. `classification-only` and implementation rows are not evidence. |
| capability | `rat-selection.clipboard-write`, `met-hooks.browser-storage` | Feature-specific fact/request/outcome domain, not a platform object. |
| evidence grade | compile, native-host test, native runtime smoke, browser runtime | Exact claim requirement; methods and result/freshness remain separate. |

Equal backing text does not convert `HostFamilyId`, `RustTargetId`, `HostCapabilityId`, `RendererFamilyId`, or `RendererTargetId`. An `aarch64-apple-darwin` receipt does not widen to x86 macOS, and browser WASM does not imply Windows, macOS, Linux, terminal, or graphical behavior.

r[host_portability.taxonomy.scenario]

Unit tests construct equal-label identities in all nominal domains, distinguish browser from native families, and distinguish x86_64 Linux from aarch64 macOS. A direct browser-runtime receipt leaves a Windows-native runtime requirement `Missing`.

## Exact maintained evidence matrix

The matrix defines 40 required evidence grades across 19 maintained profile/target cells:

| Profile | Generated membership | Required target/grades |
| --- | --- | --- |
| `pure-core` | `ratcore` | compile + matching native tests on each exact native target; WASM compile |
| `reusable-subwayrat` | conforming production Subwayrat packages classified `reusable-library` | compile + matching native tests on each exact native target; exact browser-WASM compile |
| `meteorite-components-wasm` | all conforming reusable Meteorite component packages plus the umbrella | exact browser-WASM compile with explicit web/default features |
| `native-terminal` | native-scoped Subwayrat adapter/shell packages (`rat-inline`, `rat-showcase`) | compile + matching native tests + actual PTY/ConPTY lifecycle smoke on each native target |
| `native-iced` | the Iced packages `iced-widgets` and `iced-showcase`, owned by `iced-maintainers` | compile + matching native tests + the bounded native window smoke on each native target; on Linux the smoke takes the X11 path under Xvfb |
| `native-iced-wayland` | the same two Iced packages | the bounded Wayland window smoke against a compositor, Linux only; a separate cell from X11 whose compile and test evidence is the same build as `native-iced` and is not repeated |
| `ratzilla-web` | exact browser-scoped Ratzilla package | WASM compile/link + mounted Chromium render/Enter/Escape/pointer smoke |
| `meteorite-web` | maintained mounted Meteorite core/widget slice (`met-core`, `met-widgets`) | WASM compile + mounted Dioxus/Chromium render and local interaction smoke |
| `meteorite-showcase-web` | production `met-showcase` application shell | exact WASM compile + real Dioxus bundle + mounted exact-Chromium accepted-state interactions |
| `evidence-only` | inventory-derived excluded packages | visible as irrelevant and never accepted for maintained cells |

Checked normalized receipts currently support 5 of 19 exact cells, all on `x86_64-unknown-linux-gnu`: `pure-core`, `reusable-subwayrat`, `native-terminal`, `native-iced`, and `native-iced-wayland`. Their eleven grades were refreshed together by direct runs of `tools/run-host-portability-profile.sh` at one source hash. The Wayland receipt was produced against the desktop session's niri compositor, not a headless one.

The 2026-11-01 Iced 0.15-dev fork upgrade changed `iced-widgets`/`iced-showcase` source and the workspace dependency graph. The checked `native-iced` and `native-iced-wayland` receipts predate that upgrade; their cells must be treated as stale until `tools/run-host-portability-profile.sh` and the normalized matrix regeneration are rerun at the new source hash. The direct Iced library tests and both native smokes passed with the fork, but those runs do not satisfy the source-bound matrix cells.

Six `wasm32-unknown-unknown` cells (`pure-core`, `reusable-subwayrat`, `meteorite-components-wasm`, `ratzilla-web`, `meteorite-web`, and `meteorite-showcase-web`) are `stale`. Their receipts were taken against an older source hash, and refreshing them needs the WASM target, which the machine that refreshed the Linux cells does not have installed, and for the last three a mounted exact-Chromium runner. Eight cells are `missing`: the six Windows/macOS cells of `pure-core`, `reusable-subwayrat`, and `native-terminal`, and `native-iced` on Windows and macOS. No Linux compile, browser receipt, test backend, semantic receipt, screenshot, or Iced replay or visual evidence substitutes for matching Windows/macOS execution. The `native-iced` Windows and macOS grades and the headless-compositor Wayland step are wired in `.github/workflows/host-portability.yml` but have never run.

Refreshing surfaced two defects that predate the Iced promotion. `rat-starter` joined `native-terminal` and `rat-glyph` joined `reusable-subwayrat` after their receipts were taken, so those Linux cells were already stale although the previous snapshot still showed them as supported. And the `native-terminal` runtime grade could not run at all until the runner selected `--bin rats-host-portability-terminal-smoke`, because the tool crate had gained a second binary.

The separate `browser-delivery` profile records exact Chromium and Firefox release-bundle cells, paths, headers, budgets, and scenarios in `docs/browser-delivery-evidence.md`. It does not promote or replace a host-portability profile/cell, and neither browser engine can satisfy the other's receipt.

Native terminal runtime uses the standalone locked `portable-pty 0.9.0` evidence harness. It opens an actual PTY on Unix and ConPTY on Windows, resizes it, sends one input, observes one finite frame, verifies normal and injected-runtime cleanup, rejects setup failure and regular-file redirection, bounds output, kills/reaps a timeout fixture, and never enters root workspace metadata or reusable state. This harness is MIT-licensed and evidence-only.

Receipts bind schema, profile, exact target, runner target, grade, direct/cross method, state, source revision/hash, profile hash, command identity/hash, toolchain, freshness, bounded diagnostic code, fixed non-claims, and a nominal BLAKE3 binding hash. Raw logs, terminal bytes, absolute paths, environment dumps, credentials, copied/relabelled targets, stale sources, changed profiles/commands, duplicates, and oversized diagnostics are rejected. The bounded source-content hash is authoritative for freshness; the full Git object ID remains validated provenance and may precede a receipt-only integration commit, avoiding an impossible commit-hash self-reference without allowing changed source content to pass.

Repository-owned commands:

```bash
./tools/check-workspace.sh host-portability-matrix-policy  # passing policy/freshness rail
./tools/check-workspace.sh host-portability-matrix         # fail-closed aggregate; currently non-passing
```

Matching direct-host execution uses `tools/run-host-portability-profile.sh`; `.github/workflows/host-portability.yml` selects Linux, Windows, Apple Silicon macOS, and Linux-hosted WASM/browser jobs without putting CI authority into Ratcore. Missing toolchains, linkers, browsers, PTY/ConPTY capability, private dependency resolution, or workflow artifacts are blocked/failed—not successful skips.

The evidence policy is accepted in `.cairn/specs/host-portability-evidence/spec.md`. Its implementation is archived without promoting the current matrix: fresh direct `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` compile/test/terminal receipts are still required before those maintained cells or any broader portability claim can pass.

## Package and source ownership inventory

r[host_portability.inventory]

Every one of the 56 Cargo workspace packages has exactly one `package.*.production` row with current manifest path, owner, role, target scope, sorted default features, and disposition. Finer rows are required when a package's role, target, defaults, or evidence status changes. Relevant optional features, examples, tests, build scripts, and evidence tools are also represented by source-slice or effect rows.

The five roles are:

1. **pure core** — Ratcore's plain logic;
2. **reusable library** — renderer/core values with no authority to acquire ambient resources;
3. **backend adapter** — one named backend/capability edge;
4. **application shell** — process/runtime lifecycle and final effect owner;
5. **evidence harness** — test, example, build, capture, or private receipt tooling.

`Conforming` means role classification passes, not that an OS is supported. `EvidenceOnly` cannot satisfy maintained support. `MigrationBlocker` is classified debt, remains non-portable, and must name an active dependent Cairn.

r[host_portability.inventory.scenario]

Mixed-package rows are not flattened:

- `rat-image` preparation/protocol detection is now caller-supplied reusable logic with no ambient acquisition; its supplied-writer function remains explicit plain-data-to-writer execution;
- `rat-inline` is explicitly a native backend adapter rather than a reusable-default package;
- `rat-nodegraph` production remains reusable and its Crossterm dependency/event loop is example-only;
- `met-hooks` browser storage is an exact WASM adapter with an explicit native `Unsupported` outcome;
- `rat-ratzilla`, `rat-showcase`, `met-showcase`, browser accessibility, and Iced shell/evidence slices retain distinct roles.

The package checker compares generated base rows against live Cargo metadata, including package path and default feature names. Added, removed, renamed, or feature-changed packages fail closed.

## Ambient effects and reusable boundaries

r[host_portability.effects]

Ambient acquisition includes filesystem, process environment/arguments, process launch/exit, network, clipboard, terminal device/stream/lifecycle, browser globals, clock reads, thread/executor acquisition, concrete backend events, target branches, and target-specific runtime dependencies. OS path syntax/value handling is recorded separately. Allocation, caller-supplied bytes, `Duration`, and in-memory geometry are plain values rather than ambient effects.

Each generated effect row names source path, source surface, direction, current owner, role, target scope, defaults, narrow capability, diagnostics, no-inferred-fallback policy, disposition, dependent change, scanner class, and exact current scanner count. There are currently no network coordinates; a new one would appear in the source scan and fail as unclassified.

There are no remaining reusable-default migration-blocker rows. `isolate-reusable-host-effects` removed ambient clipboard, terminal acquisition, path/diff reads, history persistence, notification clock, and Meteorite timer/executor rows. `make-reusable-input-backend-neutral` removed reusable Crossterm identities and dependency rows from `rat-keymap`, `rat-tree`, and `rat-leaderkey`; physical input now remains at named shell/browser/experimental adapter edges. `rat-inline` remains visible as the named native terminal adapter. See `docs/reusable-host-effects.md` and `docs/backend-neutral-input.md`.

Application-shell, target-gated adapter, example, test, build-script, and evidence effects remain classified with their actual owners; that classification does not make them reusable defaults.

r[host_portability.effects.scenario]

The source rail compares every non-comment scanner class/path/count tuple against `effects.tsv`; it also compares Crossterm, `web-sys`, and Ratatui-Crossterm direct metadata coordinates. Rust malformed seeds cover unknown/new coordinates, changed counts, removed coordinates, duplicate IDs/owners, and hidden target-branch coordinates. New or altered host access is rejected rather than auto-exempted.

## Executable role rules

r[host_portability.roles]

A pure-core or reusable-library effect can be present in the inventory only as a non-passing `MigrationBlocker` with an owner and dependent Cairn. It cannot be labeled conforming. Backend adapters such as `rat-inline`, shells, and harnesses may own effects only with a declared scope, narrow capability, content-free diagnostic, and explicit unsupported/failure fallback. Runtime dependencies receive the same classification instead of being inferred from package names.

`ratcore/src/host_portability` uses only plain in-memory values. The checker rejects renderer frameworks, filesystem/process/environment acquisition, ambient clock calls, browser globals, async runtimes, executors, and host handles from this policy source. Ratcore's checked dependency set remains only `blake3`.

r[host_portability.roles.scenario]

Tests accept `Duration`, supplied byte arrays, availability facts, and typed unsupported outcomes. They reject a reusable ambient clock row relabeled as conforming, unknown roles/scopes, missing owners, stale default blockers, and adapter effects without policy.

## Narrow capabilities and authority

r[host_portability.capabilities]

Reusable transitions consume immutable caller snapshots or `HostCapabilityFact` and emit feature-specific requests/intents. The owning shell/adapter returns `HostOperationOutcome::{Completed, Unsupported, Rejected, Failed}`. Unsupported and denied outcomes execute no alternate mechanism. There is no `Platform` trait, universal callback bag, service locator, runtime handle, executor, or OS-availability detector.

Capability contracts name one current/final effect owner. Plain values are the only permitted retained state kind. Caller-owned or externally authoritative effects require the application edge to attach current identity, generation/revision, capabilities, and authorization before execution. Equal strings or integers never attach downstream authority implicitly; Rats neither shadows nor repairs externally authoritative state.

r[host_portability.capabilities.scenario]

Malformed tests reject universal-platform/service-locator identities, duplicate capability ownership, owner mismatch, stored callbacks/handles/executors/backend events, and missing external generation/authorization attachment. An unsupported fact yields a typed `Unsupported` outcome without checking OS labels or environment variables.

## Evidence grades and fail-closed claims

r[host_portability.claims]

A support cell names an exact host family, exact Rust target, and required grade. A receipt separately records method (`Direct`, cross-compile, simulated, TestBackend, semantic projection, screenshot, experimental), state, and freshness. Status aggregation returns exactly `Supported`, `Partial`, `Unsupported`, `Blocked`, `Missing`, `Failed`, or `Stale`.

Only fresh, passed, direct evidence at the same host and exact target can satisfy a grade. Native runtime may cover native tests/compile at that exact scope; browser runtime may cover browser compile at that exact scope. Browser evidence never covers native grades. Weaker grades never cover stronger ones.

r[host_portability.claims.scenario]

Tests prove Linux-hosted Windows cross-compile remains `Partial` for Windows compile and runtime, while Windows native test/runtime remain non-passing. Simulation, TestBackend, semantic projection, screenshots, experimental, skipped, failed, stale, and missing evidence all remain non-passing for a direct native runtime cell. Host/target mismatch is an explicit diagnostic.

## Boundary rail and closeout

r[host_portability.verification]

The focused command is:

```bash
./tools/check-workspace.sh host-portability
```

It runs Ratcore formatting and focused policy tests, `tools/check-host-portability.sh`, Cargo metadata completeness/default-feature checks, source-effect and dependency baselines, Ratcore purity, generated TSV/Markdown freshness, and documentation markers. The checker launches no renderer, consults no downstream checkout, and detects no runtime capability.

Direct equivalents:

```bash
nix develop ./ratcore -c cargo fmt --check -p ratcore
nix develop ./ratcore -c cargo test -p ratcore host_portability
nix develop ./ratcore -c bash tools/check-host-portability.sh
./tools/check-workspace.sh metadata hygiene
cairn gate proposal define-rats-host-portability-boundaries --root .
cairn gate design define-rats-host-portability-boundaries --root .
cairn gate tasks define-rats-host-portability-boundaries --root .
cairn validate --root . --strict
```

Closeout results:

- `./tools/check-workspace.sh host-portability` passed formatting, 13 focused positive/malformed/evidence tests, metadata/source/dependency/purity checks, and all four generated-file freshness comparisons.
- Full `cargo test -p ratcore` passed 458 unit tests, 11 integration tests, 6 documentation tests, and 9 compile-fail documentation tests.
- `./tools/check-workspace.sh metadata hygiene` passed.
- Strict package Clippy remains blocked by the documented pre-existing Ratcore queue; its output contained no `host_portability` diagnostic after the new slice's Clippy findings were corrected.
- The official workspace quality gate remains fail-closed: it reported 1,627 unique workspace Octet stable IDs, including 88 in the new policy slice (primarily path/module naming, function shape, and assertion-density rules). No baseline ID, lint level, or exception was added. This is quality reporting, not passing quality evidence.
- Cairn proposal/design/tasks gates and strict repository validation passed with the checked policy.

r[host_portability.verification.scenario]

Passing this foundational rail proves complete checked classification, deterministic policy validation, and no unclassified change relative to the baseline. It does **not** prove current reusable defaults are portable while blocker rows remain, and it does not promote available Linux/browser evidence into any Windows, macOS, whole-Linux, graphical, terminal, mobile, embedded, release, or downstream support claim. Exact host receipts and final support aggregation belong to `prove-rats-host-portability-matrix` after both migration Cairns land.
