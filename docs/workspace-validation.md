# Workspace validation

Use `tools/check-workspace.sh` from the repository root when host `cargo` is unavailable or when package-specific devshell selection matters.

```bash
./tools/check-workspace.sh metadata
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh ratcore-format
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh subwayrat-web
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh quality
./tools/check-workspace.sh all
```

Supported labels are explicit. Unknown labels fail with an unsupported-label diagnostic that names the requested profile and supported alternatives. Missing prerequisites fail with a diagnostic naming the missing command or script, requested profile, requested scope, and supported alternatives.

## Validation profile matrix

| Profile | Scope | Exact command expansion | Evidence | Known blocker |
| --- | --- | --- | --- | --- |
| `metadata` | root workspace | `nix develop ./ratcore -c cargo metadata --locked --no-deps --format-version 1` | Cargo metadata JSON plus a wrapper receipt. | Requires `nix`. |
| `ratcore-format` | `ratcore` package | `nix develop ./ratcore -c cargo fmt --check -p ratcore` | Rustfmt status plus a wrapper receipt. | Requires `nix`; intentionally avoids root-wide fmt drift. |
| `ratcore` | `ratcore` package | `ratcore-format`, then `nix develop ./ratcore -c cargo test -p ratcore` | Rustfmt/test status plus wrapper receipts. | Requires `nix`. |
| `met-showcase` | Meteorite showcase | `nix develop ./meteorite -c cargo test -p met-showcase` from `meteorite/` | Showcase test status plus a wrapper receipt. | Requires `nix`. |
| `rat-showcase` | Subwayrat showcase | `nix develop ./ratcore -c cargo check -p rat-showcase` from the root workspace | Showcase compile status plus a wrapper receipt. | Requires `nix`; wrapper treats stale extern-location diagnostics as failures. |
| `subwayrat-web` | Subwayrat Ratzilla browser renderer | `nix develop ./meteorite -c cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas -p rat-widgets -p rat-ratzilla`; `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla`; `nix develop ./ratcore -c cargo test -p rat-ratzilla`; `nix develop ./meteorite -c trunk build --config Trunk.toml --dist target/workspace-validation/no-rustc-wrapper/rat-ratzilla-dist` from `subwayrat/crates/rat-ratzilla`; `nix develop ./meteorite -c rustc --edition=2024 --test tools/subwayrat-web-browser-smoke.rs`; `nix develop ./meteorite -c target/workspace-validation/no-rustc-wrapper/subwayrat-web-browser-smoke target/workspace-validation/no-rustc-wrapper/rat-ratzilla-dist chromium target/workspace-validation/no-rustc-wrapper/rat-ratzilla-browser-smoke`; the same smoke binary with `enter`, `escape`, and `pointer` modes under `target/workspace-validation/no-rustc-wrapper/rat-ratzilla-browser-interaction-smoke` | Separate receipts for wasm typecheck, linked wasm build, native smoke tests, browser bundle artifact, browser smoke runner tests, headless browser render smoke artifacts, and headless browser interaction smoke artifacts. | Requires `nix`; missing `trunk`, `chromium`, selected `SUBWAYRAT_WEB_BUNDLER`, or selected `SUBWAYRAT_WEB_BROWSER` fails closed with a named setup-path diagnostic; unresolved `_critical_section_1_0_*` symbols are reported as missing wasm critical-section backend. |
| `full-mouse-support` | documented evidence row | `./tools/check-workspace.sh ratcore`; `./tools/check-workspace.sh subwayrat-web`; `./tools/check-workspace.sh rat-showcase`; `./tools/check-workspace.sh met-showcase`; `bash ./tools/pre-commit-octet.sh`; Cairn gates/validate | Ratcore replay fixtures, renderer adapter tests, docking drag bridge tests, deterministic DOM/TUI route artifacts, Ratzilla fallback mouse sequence tests, browser smoke, terminal/web showcase checks, Octet, and Cairn receipts. | This is a documented row, not a wrapper label. Ratzilla wheel/drag synthesis remains partial when the browser backend lacks stable event exposure; unsupported capability rows must name reasons and next actions. |
| `modularity-boundary` | documented evidence row for non-trivial refactors | Smallest affected package check; static dependency-direction search for claimed pure modules; positive and negative seam tests; `nix run path:/home/brittonr/git/cairn#cairn -- validate --root . --policy /home/brittonr/git/cairn/cairn-policy/generated/cairn-policy.json` | Changed-module inventory, pure-core / imperative-shell classification, public API stability evidence, negative route/model/geometry checks, focused command receipts, and blockers with next actions. | This is a documented row, not a wrapper label. Scope it to refactors that split files, extract shared contracts, or move behavior across crate/module seams. |
| `hygiene` | active workspace docs/manifests | `bash tools/check-workspace-hygiene.sh .` | Stale-pattern status plus a wrapper receipt. | Archives and ignored local state are pruned intentionally. |
| `quality` | workspace static quality | `bash tools/pre-commit-octet.sh` | Octet/TigerStyle stable-ID result plus a wrapper receipt. | May report package-specific Octet debt; drain one package slice at a time. |
| `all` | safe aggregate | `metadata`, `ratcore`, `met-showcase`, `rat-showcase`, then `hygiene` | Receipts for each included profile. | Does not include `quality` because Octet debt is drained package-by-package. |

