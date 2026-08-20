## Context

The Ratzilla web renderer change left `rat-ratzilla` in a partial state:

- wasm `cargo check` succeeds for `ratcore`, `rat-canvas`, `rat-widgets`, and `rat-ratzilla`;
- native `rat-ratzilla` smoke tests pass;
- wasm `cargo build` fails during linking because `ratatui-core` reaches `critical-section` through the Ratzilla/ratatui `layout-cache` feature path, but no critical-section implementation is linked;
- Trunk assets exist, but the active dev shell does not provide `trunk`, so browser bundling is not covered;
- `subwayrat/.cargo-check.sh` is brittle because it pins absolute Nix store paths.

## Decisions

### 1. Treat linked wasm build as the minimum web-renderer gate

**Choice:** `cargo check --target wasm32-unknown-unknown` is necessary but insufficient. The web renderer is not accepted until `cargo build --target wasm32-unknown-unknown -p rat-ratzilla` succeeds.

**Rationale:** The current failure appears only at link time. Typechecking alone can miss missing runtime symbols such as `critical-section` acquire/release hooks.

### 2. Resolve critical-section at the application shell boundary

**Choice:** Prefer a `rat-ratzilla` or workspace-level target-specific dependency/feature that supplies a compatible `critical-section` implementation for the wasm web shell. If that proves unsuitable, remove or patch the dependency feature path that requires `critical-section`, but keep the fix owned by the web shell or workspace rather than reusable widget crates.

**Rationale:** `critical-section` is required by the browser-renderer dependency graph, not by pure Subwayrat widget logic. Keeping it at the shell/workspace boundary preserves backend-neutral reusable crates.

### 3. Make browser bundling a first-class validation path

**Choice:** Add Trunk to the supported dev shell or expose an equivalent repository wrapper that can build `subwayrat/crates/rat-ratzilla/Trunk.toml` and `index.html`.

**Rationale:** The checked-in browser assets are meaningful only if the repo can build them. Tool availability should be explicit and validated, not assumed by documentation.

### 4. Replace hard-coded toolchain helpers with stable repo profiles

**Choice:** Do not use `subwayrat/.cargo-check.sh` as evidence until it is rewritten to avoid absolute Nix store toolchain paths or replaced by the root validation wrapper.

**Rationale:** Store paths are ephemeral. A stale helper produced `cargo: command not found`, which is a tooling failure unrelated to web renderer correctness.

### 5. Record partial status honestly

**Choice:** Evidence should separately report wasm typecheck, linked wasm build, browser bundle build, native smoke tests, and unsupported native-only examples.

**Rationale:** Partial progress is useful, but a browser renderer should not be marked working when link or bundle validation is failing.

## Risks / Trade-offs

- Enabling `critical-section/std` for wasm may be sufficient, but it must be proven with the linked wasm build and bundle gate rather than assumed.
- Disabling ratatui `layout-cache` may avoid `critical-section`, but Ratzilla currently enables that feature; changing it may require patching upstream features or accepting a direct backend implementation.
- Adding Trunk to a dev shell changes tool availability and may require Nix lock churn. Keep this focused on the web profile instead of broad shell cleanup.
- A browser bundle build proves packaging, not visual parity. Browser smoke or screenshot checks can be added later after the basic bundle is deterministic.
