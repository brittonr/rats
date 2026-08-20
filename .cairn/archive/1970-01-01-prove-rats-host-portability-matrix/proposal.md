## Why

After reusable host effects and key input are isolated, Rats still cannot truthfully call itself OS-agnostic without target-scoped evidence. The current maintained validation is strongest on Linux and WASM/browser profiles; the experimental Iced native receipt is explicitly Linux/X11 evidence. There is no checked matrix proving Ratcore, reusable Subwayrat crates, terminal adapters, and relevant application shells on Windows and macOS, and cross-compilation would not prove native runtime behavior.

A single `cargo check --workspace` is also the wrong acceptance test: some packages are intentionally browser-only, terminal-only, native-graphical experiments, build/evidence harnesses, or downstream adapters. The final gate must select package profiles by declared role and require only meaningful cells while keeping unsupported, unavailable, and experimental targets visible.

## What Changes

- Define a maintained initial portability scope for exact targets `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, and browser `wasm32-unknown-unknown`, without generalizing one architecture receipt to an entire OS family.
- Generate exact package profiles from the accepted portability inventory: pure Ratcore, reusable Subwayrat, terminal backend/application shell, Meteorite/browser, Ratzilla/browser, and explicitly excluded experimental/evidence packages.
- Add deterministic workspace commands and CI jobs that run compile and native tests on the matching Linux, Windows, and macOS hosts and linked WASM/browser checks for the browser scope.
- Add bounded native terminal runtime smoke on each claimed native host using an actual terminal/PTY or ConPTY boundary, while retaining recorder tests as complementary—not substitutive—evidence.
- Audit target-specific dependency resolution, default features, toolchain prerequisites, path/newline/case/non-Unicode behavior, terminal capabilities, and failure cleanup without embedding host paths or raw logs in checked receipts.
- Publish a typed matrix with supported, partial, unsupported, blocked, and missing states plus evidence grade, exact target, package-set hash, source revision, command identity, freshness, and non-claims.
- Integrate the matrix into `tools/check-workspace.sh` and renderer/host documentation so missing or stale required cells fail closed and experimental Iced evidence cannot satisfy maintained native support.

## Out of Scope

- Claiming every Rust target, CPU architecture, libc, Windows ABI, macOS version, Linux distribution, terminal emulator, browser, mobile device, or embedded environment.
- Promoting Iced, proving native Meteorite desktop support, adding mobile shells, or requiring browser-only packages to compile as native terminal applications.
- Treating cross-compilation, mocked terminal guards, unit tests, screenshots, or one host architecture as equivalent to direct native runtime evidence.
- Requiring downstream applications such as Tile to adopt or support the same matrix.
- Solving package publication, installer, code-signing, notarization, distribution, auto-update, or release eligibility.

## Impact

- **Files**: host-portability policy/matrix values, generated package and receipt manifests, CI/workspace validation scripts, terminal smoke harnesses, target-specific tests, `docs/host-portability.md`, renderer target policy references, and workspace validation evidence.
- **Dependencies**: target-specific test/smoke dependencies require explicit review; no CI, PTY, ConPTY, shell, browser, or OS type enters Ratcore or reusable state.
- **Support claims**: only exact passing package-profile/target/evidence cells are supported. Missing runtime evidence remains partial or missing even when compilation passes.
- **Compatibility**: package APIs should already be migrated by prerequisite Cairns; this change may fix newly exposed host assumptions but must not add ambient fallback paths.
- **Testing**: direct-host compile/tests, terminal lifecycle smoke, WASM link/browser smoke, malformed/stale receipt checks, package-set freshness, metadata/dependency checks, quality rails, and Cairn gates.