Validation receipt lines use this shape:

```text
validation receipt: profile=<profile> scope=<scope> command=<shell-quoted command> result=<pass|fail|blocked> blocker=<reason> docs=docs/workspace-validation.md
```

## Current showcase validation status

- `ratcore` runs through `ratcore/flake.nix` and executes `cargo fmt --check -p ratcore` plus `cargo test -p ratcore`.
- `met-showcase` runs through `meteorite/flake.nix` and executes `cargo test -p met-showcase` from the Meteorite workspace.
- `rat-showcase` runs through the root workspace using the `ratcore` devshell toolchain. The wrapper uses a rustc-wrapper-free validation target directory and clears inherited rustc wrapper settings before invoking Cargo so the devshell's sccache wrapper cannot leave stale missing-artifact diagnostics behind a successful Cargo exit. If Cargo still emits `extern location ... does not exist`, the wrapper treats that diagnostic as a package-check failure.
- `subwayrat-web` runs through maintained root wrapper commands instead of `subwayrat/.cargo-check.sh`. It covers wasm typecheck, linked wasm artifact generation, native `rat-ratzilla` smoke tests, Trunk browser bundling, a headless Chromium render smoke that serves the bundle and asserts rendered Ratzilla labels, and headless Chromium interaction smoke for Enter, Escape, and primary pointer events crossing into Ratcore actions. Ratcore fallback smoke tests also cover Ratzilla single-click, double-click, movement, enter, exit, release, secondary/nonprimary, and diagnostic mouse adapter outcomes. The smoke runner rejects unexpected console/runtime errors. The Meteorite dev shell provides `trunk` and Linux `chromium`; `SUBWAYRAT_WEB_BUNDLER=<tool>` and `SUBWAYRAT_WEB_BROWSER=<tool>` can be set to prove missing-tool diagnostics fail closed for unsupported or absent tools.
- `hygiene` runs `tools/check-workspace-hygiene.sh` and reports stale active-workspace patterns: direct SSH `ratcore` dependencies, old `showcase` package names, and outdated showcase package commands. The classification inventory and positive/negative self-test evidence live in `docs/workspace-hygiene.md`.
- `quality` runs the Octet/TigerStyle stable-ID gate through `tools/pre-commit-octet.sh`; treat failures as package-slice evidence rather than root-wide cleanup permission.

The legacy `subwayrat/flake.nix` still assumes a standalone `ratcore` package manifest and can fail against the unified root-workspace `ratcore` dependency. The legacy `subwayrat/.cargo-check.sh` now delegates to the root `ratcore` dev shell and no longer pins absolute Nix store toolchain paths, but the `subwayrat-web` profile is the authoritative browser-renderer gate.

## Modularity boundary profile

Use this profile for non-trivial refactors that split large files, extract shared contracts, or move behavior across crate/module seams. The evidence MUST name the old responsibility mix, changed modules, extracted pure cores, imperative shells that own side effects, public imports preserved or intentionally migrated, positive tests, negative tests, focused commands, and blockers with next actions.

Pure-core evidence MUST show that reducers, validators, layout helpers, projections, and shared contracts avoid renderer, filesystem, process, terminal, browser, clock, environment, network, and async runtime dependencies unless a reviewed exception names the dependency, reason, scope, and next action. Imperative-shell evidence MUST name the module that owns terminal/browser/filesystem/process integration.

Negative seam coverage MUST be recorded when invalid routes, malformed models, duplicate identifiers, disabled actions, impossible geometry, missing adapters, unsupported operations, or empty required collections are in scope. Passing evidence can be executable tests, static dependency searches, or documented focused validation when an executable check is not practical yet.

### Module hotspot inventory

| File / area | Owner crate | Responsibility mix | Current tests | Recommended seam | Validation scope | Status | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ratcore/src/workspace_shell/core.rs` | `ratcore` | IDs, model types, diagnostics, status rollups, commands, reducers, projections, validation, and fixtures in one pure core file. | `ratcore/src/workspace_shell/tests.rs` covers rollups, duplicate/stale IDs, invalid commands, restore rejection, projections, and view-model diagnostics. | Split into `ids`, `model`, `status`, `diagnostics`, `action`, `reducer`, `projection`, `validation`, and `fixtures` modules behind existing `ratcore::terminal_ide_kit` re-exports. | `./tools/check-workspace.sh ratcore`; static dependency search over `ratcore/src/workspace_shell`; Cairn gates. | ready | Drain `decompose-workspace-shell-core` before adding new workspace shell behavior. |
| `subwayrat/crates/rat-chrome/src/menu_bar.rs` | `rat-chrome` | Menu bar model, dropdown navigation, width/truncation geometry, style defaults, and ratatui rendering in one file. | Inline unit tests cover navigation, disabled/separator skipping, submenu traversal, activation, empty menus, layout clipping, rendering, and edge clamping. | Split menu bar into `model`, `nav`, `layout`, `style`, and `render` modules; keep ratatui `Frame`/`Buffer` usage in render. | Focused `rat-chrome` tests; `./tools/check-workspace.sh rat-showcase`; Cairn gates. | ready | Drain `split-rat-chrome-widget-seams` as the first chrome primitive split. |
| `subwayrat/crates/rat-showcase/src/main.rs` | `rat-showcase` | CLI parsing, terminal lifecycle, app loop, tab state, input routing, rendering, export, and high-volume tab demos in one binary file. | Unit tests cover Terminal IDE model/adapters, reducer behavior, keymap projection, tab registry order, fixture parity lines, and tab-shell diagnostics. | Keep `main.rs` as a thin entrypoint; move CLI/export/terminal shells and high-volume tab rendering behind named modules. | `./tools/check-workspace.sh rat-showcase`; help/export parity captures; Cairn gates. | ready | Drain `finish-rat-showcase-shell-extraction` with behavior-preserving extraction. |
| `docs/renderer-parity-matrix.md` shared-core decisions | workspace docs + `ratcore` | Parity rows identify renderer support but do not yet list shared-core extraction status and owner decisions. | `ratcore::renderer_parity` tests cover duplicate IDs, missing renderer metadata, missing evidence, unsupported/divergent reasons, and missing next actions. | Add shared-core candidate inventory rows plus a pure validator for missing owner/status/evidence/test decisions. | `./tools/check-workspace.sh ratcore`; `./tools/check-workspace.sh quality`; Cairn gates. | ready | Drain `extract-renderer-neutral-contracts` before extracting more shared behavior. |

### Dependency-direction checks

Use the narrowest search that matches the claimed pure modules. For current modularity refactors, the expected pure-module checks are:

```bash
rg 'ratatui|dioxus|std::fs|std::env|std::process|std::time|tokio::|async|crossterm|web_sys|window\(|document\(' ratcore/src/workspace_shell ratcore/src/renderer
rg 'Frame|Buffer|render_widget|ratatui::widgets' subwayrat/crates/rat-chrome/src/menu_bar/model.rs subwayrat/crates/rat-chrome/src/menu_bar/nav.rs subwayrat/crates/rat-chrome/src/menu_bar/layout.rs
```

Expected result: no matches unless the modularity evidence names a reviewed exception with scope and next action. Renderer shells such as `rat-chrome` render modules and `rat-showcase` terminal/export modules are allowed to own these dependencies.

## Quality drain evidence queue

Use one package-scoped slice per Octet/TigerStyle quality drain. Record the package, baseline command/result, finding class, behavior-preserving tests, post-change command/result, and any remaining blocker before moving to another package.

| Package slice | Baseline evidence | Findings addressed | Tests and validation | Remaining blocker / next action |
| --- | --- | --- | --- | --- |
| `ratcore` snapshot docs/manual tests | Commit hook baseline failed on `bash ./tools/pre-commit-octet.sh` with new stable ID `b3:f74530f6150ca62c`: `ratcore/src/manual/tests.rs` was 320 lines, exceeding the 300-line Octet file-length limit. | Moved checked-in artifact assertion data into `ratcore/src/manual/doc/assertions.rs`, kept generated-doc validation table-driven, and kept the test shell under the Octet line limit without suppressing the finding. | Positive checks: `./tools/check-workspace.sh ratcore` passed with 141 unit tests and 6 doc tests. Negative checks: stale hash, missing page/manifest entry, stale generated document, and unsupported workspace label `./tools/check-workspace.sh unsupported-quality-target` fail with deterministic diagnostics. Octet: `bash ./tools/pre-commit-octet.sh` accepted the current baseline. | Root-wide Octet still reports pre-existing debt in other packages; continue with a new package slice rather than broad workspace churn. |
| Octet baseline pruning | `./tools/check-workspace.sh quality` accepted 1148 current stable IDs and reported 199 stale baseline IDs before the cleanup. | Removed stale stable IDs from `tools/octet-baseline-stable-ids.txt` and changed `tools/pre-commit-octet.sh` to reject stale baseline entries instead of only reporting them. | Positive check: `./tools/check-workspace.sh quality` passed with `no stale baseline IDs`. Negative check: a temporary stale stable-ID fixture failed with `Octet baseline contains stable IDs that are no longer reported`. | Root-wide Octet still reports existing package debt by stable ID; drain one package slice at a time. |
| `rat-typst` export/backend slice | Baseline `nix develop ./ratcore -c env CARGO_TARGET_DIR=target/workspace-validation/no-rustc-wrapper RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= cargo test -p rat-typst` passed; Octet reported path repetition, non-trait imports, unchecked arithmetic, unchecked division, and CLI/example target hygiene findings. | Kept the public `TypstBackend`, `ExportDimension`, and `TypstExportError` API as root type aliases while renaming internal backend/export core types, qualified non-trait paths, used saturating/checked arithmetic for scrollback sizing, moved the integration test to `tests/typst/cli.rs`, moved the example to `examples/export/smoke.rs`, and converted test I/O from panic/ignored-result handling to returned errors. | Positive checks: package `cargo fmt --check -p rat-typst`, package `cargo test -p rat-typst`, package `cargo check -p rat-typst --examples`, and `./tools/check-workspace.sh quality` passed with 1127 current stable IDs. Negative checks: zero-sized backend append stays a no-op, invalid export options fail before invoking Typst, and invalid dimensions return typed errors. | Root-wide Octet still reports existing debt in other packages; continue with a new package slice. |
| `rat-tags` priority slice | Baseline `nix develop ./ratcore -c env CARGO_TARGET_DIR=target/workspace-validation/no-rustc-wrapper RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= cargo test -p rat-tags` passed with 14 unit tests; Octet reported priority path repetition, unchecked index arithmetic, and catch-all enum handling in `subwayrat/crates/rat-tags/src/priority.rs`. | Renamed the internal priority cycler core to `Cycler`, kept root compatibility through `PriorityCycler` and `format_priority`, extracted next-cycle lookup into a checked pure helper, and replaced catch-all option handling with explicit branches. | Positive checks: package `cargo fmt --check -p rat-tags`, package `cargo test -p rat-tags`, and `./tools/check-workspace.sh quality` passed with 1123 current stable IDs. Negative checks: unknown current priority and an empty custom cycle both return `None` without panicking or indexing past bounds. | Root-wide Octet still reports existing debt in other packages; continue with a new package slice. |
| `rat-canvas` viewport slice | Baseline `nix develop ./ratcore -c env CARGO_TARGET_DIR=target/workspace-validation/no-rustc-wrapper RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= cargo test -p rat-canvas` passed with 22 unit tests and 1 doc test; Octet reported file length, ambiguous coordinate-offset units, and unchecked screen-coordinate narrowing in `subwayrat/crates/rat-canvas/src/lib.rs`. | Moved the existing behavior tests into `src/tests.rs`, kept `lib.rs` focused on the public pure coordinate core, renamed canvas deltas to avoid ambiguous offset-unit wording, and converted visible screen coordinates through checked `u16::try_from` before returning them. A cold Octet target also surfaced pre-existing `rat-nodegraph` stable IDs that were not tracked by the prior warmed baseline; those IDs were added so the current full-target baseline remains explicit rather than silently target-cache dependent. | Positive checks: package `cargo fmt --check -p rat-canvas`, package `cargo test -p rat-canvas`, and warmed `./tools/check-workspace.sh quality` passed with 1268 current stable IDs. Negative checks: pre-existing out-of-viewport tests still reject negative and oversized screen projections, and checked conversion now preserves that fail-closed path instead of relying on unchecked narrowing. | Root-wide Octet still reports existing debt in other packages; continue with a new package slice. |

Focused quality commands:

```bash
bash ./tools/pre-commit-octet.sh
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh unsupported-quality-target
```

## Validation tooling evidence

| Check | Result | Evidence |
| --- | --- | --- |
| Help/profile discovery | Passed | `./tools/check-workspace.sh --help` lists `metadata`, `ratcore`, `ratcore-format`, `met-showcase`, `rat-showcase`, `subwayrat-web`, `hygiene`, `quality`, and `all`. |
| Unsupported profile diagnostic | Passed | `./tools/check-workspace.sh unsupported-quality-target` exits non-successfully and reports `requested profile=unsupported-quality-target` plus supported alternatives. |
| Missing prerequisite diagnostic | Passed | Running `metadata` with `nix` hidden exits non-successfully and reports `missing prerequisite: nix; requested profile=metadata scope=workspace`. |
| Metadata profile | Passed | `./tools/check-workspace.sh metadata` emits a validation receipt for `cargo metadata --locked --no-deps --format-version 1`. |
| Ratcore formatting profile | Passed | `./tools/check-workspace.sh ratcore-format` emits a validation receipt for `cargo fmt --check -p ratcore`. |
| Hygiene profile and self-test | Passed | `./tools/check-workspace-hygiene.sh --self-test` covers positive and negative fixtures; `./tools/check-workspace.sh hygiene` emits a workspace receipt. |
| Quality profile | Passed | `./tools/check-workspace.sh quality` accepts the current Octet stable-ID baseline only when no new or stale stable IDs are present, then emits a workspace receipt. |
| Subwayrat web profile | Passed | `./tools/check-workspace.sh subwayrat-web` emitted pass receipts for wasm typecheck, linked wasm build, native `rat-ratzilla` smoke tests, Trunk browser bundling, browser smoke runner tests, headless Chromium DOM smoke, and headless Chromium interaction smoke for Enter/Escape/pointer. |
| Full mouse support evidence | Passed | `./tools/check-workspace.sh ratcore` covers positive/negative full mouse replay fixtures, adapter fallback smoke, renderer matrix validation, docking drag bridge tests, checked DOM/TUI route artifacts, and Ratzilla modifier propagation tests; `./tools/check-workspace.sh subwayrat-web` covers the maintained Ratzilla browser boundary smoke, including ctrl/alt/shift pointer modifier extraction. |
| Workspace shell renderer snapshots | Passed | `nix develop ./ratcore -c cargo test -p ratcore workspace_shell`, `./tools/check-workspace.sh ratcore`, `./tools/check-workspace.sh met-showcase`, `./tools/check-workspace.sh rat-showcase`, `./tools/check-workspace.sh hygiene`, `./tools/check-workspace.sh all`, and Cairn validate/gates passed after adding checked DOM/TUI replay artifacts under `docs/generated/replay-snapshots/`. |
| Leader-key replay fixtures | Passed | Baseline `./tools/check-workspace.sh ratcore` passed before edits; `nix develop ./ratcore -c cargo test -p ratcore leader_key`, `./tools/check-workspace.sh ratcore`, `./tools/check-workspace.sh quality`, `nix run nixpkgs#pre-commit -- run --all-files`, `./tools/check-workspace.sh hygiene`, `./tools/check-workspace.sh all`, and Cairn validate/gates passed after adding positive and negative leader-key replay fixtures. |
| Meteorite overlay semantics evidence | Passed | Baseline `./tools/check-workspace.sh ratcore` passed before edits; post-change `./tools/check-workspace.sh ratcore`, `./tools/check-workspace.sh met-showcase`, `./tools/check-workspace.sh hygiene`, and `./tools/check-workspace.sh quality` passed after adding positive/negative overlay semantics validation, `docs/meteorite-overlay-semantics.md`, synced Cairn specs, and renderer parity evidence. Cairn CLI gates were blocked because no `cairn` binary was available on PATH, so local structure and requirement-ID checks were used. |
| Subwayrat web missing-bundler diagnostic | Passed | `SUBWAYRAT_WEB_BUNDLER=missing-trunk-fixture ./tools/check-workspace.sh subwayrat-web` exits non-successfully and reports `missing prerequisite: missing-trunk-fixture; requested profile=subwayrat-web scope=browser-bundle; supported setup path=nix develop ./meteorite`. |
| Subwayrat web missing-browser diagnostic | Passed | `SUBWAYRAT_WEB_BROWSER=missing-chromium-fixture ./tools/check-workspace.sh subwayrat-web` exits non-successfully and reports `missing prerequisite: missing-chromium-fixture; requested profile=subwayrat-web scope=browser-smoke; supported setup path=nix develop ./meteorite or SUBWAYRAT_WEB_BROWSER=<browser>`. |
| Legacy Subwayrat helper rewrite | Passed | `./subwayrat/.cargo-check.sh metadata --locked --no-deps --format-version 1` runs through the root `ratcore` dev shell; `subwayrat/.cargo-check.sh` contains no hard-coded `/nix/store` path. |

## Workspace stabilization evidence

| Profile | Baseline / post-change result | Evidence and blocker status |
| --- | --- | --- |
| Command matrix inventory | Passed | README, `tools/check-workspace.sh --help`, and this document all list the same supported profiles and exact command expansions. |
| Safe aggregate gate | Passed | `./tools/check-workspace.sh all` ran `metadata`, `ratcore`, `met-showcase`, `rat-showcase`, and `hygiene` successfully. |
| Lockfile freshness | Updated | The Meteorite showcase check refreshed `meteorite/Cargo.lock` so `met-docking` records its current `ratcore` path dependency. |
| Formatting status | Passed for focused gate | `./tools/check-workspace.sh ratcore-format` passed. Root-wide formatting remains intentionally deferred because the repository has pre-existing Meteorite formatting drift; use package-scoped format checks unless a dedicated normalization change owns the churn. |
| Unsupported label diagnostic | Passed | `./tools/check-workspace.sh unsupported-quality-target` failed closed with `requested profile=unsupported-quality-target` and supported alternatives. |
| Missing prerequisite diagnostic | Passed | `metadata` with `nix` hidden failed closed with `missing prerequisite: nix; requested profile=metadata scope=workspace`. |
| Static quality baseline | Passed | `./tools/check-workspace.sh quality` accepted 1268 current Octet stable IDs with no stale baseline IDs after the `rat-canvas` drain and full-target baseline repair; package-specific Octet debt remains tracked by stable IDs rather than broad cleanup churn. |
